use std::{collections::BTreeMap, path::PathBuf};

use portable_pty::CommandBuilder;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Action {
    #[default]
    Shell,
    Version,
    Install,
    Uninstall,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Open {
    pub key: String,
    pub action: Action,
    pub confirmed: bool,
    pub resume_only: bool,
    pub cols: Option<u16>,
    pub rows: Option<u16>,
    cwd: Option<PathBuf>,
    env: BTreeMap<String, String>,
}

impl Open {
    pub fn command(&self) -> Result<CommandBuilder, String> {
        if matches!(self.action, Action::Install | Action::Uninstall) && !self.confirmed {
            return Err("terminal.confirmation_required".into());
        }
        let mut command = match self.action {
            Action::Shell => CommandBuilder::new_default_prog(),
            action => brew(action)?,
        };
        if let Some(dir) = &self.cwd {
            if !dir.is_absolute() || !dir.is_dir() {
                return Err("terminal.invalid_directory".into());
            }
            command.cwd(dir);
        }
        for (name, value) in &self.env {
            if name.is_empty() || name.contains(['=', '\0']) || value.contains('\0') {
                return Err("terminal.invalid_environment".into());
            }
            if self.action != Action::Shell {
                return Err("terminal.environment_for_shell_only".into());
            }
            command.env(name, value);
        }
        command.env("TERM", "xterm-256color");
        command.env("COLORTERM", "truecolor");
        Ok(command)
    }
}

// The user's login shell sources its normal profile. The fixed POSIX runner
// then finds brew in that environment. No caller-controlled text is shell source.
#[cfg(unix)]
fn brew(action: Action) -> Result<CommandBuilder, String> {
    let mut command = CommandBuilder::new(CommandBuilder::new_default_prog().get_shell());
    command.args(["-l", "-c", "exec /bin/sh -c \"$FLYENV_BREW_RUNNER\""]);
    command.env("FLYENV_BREW_RUNNER", include_str!("brew.sh"));
    let verb = match action {
        Action::Version => "version",
        Action::Install => "install",
        Action::Uninstall => "uninstall",
        Action::Shell => return Err("terminal.invalid_brew_action".into()),
    };
    command.env("FLYENV_BREW_ACTION", verb);
    Ok(command)
}

#[cfg(not(unix))]
fn brew(_: Action) -> Result<CommandBuilder, String> {
    Err("terminal.brew_unsupported".into())
}
