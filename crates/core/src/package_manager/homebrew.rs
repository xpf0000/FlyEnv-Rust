#[cfg(target_os = "macos")]
use super::catalog::installation::{Installation, formula_command, identify};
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
pub mod setup;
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Admission {
    ReadOnly,
    Change,
    PortChange,
    #[cfg(target_os = "macos")]
    Prerequisite,
}

#[derive(Default)]
pub struct HomebrewCoordinator {
    active_mutation: Mutex<Option<u64>>,
    active_port_mutation: Mutex<Option<u64>>,
    services: Option<Box<ServiceSnapshot>>,
    changing: RwLock<Option<(Option<u64>, Installation)>>,
    #[cfg(target_os = "macos")]
    upgrades: upgrade::State,
    #[cfg(target_os = "macos")]
    clients: Mutex<Vec<std::sync::Weak<PathBuf>>>,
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

    /// Clients owned by another module do not have a version-service stop target.
    /// Attach the reservation to their runtime so it survives navigation and stop retries.
    #[cfg(target_os = "macos")]
    pub fn reserve_client(
        &self,
        terminals: &TerminalManager,
        bin: &Path,
    ) -> flyenv_shared::Result<std::sync::Arc<PathBuf>> {
        self.start(terminals, Some(bin), || {
            let token = std::sync::Arc::new(bin.canonicalize()?);
            let mut clients = flyenv_shared::lock(&self.clients)?;
            clients.retain(|path| path.strong_count() > 0);
            clients.push(std::sync::Arc::downgrade(&token));
            Ok(token)
        })
    }

    #[cfg(target_os = "macos")]
    fn check_clients(&self, scope: &Installation) -> flyenv_shared::Result<()> {
        if flyenv_shared::lock(&self.clients)?
            .iter()
            .filter_map(std::sync::Weak::upgrade)
            .any(|p| scope.contains(Some(&p)))
        {
            return Err(Error::new(
                "serviceInUse",
                "Stop clients using this Homebrew installation before changing packages",
            ));
        }
        Ok(())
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
            if operation.action.changes_packages() {
                Admission::Change
            } else {
                Admission::ReadOnly
            },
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

    /// Keep a provider's prerequisite installation under the same mutation
    /// lock as commands launched from the Homebrew catalog.
    #[cfg(target_os = "macos")]
    pub fn open_prerequisite(
        &self,
        terminals: &TerminalManager,
        options: SessionOptions,
        owner: &str,
        confirmation: Confirmation,
        prepare: impl FnOnce() -> flyenv_shared::Result<CommandSpec>,
    ) -> flyenv_shared::Result<Opened> {
        self.open_prerequisite_with_brew(terminals, options, owner, confirmation, || {
            Ok((prepare()?, None))
        })
    }

    /// A provider that runs Homebrew before its own command shares the selected
    /// installation's service and launch gate with the normal package catalog.
    #[cfg(target_os = "macos")]
    pub fn open_prerequisite_with_brew(
        &self,
        terminals: &TerminalManager,
        options: SessionOptions,
        owner: &str,
        confirmation: Confirmation,
        prepare: impl FnOnce() -> flyenv_shared::Result<(CommandSpec, Option<PathBuf>)>,
    ) -> flyenv_shared::Result<Opened> {
        self.admit(
            terminals,
            options,
            owner,
            Admission::Prerequisite,
            confirmation,
            || {
                let (command, brew) = prepare()?;
                let installation = brew.as_deref().map(identify).transpose()?;
                Ok((command, installation))
            },
        )
    }

    pub(super) fn admit(
        &self,
        terminals: &TerminalManager,
        options: SessionOptions,
        owner: &str,
        admission: Admission,
        confirmation: Confirmation,
        command: impl FnOnce() -> flyenv_shared::Result<Prepared>,
    ) -> flyenv_shared::Result<Opened> {
        let changes = admission != Admission::ReadOnly;
        let terminal_error = |s: String| flyenv_shared::Error::new("terminal", s);
        // A single admission lock covers the liveness check and receipt of the next PTY id.
        let active = if admission == Admission::PortChange {
            &self.active_port_mutation
        } else {
            &self.active_mutation
        };
        let mut active = active.lock().unwrap_or_else(|p| p.into_inner());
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
            self.check_clients(&installation)?;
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
        let before_start = || flyenv_platform::command::check_active().map_err(|e| e.to_string());
        #[cfg(target_os = "macos")]
        let opened = if admission == Admission::PortChange {
            // sudo runs in the PTY foreground. macOS denies descendant
            // inspection even while sudo is still waiting for a password.
            terminals
                .reserve_interactive(options, owner, spec)
                .and_then(|pty| pty.launch(before_start))
        } else if gate.is_some() || admission == Admission::Prerequisite {
            terminals.open_managed(options, owner, spec, before_start)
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

#[cfg(target_os = "macos")]
fn command(_: &PackageRequest<'_>, cwd: Option<PathBuf>) -> Result<CommandSpec, String> {
    use super::catalog::locate;
    use flyenv_module_api::package_catalog::PackageSource;

    let program = match locate(PackageSource::Brew, false).map_err(|error| error.to_string())? {
        Some(path) => Program::Executable {
            path,
            args: vec!["--version".into()],
        },
        None => Program::Executable {
            path: "/bin/sh".into(),
            args: vec![
                "-c".into(),
                "printf '%s\\n' 'brew: executable unavailable in the login PATH and Homebrew prefixes' >&2; exit 127".into(),
            ],
        },
    };
    Ok(CommandSpec {
        program,
        cwd,
        ..Default::default()
    })
}

#[cfg(all(unix, not(target_os = "macos")))]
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

    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "requires macOS sudo password prompt, never supplies credentials"]
    fn port_password_prompt_allows_cancel_and_shutdown() {
        use std::{
            thread,
            time::{Duration, Instant},
        };

        let coordinator = HomebrewCoordinator::default();
        let terminals = TerminalManager::default();
        for shutdown in [false, true] {
            let script = "echo ready; /usr/bin/sudo -k -p PORT_PASSWORD /usr/bin/true || exit $?; echo unexpected";
            let spec = CommandSpec {
                program: Program::Executable {
                    path: "/bin/sh".into(),
                    args: vec!["-c".into(), script.into()],
                },
                ..Default::default()
            };
            let opened = coordinator
                .admit(
                    &terminals,
                    SessionOptions::new("port-prompt"),
                    "test",
                    Admission::PortChange,
                    Confirmation::Confirmed,
                    || Ok((spec, None)),
                )
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(5);
            loop {
                let batch = terminals.read(opened.id, 0).unwrap();
                if batch.data.contains("PORT_PASSWORD") {
                    assert!(batch.data.starts_with("ready"));
                    break;
                }
                assert!(!batch.finished && Instant::now() < deadline, "{batch:?}");
                thread::sleep(Duration::from_millis(20));
            }
            thread::sleep(Duration::from_millis(200));
            assert_eq!(terminals.running(opened.id).unwrap(), Some(true));
            if shutdown {
                terminals.close_all().unwrap();
            } else {
                terminals.write(opened.id, "\x03").unwrap();
                while !terminals.read(opened.id, 0).unwrap().finished {
                    assert!(Instant::now() < deadline);
                    thread::sleep(Duration::from_millis(20));
                }
                let result = terminals.read(opened.id, 0).unwrap();
                assert!(result.canceled);
                assert!(!result.data.contains("unexpected"));
                terminals.close(opened.id).unwrap();
            }
            assert_eq!(terminals.running(opened.id).unwrap(), None);
        }
    }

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
                Admission::Change,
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
    #[cfg(target_os = "macos")]
    #[test]
    fn prerequisite_keeps_mutation_admission_until_its_process_tree_is_closed() {
        use std::{
            fs, thread,
            time::{Duration, Instant},
        };
        let coordinator = HomebrewCoordinator::default();
        let terminals = TerminalManager::default();
        let temp = tempfile::tempdir().unwrap();
        let marker = temp.path().join("child-pid");
        let prerequisite = || {
            Ok(CommandSpec {
                program: Program::Executable {
                    path: PathBuf::from("/bin/sh"),
                    args: vec![
                        "-c".into(),
                        "trap '' HUP; /bin/sleep 20 & echo $! > \"$1\"; /bin/sleep 0.5".into(),
                        "test".into(),
                        marker.to_str().unwrap().to_owned(),
                    ],
                },
                cwd: None,
                env: Default::default(),
            })
        };
        let opened = coordinator
            .open_prerequisite(
                &terminals,
                SessionOptions::new("prerequisite"),
                "fixture",
                Confirmation::Confirmed,
                prerequisite,
            )
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(4);
        let child = loop {
            if let Some(pid) = fs::read_to_string(&marker)
                .ok()
                .and_then(|data| data.trim().parse::<i32>().ok())
            {
                assert!(pid > 1);
                break pid;
            }
            assert!(Instant::now() < deadline);
            assert_eq!(terminals.running(opened.id).unwrap(), Some(true));
            thread::sleep(Duration::from_millis(15));
        };
        thread::sleep(Duration::from_millis(750));
        let ordinary = || {
            coordinator.admit(
                &terminals,
                SessionOptions::new("next"),
                "fixture",
                Admission::Change,
                Confirmation::Confirmed,
                || Err(Error::new("fixture", "ready")),
            )
        };
        assert_eq!(ordinary().unwrap_err().message, "terminal.brew_busy");
        terminals.close(opened.id).unwrap();
        let alive = std::process::Command::new("/bin/ps")
            .args(["-o", "stat=", "-p", &child.to_string()])
            .output()
            .unwrap();
        assert!(
            !alive.status.success()
                || String::from_utf8_lossy(&alive.stdout)
                    .trim()
                    .starts_with('Z')
        );
        assert_eq!(ordinary().unwrap_err().code, "fixture");

        let ordinary = coordinator
            .admit(
                &terminals,
                SessionOptions::new("active"),
                "fixture",
                Admission::Change,
                Confirmation::Confirmed,
                || prerequisite().map(|command| (command, None)),
            )
            .unwrap();
        let blocked = coordinator.open_prerequisite(
            &terminals,
            SessionOptions::new("second"),
            "fixture",
            Confirmation::Confirmed,
            || Err(Error::new("fixture", "must not prepare")),
        );
        assert_eq!(blocked.unwrap_err().message, "terminal.brew_busy");
        terminals.close(ordinary.id).unwrap();
    }
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn reserved_clients_exclude_overlapping_mutations_in_both_orders() -> flyenv_shared::Result<()> {
    let home = tempfile::tempdir()?;
    let prefix = home.path().canonicalize()?;
    let cellar = prefix.join("Cellar");
    let rack = cellar.join("client");
    std::fs::create_dir_all(&rack)?;
    let bin = rack.join("client");
    std::fs::write(&bin, "")?;
    let manager = TerminalManager::default();
    let coordinator = HomebrewCoordinator::watching(|| Ok(vec![]));
    let scope = Installation {
        prefix,
        cellar: cellar.clone(),
        racks: Some(vec![rack]),
        independent: vec![],
    };
    let first = coordinator.reserve_client(&manager, &bin)?;
    let second = coordinator.reserve_client(&manager, &bin)?;
    drop(first);
    assert_eq!(
        coordinator.check_clients(&scope).unwrap_err().code,
        "serviceInUse"
    );
    coordinator.check_clients(&Installation {
        racks: Some(vec![cellar.join("other")]),
        ..scope.clone()
    })?;
    drop(second);
    coordinator.check_clients(&scope)?;
    *coordinator.changing.write().unwrap() = Some((None, scope));
    assert_eq!(
        coordinator.reserve_client(&manager, &bin).unwrap_err().code,
        "packageInUse"
    );
    Ok(())
}
