use super::{AiCli, Install, Paths, discovery, sessions};
use flyenv_platform::command::command_output;
use flyenv_shared::{Error, Result, lock};
use flyenv_terminal::{CommandSpec, Opened, Program};
use serde::Deserialize;
use std::{process::Command, time::Duration};

// Pass all variable parts as individual argv entries. The fixed AppleScript
// quotes each operand for Terminal's shell and never interpolates script text.
const DISPATCH: &str = r#"on run argv
    set lineText to "cd " & (quoted form of (item 1 of argv)) & " &&"
    repeat with i from 2 to count argv
        set lineText to lineText & " " & (quoted form of (item i of argv))
    end repeat
    tell application "Terminal"
        if not running then
            activate
            do script lineText in front window
        else
            activate
            do script lineText
        end if
    end tell
end run"#;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Export {
    session: sessions::Launch,
    terminal: Install,
}

impl AiCli {
    pub(super) fn launch(&self, request: sessions::Launch) -> Result<bool> {
        if request.mode == sessions::Mode::Export {
            return Err(invalid());
        }
        let _guard = lock(&self.sessions)?;
        let paths = self.paths()?;
        let prepared = sessions::prepare(self.client, &paths, request)?;
        drop(_guard);
        let executable = discovery::command(self.client, &paths)?;
        let mut command = if paths.fixture {
            let recorder = paths.home.join("record");
            if !recorder.is_file() || recorder.canonicalize()? != recorder {
                return Err(invalid());
            }
            Command::new(recorder)
        } else {
            let mut cmd = Command::new("/usr/bin/osascript");
            cmd.args(["-e", DISPATCH, "--"]);
            cmd
        };
        command
            .current_dir(&paths.home)
            .arg(prepared.cwd)
            .arg(executable)
            .args(prepared.args);
        let timeout = Duration::from_secs(20);
        let output = if paths.fixture {
            command.env_clear().envs(environment(&paths)?);
            flyenv_platform::command::isolated_output(&mut command, timeout, || Ok(()))?
        } else {
            command_output(&mut command, timeout)?
        };
        if !output.status.success() {
            return Err(invalid());
        }
        Ok(true)
    }
    pub(super) fn export(&self, request: Export) -> Result<Opened> {
        if self.client != super::Client::Kimi
            || request.session.mode != sessions::Mode::Export
            || !(request.terminal.confirmed || request.terminal.resume_only)
        {
            return Err(invalid());
        }
        let _guard = lock(&self.sessions)?;
        let paths = self.paths()?;
        let owner = format!("export:{}", request.session.id);
        let options = self.options(&request.terminal);
        if let Some(existing) = self
            .terminals
            .existing(&options, &owner)
            .map_err(|e| Error::new("terminal", e))?
        {
            return Ok(existing);
        }
        let prepared = sessions::prepare(self.client, &paths, request.session)?;
        let path = discovery::command(self.client, &paths)?;
        let program = if paths.fixture {
            isolated_program(&paths, path, prepared.args)?
        } else if path.is_absolute() {
            Program::Executable {
                path,
                args: prepared.args,
            }
        } else {
            let mut args = vec!["kimi".into()];
            args.extend(prepared.args);
            Program::Executable {
                path: "/usr/bin/env".into(),
                args,
            }
        };
        self.terminals
            .open_managed(
                options,
                &owner,
                CommandSpec {
                    program,
                    cwd: Some(prepared.cwd),
                    env: environment(&paths)?,
                },
                || Ok(()),
            )
            .map_err(|e| Error::new("terminal", e))
    }
}
fn invalid() -> Error {
    Error::new("terminal", "Could not open this session")
}
pub(super) fn environment(paths: &Paths) -> Result<std::collections::BTreeMap<String, String>> {
    let mut env = std::collections::BTreeMap::new();
    let home = paths.home.to_str().ok_or_else(invalid)?;
    env.insert("HOME".into(), home.into());
    if paths.fixture {
        env.insert("PATH".into(), "/usr/bin:/bin".into());
        env.insert(
            "KIMI_CODE_HOME".into(),
            paths.config.to_string_lossy().into_owned(),
        );
    } else {
        let dirs = &paths.search;
        env.insert(
            "PATH".into(),
            std::env::join_paths(dirs)
                .map_err(|_| invalid())?
                .into_string()
                .map_err(|_| invalid())?,
        );
    }
    Ok(env)
}

pub(super) fn isolated_program(
    paths: &Paths,
    executable: std::path::PathBuf,
    arguments: Vec<String>,
) -> Result<Program> {
    if !paths.fixture
        || executable.canonicalize()? != executable
        || !executable.starts_with(&paths.home)
    {
        return Err(invalid());
    }
    let mut args = vec!["-i".to_owned(), "TERM=xterm-256color".into()];
    for (key, value) in environment(paths)? {
        args.push(format!("{key}={value}"))
    }
    args.push(executable.to_str().ok_or_else(invalid)?.into());
    args.extend(arguments);
    Ok(Program::Executable {
        path: "/usr/bin/env".into(),
        args,
    })
}
