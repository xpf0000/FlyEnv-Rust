//! An explicitly accepted SDKMAN change, using its existing tools and one owned PTY.
#[cfg(target_os = "macos")]
mod setup;
use crate::{Candidate, catalog::identifier_token, snapshot};
use flyenv_platform::version_cache::Fingerprint;
use flyenv_shared::{Error, Result, lock};
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions, TerminalManager};
use serde::Deserialize;
#[cfg(target_os = "macos")]
pub(crate) use setup::Setup;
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
    installed: BTreeMap<String, snapshot::Identity>,
}

#[derive(Default)]
struct Listing {
    revision: u64,
    selection: Option<Selection>,
}

pub(super) struct Actions {
    terminals: Arc<TerminalManager>,
    active: Mutex<Option<u64>>,
    known: Mutex<BTreeMap<Candidate, Listing>>,
}

impl Actions {
    pub(super) fn new(terminals: Arc<TerminalManager>) -> Self {
        Self {
            terminals,
            active: Default::default(),
            known: Default::default(),
        }
    }

    pub(super) fn begin(&self, candidate: Candidate) -> Result<u64> {
        let mut known = lock(&self.known)?;
        let list = known.entry(candidate).or_default();
        list.revision += 1;
        list.selection = None;
        Ok(list.revision)
    }

    pub(super) fn catalog(
        &self,
        candidate: Candidate,
        root: PathBuf,
        revision: u64,
        snapshot: snapshot::Snapshot,
        entries: impl Iterator<Item = (String, bool)>,
    ) -> Result<()> {
        let mut known = lock(&self.known)?;
        let list = known.entry(candidate).or_default();
        if list.revision != revision {
            return Err(Error::new("superseded", "A newer SDKMAN query started"));
        }
        list.selection = Some(Selection {
            root,
            program: snapshot.program,
            entries: entries.collect(),
            installed: snapshot.installed,
        });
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
        let matched = known
            .get(&req.candidate)
            .and_then(|list| list.selection.as_ref())
            .filter(|selection| {
                selection.root == root
                    && selection.program == program
                    && selection.entries.get(&req.identifier) == Some(&installed)
            });
        let selection = matched
            .ok_or_else(|| Error::new("superseded", "Refresh the selected SDKMAN release"))?;
        for dir in ["bin", "etc", "var", "tmp", "archives", "candidates"] {
            verify_directory(&root.join(dir))?;
        }
        let family_root = root.join("candidates").join(family);
        verify_directory(&family_root)?;
        let path = family_root.join(&req.identifier);
        let unchanged = if installed {
            selection
                .installed
                .get(&req.identifier)
                .is_some_and(|previous| snapshot::identity(&path).as_ref().ok() == Some(previous))
        } else {
            matches!(path.symlink_metadata(), Err(error) if error.kind() == io::ErrorKind::NotFound)
        };
        if !unchanged {
            return Err(Error::new(
                "superseded",
                "The selected SDKMAN installation changed",
            ));
        }
        drop(known);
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
                    env: {
                        let mut env = flyenv_core::download::proxy_environment();
                        env.insert("SDKMAN_DIR".into(), root_string.into());
                        env.insert("BASH_ENV".into(), String::new());
                        env
                    },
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_refresh_disarms_the_candidate_and_late_results_cannot_rearm_it() {
        let actions = Actions::new(Arc::default());
        let root = tempfile::tempdir().unwrap();
        let init = root.path().join("init");
        std::fs::write(&init, "fixture").unwrap();
        let candidate = Candidate::Gradle;
        let publish = |revision| {
            actions.catalog(
                candidate,
                root.path().into(),
                revision,
                snapshot::Snapshot {
                    text: String::new(),
                    program: Fingerprint::read(&init).unwrap(),
                    installed: Default::default(),
                },
                [("9.4.1".into(), false)].into_iter(),
            )
        };
        let first = actions.begin(candidate).unwrap();
        publish(first).unwrap();
        let second = actions.begin(candidate).unwrap();
        assert!(publish(first).is_err());
        assert!(
            lock(&actions.known).unwrap()[&candidate]
                .selection
                .is_none()
        );
        publish(second).unwrap();
        assert!(
            lock(&actions.known).unwrap()[&candidate]
                .selection
                .is_some()
        );
    }

    #[test]
    fn a_replacement_under_an_unchanged_identifier_is_a_different_installation() {
        let root = tempfile::tempdir().unwrap();
        let v = root.path().join("8.14.3");
        std::fs::create_dir(&v).unwrap();
        let before = snapshot::identity(&v).unwrap();
        std::fs::rename(&v, root.path().join("old")).unwrap();
        std::fs::create_dir(&v).unwrap();
        assert!(before != snapshot::identity(&v).unwrap());
    }
}
