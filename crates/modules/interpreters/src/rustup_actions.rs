//! Mutations target the toolchain or target that the Rustup page can still verify.
use super::{InterpreterModule, Runtime, rust_roots, rustup::Program};
use flyenv_platform::command::check_active;
use flyenv_shared::{Error, Result, lock};
use flyenv_terminal::{
    CommandSpec, OpenMode, Opened, Program as TerminalProgram, SessionOptions, TerminalManager,
};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    env,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

const OWNER: &str = "rustup-change";

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Action {
    Bootstrap,
    Install,
    Uninstall,
    Default,
    AddTarget,
    RemoveTarget,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Request {
    action: Action,
    version: Option<String>,
    id: Option<String>,
    target: Option<String>,
    confirmed: bool,
    resume_only: bool,
    rows: u16,
    cols: u16,
}

impl Request {
    fn selection(&self) -> Result<(&'static str, Option<&str>)> {
        let safe = |s: &str| {
            !s.is_empty()
                && s.len() <= 128
                && s.as_bytes()[0].is_ascii_alphanumeric()
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b'+'))
        };
        let a = self.version.as_deref();
        let b = self.id.as_deref();
        let c = self.target.as_deref();
        match (self.action, a, b, c) {
            (Action::Bootstrap, None, None, None) => Ok(("bootstrap", None)),
            (Action::Install, Some(v), None, None) if safe(v) => Ok(("install", Some(v))),
            (Action::Uninstall, Some(v), None, None) if safe(v) => Ok(("uninstall", Some(v))),
            (Action::Default, None, Some(id), None) if safe(id) => Ok(("default", Some(id))),
            (Action::AddTarget, None, Some(id), Some(target)) if safe(id) && safe(target) => {
                Ok(("target-add", Some(target)))
            }
            (Action::RemoveTarget, None, Some(id), Some(target)) if safe(id) && safe(target) => {
                Ok(("target-remove", Some(target)))
            }
            _ => Err(Error::new("argument", "Select a valid Rustup operation")),
        }
    }
}

struct Mutation {
    id: Option<u64>,
    removes: Option<PathBuf>,
}

pub(super) struct Actions {
    terminals: Arc<TerminalManager>,
    admission: Mutex<()>,
    active: Mutex<Option<Mutation>>,
}
impl Actions {
    pub(super) fn new(terminals: Arc<TerminalManager>) -> Self {
        Self {
            terminals,
            admission: Mutex::new(()),
            active: Mutex::new(None),
        }
    }

    fn live(&self, mutation: &Mutation) -> Result<bool> {
        let Some(id) = mutation.id else {
            return Ok(true);
        };
        self.terminals
            .running(id)
            .map(|value| value == Some(true))
            .map_err(|e| Error::new("terminal", e))
    }

    pub(super) fn guard_binding(&self, bin: &Path) -> Result<()> {
        if let Some(active) = lock(&self.active)?.as_ref()
            && active.removes.as_deref() == Some(bin)
            && self.live(active)?
        {
            return Err(Error::new(
                "busy",
                "Rustup is removing the selected toolchain",
            ));
        }
        Ok(())
    }

    pub(super) fn open(&self, module: &InterpreterModule, request: Request) -> Result<Opened> {
        let (verb, selected) = request.selection()?;
        let options = SessionOptions {
            key: match selected {
                Some(value) if request.target.is_some() => {
                    format!(
                        "{verb}-{}:{value}",
                        request.id.as_deref().unwrap_or_default()
                    )
                }
                Some(value) => format!("{verb}-{value}"),
                None => verb.to_owned(),
            },
            namespace: Some(Runtime::Rust.id().into()),
            mode: if request.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
            rows: request.rows,
            cols: request.cols,
        };
        let tty = |error| Error::new("terminal", error);
        let _admission = lock(&self.admission)?;
        if let Some(found) = self.terminals.existing(&options, OWNER).map_err(tty)? {
            return Ok(found);
        }
        if request.resume_only {
            return Err(tty("terminal.session_missing".into()));
        }
        if !request.confirmed {
            return Err(Error::new("confirmation", "Confirm the Rustup operation"));
        }
        if let Some(mutation) = lock(&self.active)?.as_ref()
            && self.live(mutation)?
        {
            return Err(Error::new("busy", "A Rustup operation is running"));
        }
        let (mut spec, removes) = prepare(module, request.action, selected, request.id.as_deref())?;
        if !matches!(request.action, Action::Default) {
            spec.env.extend(flyenv_core::download::proxy_environment());
        }
        let mark = || {
            *lock(&self.active)? = Some(Mutation {
                id: None,
                removes: removes.clone(),
            });
            Ok(())
        };
        if let Some(bin) = removes.as_deref() {
            module.projects.with_runtime_idle(bin, mark)?;
        } else {
            mark()?;
        }
        let opened = self
            .terminals
            .open_managed(options, OWNER, spec, || {
                check_active().map_err(|e| e.to_string())
            })
            .map_err(tty);
        *lock(&self.active)? = opened.as_ref().ok().map(|result| Mutation {
            id: Some(result.id),
            removes,
        });
        opened
    }
}

fn superseded() -> Error {
    Error::new(
        "superseded",
        "Refresh the selected Rustup version or target",
    )
}

fn prepare(
    module: &InterpreterModule,
    action: Action,
    selected: Option<&str>,
    id: Option<&str>,
) -> Result<(CommandSpec, Option<PathBuf>)> {
    if let Action::Bootstrap = action {
        if Program::detect()?.is_some() {
            return Err(superseded());
        }
        let cargo = rust_roots::cargo_home()
            .ok_or_else(|| Error::new("path", "Cargo home is unavailable"))?;
        let rustup = rust_roots::rustup_home()
            .ok_or_else(|| Error::new("path", "Rustup home is unavailable"))?;
        let cwd = env::current_dir()?;
        return Ok((CommandSpec{
            program:TerminalProgram::Executable {path:PathBuf::from("/bin/bash"),args:vec![
                "--noprofile".into(),"--norc".into(),"-c".into(),
                "set -o pipefail; curl -q --proto '=https' --proto-redir '=https' --tlsv1.2 -sSf https://sh.rustup.rs | /bin/sh".into(),
            ]},
            cwd:None,
            env:BTreeMap::from([
                ("CARGO_HOME".into(),path_text(&cwd.join(cargo))?),
                ("RUSTUP_HOME".into(),path_text(&cwd.join(rustup))?),
                ("BASH_ENV".into(),"".into()),
            ]),
        },None));
    }

    let selection = selected.ok_or_else(superseded)?;
    let snapshot = module.rustup_catalog.read(&module.cache)?;
    let program = module.rustup_catalog.verified_rustup()?;
    let mut removes = None;
    let args = match action {
        Action::Bootstrap => return Err(superseded()),
        Action::Install => {
            let listed = module
                .archive
                .as_ref()
                .ok_or_else(superseded)?
                .listed(selection)?;
            if !listed
                || snapshot.toolchain_error.is_some()
                || snapshot
                    .toolchains
                    .iter()
                    .any(|toolchain| toolchain.version == selection)
            {
                return Err(superseded());
            }
            vec!["install".into(), selection.into()]
        }
        Action::Uninstall => {
            if !snapshot
                .toolchains
                .iter()
                .any(|row| row.version == selection)
            {
                return Err(superseded());
            }
            // Rustup resolves a numeric selector against its configured host. A
            // stable channel reporting that version is a separate installation.
            let resolved = format!("{selection}-{}", program.default_host()?);
            let path = program.rustup_home.join("toolchains").join(&resolved);
            if path.try_exists()?
                || path.is_symlink()
                || snapshot.toolchains.iter().any(|row| row.id == resolved)
            {
                let path = module.rustup_catalog.verified_toolchain(&resolved)?;
                removes = Some(path.join("bin/rustc").canonicalize()?);
            }
            vec!["uninstall".into(), selection.into()]
        }
        Action::Default => {
            module.rustup_catalog.verified_toolchain(selection)?;
            if !snapshot
                .toolchains
                .iter()
                .any(|row| row.id == selection && !row.is_default)
            {
                return Err(superseded());
            }
            vec!["default".into(), selection.into()]
        }
        Action::AddTarget | Action::RemoveTarget => {
            let remove = matches!(action, Action::RemoveTarget);
            let toolchain = id.ok_or_else(superseded)?;
            if snapshot.target_error.is_some()
                || snapshot.target_toolchain.as_deref() != Some(toolchain)
                || !snapshot
                    .targets
                    .iter()
                    .any(|target| target.name == selection && target.installed == remove)
            {
                return Err(superseded());
            }
            vec![
                "target".into(),
                if remove { "remove" } else { "add" }.into(),
                selection.into(),
                "--toolchain".into(),
                toolchain.into(),
            ]
        }
    };
    program.check()?;
    let path = program.path().parent().ok_or_else(superseded)?;
    let state = env::var_os("PATH").unwrap_or_default();
    let path = env::join_paths(std::iter::once(path.to_owned()).chain(env::split_paths(&state)))
        .map_err(|error| Error::new("path", error))?;
    Ok((
        CommandSpec {
            program: TerminalProgram::Executable {
                path: program.path().to_owned(),
                args,
            },
            cwd: Some(program.cwd),
            env: BTreeMap::from([
                (
                    "PATH".into(),
                    path.into_string()
                        .map_err(|_| Error::new("path", "Invalid Rustup PATH"))?,
                ),
                ("CARGO_HOME".into(), path_text(&program.cargo_home)?),
                ("RUSTUP_HOME".into(), path_text(&program.rustup_home)?),
            ]),
        },
        removes,
    ))
}

fn path_text(path: &Path) -> Result<String> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| Error::new("path", "Invalid Rustup directory"))
}
