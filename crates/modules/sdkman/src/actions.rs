//! An explicitly accepted SDKMAN change, using its existing tools and one owned PTY.
use crate::{Candidate, catalog::identifier_token, snapshot};
use flyenv_platform::version_cache::Fingerprint;
use flyenv_shared::{Error, Result, lock};
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions, TerminalManager};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Operation {
    Install,
    Uninstall,
}

impl Operation {
    fn name(self) -> &'static str {
        match self {
            Self::Install => "install",
            Self::Uninstall => "uninstall",
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Request {
    candidate: Candidate,
    identifier: String,
    action: Operation,
    confirmed: bool,
    resume_only: bool,
    cols: u16,
    rows: u16,
}

struct Selection {
    root: PathBuf,
    program: Fingerprint,
    entries: BTreeMap<String, bool>,
}

pub(super) struct Actions {
    terminals: Arc<TerminalManager>,
    active: Mutex<Option<u64>>,
    known: Mutex<BTreeMap<Candidate, Selection>>,
}

impl Actions {
    pub(super) fn new(terminals: Arc<TerminalManager>) -> Self {
        Self {
            terminals,
            active: Default::default(),
            known: Default::default(),
        }
    }

    pub(super) fn catalog(
        &self,
        candidate: Candidate,
        root: PathBuf,
        entries: impl Iterator<Item = (String, bool)>,
    ) -> Result<()> {
        let program = Fingerprint::read(&root.join("bin/sdkman-init.sh"))?;
        lock(&self.known)?.insert(
            candidate,
            Selection {
                root,
                program,
                entries: entries.collect(),
            },
        );
        Ok(())
    }

    pub(super) fn open(
        &self,
        req: Request,
        cache: &flyenv_platform::version_cache::VersionCache,
    ) -> Result<Opened> {
        if !identifier_token(&req.identifier) || req.identifier == "current" {
            return Err(Error::new("argument", "Select a valid SDKMAN release"));
        }
        let family = req.candidate.name();
        let operation = req.action.name();
        let options = SessionOptions {
            namespace: Some("sdkman".to_owned()),
            key: format!("{family}-{operation}-{}", req.identifier),
            cols: req.cols,
            rows: req.rows,
            mode: if req.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        };
        let tty = |error| Error::new("terminal", error);
        let mut active = lock(&self.active)?;
        if let Some(found) = self
            .terminals
            .existing(&options, "sdkman-change")
            .map_err(tty)?
        {
            return Ok(found);
        }
        if req.resume_only {
            return Err(tty("terminal.session_missing".into()));
        }
        if !req.confirmed {
            return Err(Error::new("confirmation", "Confirm the SDKMAN change"));
        }
        if let Some(id) = *active
            && self.terminals.running(id).map_err(tty)? == Some(true)
        {
            return Err(Error::new("busy", "An SDKMAN change is already running"));
        }
        let root = snapshot::installed_root()?
            .ok_or_else(|| Error::new("sdkmanMissing", "SDKMAN is missing"))?;
        let installed = matches!(req.action, Operation::Uninstall);
        let known = lock(&self.known)?;
        let program = Fingerprint::read(&root.join("bin/sdkman-init.sh"))?;
        let matched = known.get(&req.candidate).is_some_and(|selection| {
            selection.root == root
                && selection.program == program
                && selection.entries.get(&req.identifier) == Some(&installed)
        });
        if !matched {
            return Err(Error::new(
                "superseded",
                "Refresh the selected SDKMAN release",
            ));
        }
        drop(known);
        for dir in ["bin", "etc", "var", "tmp", "archives", "candidates"] {
            verify_directory(&root.join(dir))?;
        }
        let family_root = root.join("candidates").join(family);
        verify_directory(&family_root)?;
        let path = family_root.join(&req.identifier);
        let unchanged = if installed {
            path.is_dir()
        } else {
            matches!(path.symlink_metadata(), Err(error) if error.kind() == io::ErrorKind::NotFound)
        };
        if !unchanged {
            return Err(Error::new(
                "superseded",
                "The selected SDKMAN installation changed",
            ));
        }
        let shell = snapshot::bash(cache)?;
        let root_string = root
            .to_str()
            .ok_or_else(|| Error::new("path", "Invalid SDKMAN path"))?;
        let args = vec![
            "--noprofile".into(),
            "--norc".into(),
            "-c".into(),
            r#". "$SDKMAN_DIR/bin/sdkman-init.sh" || exit
[ "$SDKMAN_DIR" = "$1" ] && [ "$SDKMAN_CANDIDATES_DIR" = "$1/candidates" ] || exit 1
sdk "$2" "$3" "$4""#
                .into(),
            "flyenv-sdkman".into(),
            root_string.into(),
            operation.into(),
            family.into(),
            req.identifier,
        ];
        let opened = self
            .terminals
            .open(
                options,
                "sdkman-change",
                CommandSpec {
                    program: Program::Executable { path: shell, args },
                    cwd: Some(root.clone()),
                    env: BTreeMap::from([
                        ("SDKMAN_DIR".to_owned(), root_string.into()),
                        ("BASH_ENV".to_owned(), String::new()),
                    ]),
                },
            )
            .map_err(tty)?;
        *active = Some(opened.id);
        Ok(opened)
    }
}

fn verify_directory(path: &Path) -> Result<()> {
    match path.symlink_metadata() {
        Ok(meta) if meta.is_dir() && path.canonicalize()? == path => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
        Ok(_) => Err(Error::new("ownership", "SDKMAN directory changed")),
    }
}
