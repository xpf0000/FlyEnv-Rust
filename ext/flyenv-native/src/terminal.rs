//! Compatibility routes for the existing TSX/desktop protocol. Command specifications are never decoded from JSON.
use std::{collections::BTreeMap, path::PathBuf};

use flyenv_core::package_manager::homebrew::{
    Confirmation, Formula, HomebrewCoordinator, PackageAction, PackageRequest,
};
use flyenv_terminal::{CommandSpec, OpenMode, SessionOptions, TerminalManager};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Default)]
pub(crate) struct TerminalBridge {
    pub(crate) terminals: TerminalManager,
    packages: HomebrewCoordinator,
}

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum WireAction {
    #[default]
    Shell,
    Version,
    Install,
    Uninstall,
}

#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct Open {
    key: String,
    action: WireAction,
    confirmed: bool,
    resume_only: bool,
    cols: Option<u16>,
    rows: Option<u16>,
    cwd: Option<PathBuf>,
    env: BTreeMap<String, String>,
}

impl Default for Open {
    fn default() -> Self {
        Self {
            key: String::new(),
            action: WireAction::Shell,
            confirmed: false,
            resume_only: false,
            cols: None,
            rows: None,
            cwd: None,
            env: BTreeMap::new(),
        }
    }
}

#[derive(Deserialize)]
struct Request {
    id: u64,
    #[serde(default)]
    after: u64,
    #[serde(default)]
    data: String,
    cols: Option<u16>,
    rows: Option<u16>,
}

impl TerminalBridge {
    pub(crate) fn dispatch(
        &self,
        action: &str,
        args: Value,
        formula: &str,
    ) -> Result<Value, String> {
        if action == "terminal.closeAll" {
            self.terminals.close_all()?;
            return Ok(Value::Null);
        }
        if action == "terminal.open" {
            let req: Open = serde_json::from_value(args).map_err(|e| e.to_string())?;
            let options = SessionOptions {
                namespace: None,
                key: req.key,
                cols: req.cols.unwrap_or(80),
                rows: req.rows.unwrap_or(24),
                mode: if req.resume_only {
                    OpenMode::ResumeOnly
                } else {
                    OpenMode::CreateOrResume
                },
            };
            let package_action = match req.action {
                WireAction::Version => PackageAction::Version,
                WireAction::Install => PackageAction::Install,
                WireAction::Uninstall => PackageAction::Uninstall,
                WireAction::Shell => {
                    return Ok(json!(self.terminals.open(
                        options,
                        "shell",
                        CommandSpec {
                            cwd: req.cwd,
                            env: req.env,
                            ..Default::default()
                        }
                    )?));
                }
            };
            if !req.env.is_empty() {
                return Err("terminal.environment_for_shell_only".into());
            }
            let operation = PackageRequest {
                formula: Formula::new(formula)?,
                action: package_action,
                confirmation: if req.confirmed {
                    Confirmation::Confirmed
                } else {
                    Confirmation::Required
                },
            };
            return Ok(json!(self.packages.open(
                &self.terminals,
                options,
                operation,
                req.cwd
            )?));
        }
        let req: Request = serde_json::from_value(args).map_err(|e| e.to_string())?;
        match action {
            "terminal.read" => return Ok(json!(self.terminals.read(req.id, req.after)?)),
            "terminal.write" => self.terminals.write(req.id, &req.data)?,
            "terminal.resize" => self.terminals.resize(
                req.id,
                req.cols.ok_or("terminal.invalid_size")?,
                req.rows.ok_or("terminal.invalid_size")?,
            )?,
            "terminal.close" => return Ok(json!(self.terminals.close(req.id)?)),
            _ => return Err("terminal.unknown_action".into()),
        }
        Ok(Value::Null)
    }
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use std::{
        thread,
        time::{Duration, Instant},
    };

    use super::TerminalBridge;
    use std::sync::LazyLock;

    fn dispatch(action: &str, args: serde_json::Value) -> Result<serde_json::Value, String> {
        static BRIDGE: LazyLock<TerminalBridge> = LazyLock::new(TerminalBridge::default);
        BRIDGE.dispatch(action, args, "nginx")
    }
    #[cfg(unix)]
    use serde_json::Value;
    use serde_json::json;

    #[cfg(unix)]
    struct OpenSession(u64);

    #[cfg(unix)]
    impl OpenSession {
        fn open(request: Value) -> Self {
            Self(
                dispatch("terminal.open", request).unwrap()["id"]
                    .as_u64()
                    .unwrap(),
            )
        }

        fn write(&self, text: &str) {
            dispatch("terminal.write", json!({"id":self.0, "data":text})).unwrap();
        }

        fn read_until(&self, predicate: impl Fn(&str, &Value) -> bool) -> (String, Value) {
            let mut next = 0;
            let mut text = String::new();
            let start = Instant::now();
            loop {
                let batch = dispatch("terminal.read", json!({"id":self.0,"after":next})).unwrap();
                next = batch["next"].as_u64().unwrap();
                text.push_str(batch["data"].as_str().unwrap());
                if predicate(&text, &batch) {
                    return (text, batch);
                }
                assert!(
                    start.elapsed() < Duration::from_secs(20),
                    "Timed out: {text:?}; {batch}"
                );
                thread::sleep(Duration::from_millis(20));
            }
        }
    }

    #[cfg(unix)]
    impl Drop for OpenSession {
        fn drop(&mut self) {
            dispatch("terminal.close", json!({"id":self.0})).unwrap();
        }
    }

    #[test]
    fn mutation_requires_explicit_confirmation() {
        for action in ["install", "uninstall"] {
            let result = dispatch("terminal.open", json!({"key":action,"action":action}));
            assert_eq!(result.unwrap_err(), "terminal.confirmation_required");
            let resume = dispatch(
                "terminal.open",
                json!({"key":action,"action":action,"resumeOnly":true,"confirmed":true}),
            );
            assert_eq!(resume.unwrap_err(), "terminal.session_missing");
        }
    }

    #[cfg(unix)]
    #[test]
    #[ignore = "requires the user's Homebrew installation; reads its version only"]
    fn installed_homebrew_reports_version_through_pty() {
        let session = OpenSession::open(json!({"key":"brew-version-test", "action":"version"}));
        let (text, state) = session.read_until(|_, batch| batch["finished"] == true);
        assert!(text.contains("Homebrew "), "{text:?}");
        assert_eq!(state["code"], 0);
        println!("{}", text.trim());
    }

    #[cfg(unix)]
    #[test]
    fn real_pty_drives_the_shipped_nsh_emulator_with_scrollback_sgr_and_cursor_moves() {
        use nsh_base::{TerminalColor, TerminalEmulator, TerminalSize, VtEmulator};

        let session = OpenSession::open(json!({
            "key":"screen-test", "action":"shell", "cols":24, "rows":3,
            "env":{"SHELL":"/bin/sh","HOME":"/tmp","HISTFILE":"/dev/null","LC_ALL":"en_US.UTF-8"}
        }));
        session.write("printf '\\033cfirst\\nsecond\\nthird\\nfourth\\nOLD\\r\\033[2K\\033[31m中文\\033[0m\\033[1D!'; exit 0\r");
        let (output, batch) = session.read_until(|_, state| state["finished"] == true);
        assert_eq!(batch["code"], 0);
        let mut emulator = VtEmulator::new(TerminalSize::new(24, 3), 10);
        emulator.feed(output.as_bytes());
        let lines: Vec<_> = (0..emulator.line_count())
            .map(|n| emulator.line(n))
            .collect();
        assert!(lines.len() > 3, "scrollback was empty: {lines:?}");
        assert!(lines.iter().any(|line| line.text().contains("fourth")));
        assert!(lines.iter().any(|line| {
            line.runs
                .iter()
                .any(|r| r.style.fg == Some(TerminalColor::Indexed(1)) && r.text.contains('中'))
        }));
        assert!(lines.iter().any(|line| line.text().contains('!')));
        assert!(!lines.iter().any(|line| line.text().contains("OLD")));
    }
}
