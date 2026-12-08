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
    pub(crate) fn build(&self) -> Result<CommandBuilder, String> {
        let mut command = match &self.program {
            Program::Shell => CommandBuilder::new_default_prog(),
            Program::Executable { path, args } => {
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
