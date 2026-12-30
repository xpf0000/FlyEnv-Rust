use std::{collections::BTreeMap, path::PathBuf};

use portable_pty::CommandBuilder;

/// Created by a trusted application provider. A desktop caller cannot submit an executable or argv.
#[derive(Debug, Default)]
pub enum Program {
    #[default]
    Shell,
    Executable {
        path: PathBuf,
        args: Vec<String>,
    },
    EchoExecutable {
        path: PathBuf,
        args: Vec<String>,
    },
    UserShell {
        args: Vec<String>,
    },
}

#[derive(Debug, Default)]
pub struct CommandSpec {
    pub program: Program,
    pub cwd: Option<PathBuf>,
    pub env: BTreeMap<String, String>,
}

impl CommandSpec {
    pub(crate) fn command_echo(&self) -> String {
        let Program::EchoExecutable { path, args } = &self.program else {
            return String::new();
        };
        std::iter::once(path.to_string_lossy().as_ref())
            .chain(args.iter().map(String::as_str))
            .map(display_command_argument)
            .collect::<Vec<_>>()
            .join(" ")
            + "\r\n"
    }

    pub(crate) fn build(&self) -> Result<CommandBuilder, String> {
        let mut command = match &self.program {
            Program::Shell => CommandBuilder::new_default_prog(),
            Program::Executable { path, args } | Program::EchoExecutable { path, args } => {
                if !path.is_absolute() {
                    return Err("terminal.invalid_executable".into());
                }
                let mut command = CommandBuilder::new(path);
                command.args(args);
                command
            }
            Program::UserShell { args } => {
                let mut command =
                    CommandBuilder::new(CommandBuilder::new_default_prog().get_shell());
                command.args(args);
                command
            }
        };
        if let Some(dir) = &self.cwd {
            if !dir.is_absolute() || !dir.is_dir() {
                return Err("terminal.invalid_directory".into());
            }
            command.cwd(dir);
        }
        // NodePTY asks EnvSync for the latest machine/user environment
        // when opening a shell. Explicit caller overrides still win. Never
        // replace the fixed environment of an elevated maintenance command.
        #[cfg(windows)]
        if matches!(self.program, Program::Shell | Program::UserShell { .. }) {
            let environment = flyenv_platform::windows_environment::snapshot();
            for (name, value) in environment.iter() {
                if !name.is_empty() && !name.contains(['=', '\0']) && !value.contains('\0') {
                    command.env(name, value);
                }
            }
        }
        for (name, value) in &self.env {
            if name.is_empty() || name.contains(['=', '\0']) || value.contains('\0') {
                return Err("terminal.invalid_environment".into());
            }
            command.env(name, value);
        }
        command.env("TERM", "xterm-256color");
        command.env("COLORTERM", "truecolor");
        Ok(command)
    }
}

/// Format one argument for terminal output, never for executing a command.
pub fn display_command_argument(value: &str) -> String {
    if !value.is_empty()
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_@%+=:,./-".contains(&c))
    {
        return value.to_owned();
    }
    // The echo is display-only. Keep control characters out of the terminal stream.
    let mut visible = String::new();
    for c in value.chars() {
        if c.is_control() {
            visible.extend(c.escape_default());
        } else {
            visible.push(c);
        }
    }
    format!("'{}'", visible.replace('\'', "'\\''"))
}
