//! Trusted package-script launches. Only a registered project, package manager and manifest
//! script identity cross the bridge. Executable, arguments, cwd and environment stay native.
use crate::{NodeModule, ProjectRuntime};
use flyenv_shared::{Error, Result};
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashSet},
    env,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Manager {
    Npm,
    Yarn,
    Pnpm,
}

impl Manager {
    fn name(self) -> &'static str {
        match self {
            Self::Npm => "npm",
            Self::Yarn => "yarn",
            Self::Pnpm => "pnpm",
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ScriptRequest {
    id: String,
    manager: Manager,
    script: String,
    expected: String,
    cols: u32,
    rows: u32,
    resume_only: bool,
}

fn path_dirs() -> Vec<PathBuf> {
    env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|p| p.is_absolute())
        .collect()
}

pub(super) fn executable(path: &Path) -> bool {
    let Ok(meta) = path.metadata() else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn javascript(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|s| s.to_str()),
        Some("js" | "mjs" | "cjs")
    )
}

fn resolve_manager(
    node: &Path,
    manager: Manager,
    dirs: &[PathBuf],
) -> Result<(PathBuf, Vec<String>)> {
    let name = manager.name();
    let node_dir = node
        .parent()
        .ok_or_else(|| Error::new("nodeSelection", "Invalid Node executable"))?;
    let mut seen = HashSet::new();
    for dir in std::iter::once(node_dir).chain(dirs.iter().map(PathBuf::as_path)) {
        if !seen.insert(dir) {
            continue;
        }
        let entry = match manager {
            Manager::Npm => "npm/bin/npm-cli.js",
            Manager::Yarn => "yarn/bin/yarn.js",
            Manager::Pnpm => "pnpm/bin/pnpm.cjs",
        };
        for path in [
            dir.join("node_modules").join(entry),
            dir.join("../lib/node_modules").join(entry),
        ] {
            if path.is_file() {
                return Ok((
                    node.to_owned(),
                    vec![path.canonicalize()?.to_string_lossy().into_owned()],
                ));
            }
        }
        for file in [
            name.to_owned(),
            format!("{name}{}", env::consts::EXE_SUFFIX),
        ] {
            let path = dir.join(file);
            if !executable(&path) {
                continue;
            }
            let real = path.canonicalize()?;
            if javascript(&real) {
                return Ok((node.to_owned(), vec![real.to_string_lossy().into_owned()]));
            }
            if matches!(manager, Manager::Yarn) {
                let sibling = real.with_file_name("yarn.js");
                if sibling.is_file() {
                    return Ok((
                        node.to_owned(),
                        vec![sibling.to_string_lossy().into_owned()],
                    ));
                }
            }
            return Ok((real, vec![]));
        }
    }
    Err(Error::new(
        "managerMissing",
        format!("{name} was not found for this Node runtime or on PATH"),
    ))
}

impl NodeModule {
    pub(super) fn open_script(&self, request: ScriptRequest) -> Result<Opened> {
        let ScriptRequest {
            id,
            manager,
            script,
            expected,
            cols,
            rows,
            resume_only,
        } = request;
        if id.is_empty() || script.is_empty() || script.contains('\0') {
            return Err(Error::new(
                "argument",
                "A registered project and script are required",
            ));
        }
        let encoded = serde_json::to_vec(&(&id, manager.name(), &script))
            .map_err(|e| Error::new("argument", e))?;
        let options = SessionOptions {
            namespace: Some("node".into()),
            key: format!("script-{:x}", Sha256::digest(encoded)),
            cols: u16::try_from(cols)
                .map_err(|_| Error::new("terminal", "terminal.invalid_size"))?,
            rows: u16::try_from(rows)
                .map_err(|_| Error::new("terminal", "terminal.invalid_size"))?,
            mode: if resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        };
        let owner = "project-package-script";
        let tty_error = |message: String| Error::new("terminal", message);
        if let Some(existing) = self
            .terminals
            .existing(&options, owner)
            .map_err(tty_error)?
        {
            return Ok(existing);
        }
        if resume_only {
            return Err(tty_error("terminal.session_missing".into()));
        }
        let project = self.projects.registered_project(&id)?;
        let package = crate::package::read(&project.path)?;
        let registered = package
            .scripts
            .iter()
            .find(|entry| entry.name == script)
            .ok_or_else(|| {
                Error::new(
                    "scriptMissing",
                    "The registered script is missing. Reload package.json.",
                )
            })?;
        if expected != registered.value {
            return Err(Error::new(
                "scriptChanged",
                "The command changed. Reload package.json before running it.",
            ));
        }
        let dirs = path_dirs();
        let node = if project.bin_bin.is_empty() {
            dirs.iter()
                .map(|dir| dir.join(format!("node{}", env::consts::EXE_SUFFIX)))
                .find(|p| executable(p))
                .ok_or_else(|| {
                    Error::new("nodeSelection", "Select a Node runtime or add Node to PATH")
                })?
                .canonicalize()?
        } else {
            self.verify(&project)?.to_path_buf()
        };
        let (path, mut args) = resolve_manager(&node, manager, &dirs)?;
        args.push("run".to_owned());
        if script.starts_with('-') {
            args.push("--".to_owned());
        }
        args.push(script);
        let node_dir = node
            .parent()
            .ok_or_else(|| Error::new("nodeSelection", "Invalid Node path"))?;
        let path_env =
            env::join_paths(std::iter::once(node_dir).chain(dirs.iter().map(PathBuf::as_path)))
                .map_err(|e| Error::new("environment", e))?;
        let command = CommandSpec {
            program: Program::Executable { path, args },
            cwd: Some(project.path),
            env: BTreeMap::from([("PATH".to_owned(), path_env.to_string_lossy().into_owned())]),
        };
        let launch = || {
            self.terminals
                .open(options, owner, command)
                .map_err(tty_error)
        };
        #[cfg(target_os = "macos")]
        return self.runtime_terminal(&node, launch);
        #[cfg(not(target_os = "macos"))]
        launch()
    }

    #[cfg(target_os = "macos")]
    pub(super) fn runtime_terminal(
        &self,
        bin: &Path,
        launch: impl FnOnce() -> Result<Opened>,
    ) -> Result<Opened> {
        let mut active = flyenv_shared::lock(&self.packages.sessions)?;
        let inherited;
        let bin = if bin.as_os_str().is_empty() {
            inherited = self.inherited_runtime(None)?;
            let Some(path) = inherited.as_deref() else {
                return launch();
            };
            path
        } else {
            bin
        };
        active.retain(|id, _| !matches!(self.terminals.running(*id), Ok(None | Some(false))));
        self.check_tool_runtime(bin)?;
        if !executable(bin) || bin.canonicalize()? != bin {
            return Err(Error::new("selection", "Node runtime changed"));
        }
        let opened = launch()?;
        // Reattaching after a PATH change must keep protecting the executable
        // resolved when this PTY was first launched.
        if !opened.resumed {
            active.insert(opened.id, bin.to_owned());
        }
        Ok(opened)
    }

    #[cfg(target_os = "macos")]
    pub(super) fn while_runtime_idle<T>(
        &self,
        bin: &Path,
        op: impl FnOnce() -> Result<T>,
    ) -> Result<T> {
        self.projects.with_runtime_idle(bin, || {
            let sessions = flyenv_shared::lock(&self.packages.sessions)?;
            for (id, path) in sessions.iter() {
                if path == bin
                    && self
                        .terminals
                        .running(*id)
                        .map_err(|e| Error::new("terminal", e))?
                        == Some(true)
                {
                    return Err(Error::new(
                        "running",
                        "Finish project creation or stop the package script before uninstalling",
                    ));
                }
            }
            op()
        })
    }
}
