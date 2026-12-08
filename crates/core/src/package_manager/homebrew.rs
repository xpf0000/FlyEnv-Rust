#[cfg(unix)]
use flyenv_terminal::Program;
use flyenv_terminal::{CommandSpec, OpenMode, Opened, SessionOptions, TerminalManager};
use std::{path::PathBuf, sync::Mutex};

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
}

impl HomebrewCoordinator {
    pub fn open(
        &self,
        terminals: &TerminalManager,
        options: SessionOptions,
        operation: PackageRequest<'_>,
        cwd: Option<PathBuf>,
    ) -> Result<Opened, String> {
        let owner = format!(
            "homebrew:{}:{}",
            operation.action.verb(),
            operation.formula.0
        );
        // A single admission lock covers the liveness check and receipt of the next PTY id.
        let mut active = self
            .active_mutation
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        if let Some(opened) = terminals.existing(&options, &owner)? {
            return Ok(opened);
        }
        if options.mode == OpenMode::ResumeOnly {
            return Err("terminal.session_missing".into());
        }
        if operation.action.changes_packages() {
            if let Some(id) = *active
                && terminals.running(id)? == Some(true)
            {
                return Err("terminal.brew_busy".into());
            }
            if operation.confirmation != Confirmation::Confirmed {
                return Err("terminal.confirmation_required".into());
            }
        }
        let spec = command(&operation, cwd)?;
        let opened = terminals.open(options, &owner, spec)?;
        if operation.action.changes_packages() {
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
                    .unwrap_err(),
                "terminal.confirmation_required"
            );
            options.mode = OpenMode::ResumeOnly;
            assert_eq!(
                coordinator
                    .open(&terminals, options, operation(), None)
                    .unwrap_err(),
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
                .unwrap_err(),
            "terminal.brew_busy"
        );
        terminals.close(blocker.id).unwrap();
        assert_eq!(
            coordinator
                .open(&terminals, SessionOptions::new("other"), operation(), None)
                .unwrap_err(),
            "terminal.confirmation_required"
        );
    }
}
