//! The UI may only request the bundled installer for this application's root.
use crate::{
    AppContext,
    routes::{encode, parse},
};
use flyenv_platform::helper::maintenance::{self, TerminalInstall};
use flyenv_shared::{Error, Result};
use flyenv_terminal::{CommandSpec, OpenMode, Program, SessionOptions};
use serde::Deserialize;

mod data;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Open {
    cols: u16,
    rows: u16,
    resume_only: bool,
}

impl AppContext {
    pub(super) fn helper_terminal(&self, body: &str) -> Result<String> {
        let args: Open = parse(body)?;
        let manager = &self.terminal.terminals;
        let options = SessionOptions {
            namespace: Some("settings".into()),
            key: "flyenv-helper".into(),
            cols: args.cols,
            rows: args.rows,
            mode: if args.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        };
        let owner = "settings.helperTerminal";
        let terminal_error = |e: String| Error::new("terminal", e);
        if let Some(existing) = manager.existing(&options, owner).map_err(terminal_error)? {
            if !args.resume_only {
                return Err(Error::new(
                    "helperBusy",
                    "FlyEnv helper installation is already in progress",
                ));
            }
            return encode(existing);
        }
        if args.resume_only {
            return Err(terminal_error("terminal.session_missing".into()));
        }
        flyenv_platform::command::check_active()?;
        let installation = TerminalInstall::prepare(&self.root)?;
        let command = CommandSpec {
            program: Program::Executable {
                path: "/usr/bin/sudo".into(),
                args: installation.arguments(),
            },
            cwd: Some("/".into()),
            ..Default::default()
        };
        let profile = self.root.clone();
        let opened = manager
            .reserve_interactive(options, owner, command)
            .map_err(terminal_error)?
            .after_success(Box::new(move || {
                installation
                    .verify(|| data::after_ready(&profile))
                    .map_err(|e| e.message)
            }))
            .launch(|| flyenv_platform::command::check_active().map_err(|e| e.to_string()))
            .map_err(terminal_error)?;
        encode(opened)
    }

    pub(super) fn helper_check(&self, body: &str, repair: bool) -> Result<String> {
        parse::<crate::licensing::Empty>(body)?;
        if repair {
            let installed = maintenance::repair(&self.root, || data::after_ready(&self.root))?;
            encode(installed)
        } else {
            maintenance::check()?;
            encode(true)
        }
    }
}
