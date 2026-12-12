#[cfg(target_os = "macos")]
use super::catalog::installation::{Installation, formula_command};
use flyenv_module_api::service::{Phase, ServiceStatus};
use flyenv_shared::Error;
#[cfg(unix)]
use flyenv_terminal::Program;
use flyenv_terminal::{CommandSpec, OpenMode, Opened, SessionOptions, TerminalManager};
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, RwLock},
};
#[cfg(not(target_os = "macos"))]
pub(super) type Installation = ();
pub(super) type Prepared = (CommandSpec, Option<Installation>);
#[cfg(target_os = "macos")]
pub mod upgrade;

/// Only the registered service owner can opt into a generation-scoped stop.
/// Project processes never inherit this permission from their parent module.
pub struct OwnedService {
    pub module: &'static str,
    pub status: ServiceStatus,
    pub version: Option<String>,
    pub supports_upgrade_stop: bool,
}
type ServiceSnapshot = dyn Fn() -> flyenv_shared::Result<Vec<OwnedService>> + Send + Sync;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PackageAction {
    Version,
    Install,
    Uninstall,
}

impl PackageAction {
    fn verb(self) -> &'static str {
        match self {
            Self::Version => "version",
            Self::Install => "install",
            Self::Uninstall => "uninstall",
        }
    }
    fn changes_packages(self) -> bool {
        self != Self::Version
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Confirmation {
    Required,
    Confirmed,
}

/// The application obtains this value from a registered, trusted module declaration.
pub struct Formula<'a>(&'a str);

impl<'a> Formula<'a> {
    pub fn new(name: &'a str) -> Result<Self, String> {
        if name.len() > 128
            || !name.starts_with(|c: char| c.is_ascii_alphanumeric())
            || !name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"@+.-_".contains(&c))
        {
            return Err("terminal.invalid_brew_formula".into());
        }
        Ok(Self(name))
    }
}

pub struct PackageRequest<'a> {
    pub formula: Formula<'a>,
    pub action: PackageAction,
    pub confirmation: Confirmation,
}

#[derive(Default)]
pub struct HomebrewCoordinator {
    active_mutation: Mutex<Option<u64>>,
    services: Option<Box<ServiceSnapshot>>,
    changing: RwLock<Option<(Option<u64>, Installation)>>,
    #[cfg(target_os = "macos")]
    upgrades: upgrade::State,
}

impl HomebrewCoordinator {
    pub fn watching(
        services: impl Fn() -> flyenv_shared::Result<Vec<OwnedService>> + Send + Sync + 'static,
    ) -> Self {
        Self {
            services: Some(Box::new(services)),
            ..Self::default()
        }
    }

    /// A write lock at submission drains accepted launches. Stops never take this lock.
    pub fn start<T>(
        &self,
        terminals: &TerminalManager,
        bin: Option<&Path>,
        launch: impl FnOnce() -> flyenv_shared::Result<T>,
    ) -> flyenv_shared::Result<T> {
        #[cfg(target_os = "macos")]
        let flight = self.changing.read().unwrap_or_else(|p| p.into_inner());
        #[cfg(target_os = "macos")]
        if let Some((id, installation)) = flight.as_ref()
            && installation.contains(bin)
            && match id {
                None => true,
                Some(id) => {
                    terminals
                        .running(*id)
                        .map_err(|error| Error::new("terminal", error))?
                        == Some(true)
                }
            }
        {
            return Err(Error::new(
                "packageInUse",
                "Homebrew is changing this installation",
            ));
        }
        launch()
    }

    pub fn open(
        &self,
        terminals: &TerminalManager,
        options: SessionOptions,
        operation: PackageRequest<'_>,
        cwd: Option<PathBuf>,
    ) -> flyenv_shared::Result<Opened> {
        let owner = format!(
            "homebrew:{}:{}",
            operation.action.verb(),
            operation.formula.0
        );
        self.admit(
            terminals,
            options,
            &owner,
            operation.action.changes_packages(),
            operation.confirmation,
            || {
                #[cfg(target_os = "macos")]
                if operation.action.changes_packages() {
                    return formula_command(
                        None,
                        operation.action.verb(),
                        operation.formula.0,
                        cwd,
                    );
                }
                command(&operation, cwd)
                    .map(|spec| (spec, None))
                    .map_err(|s| Error::new("terminal", s))
            },
        )
    }

    pub(super) fn admit(
        &self,
        terminals: &TerminalManager,
        options: SessionOptions,
        owner: &str,
        changes: bool,
        confirmation: Confirmation,
        command: impl FnOnce() -> flyenv_shared::Result<Prepared>,
    ) -> flyenv_shared::Result<Opened> {
        let terminal_error = |s: String| flyenv_shared::Error::new("terminal", s);
        // A single admission lock covers the liveness check and receipt of the next PTY id.
        let mut active = self
            .active_mutation
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        if let Some(opened) = terminals
            .existing(&options, owner)
            .map_err(terminal_error)?
        {
            return Ok(opened);
        }
        if options.mode == OpenMode::ResumeOnly {
            return Err(terminal_error("terminal.session_missing".into()));
        }
        if changes {
            if let Some(id) = *active
                && terminals.running(id).map_err(terminal_error)? == Some(true)
            {
                return Err(terminal_error("terminal.brew_busy".into()));
            }
            if confirmation != Confirmation::Confirmed {
                return Err(terminal_error("terminal.confirmation_required".into()));
            }
        }
        let (spec, installation) = command()?;
        #[cfg(target_os = "macos")]
        let gate = if let Some(installation) = installation {
            let guard = self.changing.write().unwrap_or_else(|p| p.into_inner());
            if let Some(services) = &self.services {
                for OwnedService { status, .. } in services()? {
                    if (status.pid.is_some()
                        || matches!(
                            status.state,
                            Phase::Starting | Phase::Running | Phase::Stopping
                        ))
                        && installation.contains(status.bin.as_deref())
                    {
                        return Err(Error::new(
                            "serviceInUse",
                            "Stop running services in this Homebrew installation before changing packages",
                        ));
                    }
                }
            }
            Some((guard, installation))
        } else {
            None
        };
        // A service can finish launching while we inspect the catalog. Closing may
        // also begin while another terminal holds the session lifecycle lock.
        flyenv_platform::command::check_active()?;
        #[cfg(target_os = "macos")]
        let opened = if gate.is_some() {
            terminals.open_managed(options, owner, spec, || {
                flyenv_platform::command::check_active().map_err(|e| e.to_string())
            })
        } else {
            terminals.open(options, owner, spec)
        };
        #[cfg(not(target_os = "macos"))]
        let opened = terminals.open(options, owner, spec);
        let opened = opened.map_err(terminal_error)?;
        #[cfg(target_os = "macos")]
        if let Some((mut guard, installation)) = gate {
            *guard = Some((Some(opened.id), installation));
        }
        if changes {
            *active = Some(opened.id);
        }
        Ok(opened)
    }
}

#[cfg(unix)]
fn command(request: &PackageRequest<'_>, cwd: Option<PathBuf>) -> Result<CommandSpec, String> {
    Ok(CommandSpec {
        program: Program::UserShell {
            args: vec![
                "-l".into(),
                "-c".into(),
                "exec /bin/sh -c \"$FLYENV_BREW_RUNNER\"".into(),
            ],
        },
        cwd,
        env: [
            ("FLYENV_BREW_RUNNER".into(), include_str!("brew.sh").into()),
            ("FLYENV_BREW_ACTION".into(), request.action.verb().into()),
            ("FLYENV_BREW_FORMULA".into(), request.formula.0.into()),
        ]
        .into(),
    })
}

#[cfg(not(unix))]
fn command(_: &PackageRequest<'_>, _: Option<PathBuf>) -> Result<CommandSpec, String> {
    Err("terminal.brew_unsupported".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_single_formula_arguments_are_accepted() {
        for name in [
            "",
            "--help",
            "provider/../formula",
            "fake;cmd",
            "two names",
            "one\ntwo",
        ] {
            assert!(Formula::new(name).is_err(), "{name:?}");
        }
        assert!(Formula::new("test-formula@2.1").is_ok());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn shutdown_during_ownership_check_prevents_pty_submission() {
        use flyenv_platform::command::Cancellation;
        use std::{fs, os::unix::fs::PermissionsExt};

        let directory = tempfile::tempdir().unwrap();
        let prefix = directory.path().canonicalize().unwrap();
        let brew = prefix.join("brew");
        fs::create_dir(prefix.join("Cellar")).unwrap();
        fs::write(
            &brew,
            r#"#!/bin/sh
case "$1" in
    --prefix) echo "${0%/*}" ;;
    --cellar) echo "${0%/*}/Cellar" ;;
    *) touch "${0%/*}/changed" ;;
esac
"#,
        )
        .unwrap();
        fs::set_permissions(&brew, fs::Permissions::from_mode(0o700)).unwrap();
        let cancel = Cancellation::default();
        let coordinator = HomebrewCoordinator::watching(|| {
            Cancellation::current().unwrap().cancel();
            Ok(Vec::new())
        });
        let terminals = TerminalManager::default();
        let result = cancel.run(|| {
            coordinator.admit(
                &terminals,
                SessionOptions::new("shutdown-test"),
                "test",
                true,
                Confirmation::Confirmed,
                || formula_command(Some(&brew), "install", "nginx", None),
            )
        });
        if let Ok(opened) = &result {
            terminals.close(opened.id).unwrap();
        }
        assert!(
            result
                .unwrap_err()
                .message
                .contains("Application is closing")
        );
        assert!(coordinator.active_mutation.lock().unwrap().is_none());
        assert!(!prefix.join("changed").exists());
    }

    #[test]
    fn mutation_requires_explicit_confirmation() {
        let coordinator = HomebrewCoordinator::default();
        let terminals = TerminalManager::default();
        for action in [PackageAction::Install, PackageAction::Uninstall] {
            let operation = || PackageRequest {
                action,
                formula: Formula::new("test-formula").unwrap(),
                confirmation: Confirmation::Required,
            };
            let mut options = SessionOptions::new(action.verb());
            assert_eq!(
                coordinator
                    .open(&terminals, options.clone(), operation(), None)
                    .unwrap_err()
                    .message,
                "terminal.confirmation_required"
            );
            options.mode = OpenMode::ResumeOnly;
            assert_eq!(
                coordinator
                    .open(&terminals, options, operation(), None)
                    .unwrap_err()
                    .message,
                "terminal.session_missing"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn live_mutation_blocks_other_changes_until_process_exit() {
        let coordinator = HomebrewCoordinator::default();
        let terminals = TerminalManager::default();
        // Use an ordinary shell as the registered busy process. No system package command runs.
        let blocker = terminals
            .open(
                SessionOptions::new("busy-test"),
                "fixture",
                CommandSpec::default(),
            )
            .unwrap();
        *coordinator.active_mutation.lock().unwrap() = Some(blocker.id);
        let operation = || PackageRequest {
            action: PackageAction::Install,
            formula: Formula::new("test-formula").unwrap(),
            confirmation: Confirmation::Required,
        };
        assert_eq!(
            coordinator
                .open(&terminals, SessionOptions::new("other"), operation(), None)
                .unwrap_err()
                .message,
            "terminal.brew_busy"
        );
        terminals.close(blocker.id).unwrap();
        assert_eq!(
            coordinator
                .open(&terminals, SessionOptions::new("other"), operation(), None)
                .unwrap_err()
                .message,
            "terminal.confirmation_required"
        );
    }
}
