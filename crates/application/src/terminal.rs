use crate::routes::{encode, parse};
use flyenv_core::package_manager::homebrew::{
    Confirmation, Formula, HomebrewCoordinator, PackageAction, PackageRequest,
};
use flyenv_shared::{Error, Result};
use flyenv_terminal::{CommandSpec, OpenMode, SessionOptions, TerminalManager};
use serde::Deserialize;
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Default)]
pub(crate) struct TerminalRuntime {
    pub(crate) terminals: std::sync::Arc<TerminalManager>,
    pub(crate) packages: std::sync::Arc<HomebrewCoordinator>,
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
    module: Option<String>,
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
            module: None,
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
    #[serde(deserialize_with = "flyenv_shared::wire::deserialize")]
    id: u64,
    #[serde(default)]
    #[serde(deserialize_with = "flyenv_shared::wire::deserialize")]
    after: u64,
    #[serde(default)]
    data: String,
    cols: Option<u16>,
    rows: Option<u16>,
}

fn terminal_error(message: impl ToString) -> Error {
    Error::new("terminal", message)
}

impl TerminalRuntime {
    pub(crate) fn new(
        terminals: std::sync::Arc<TerminalManager>,
        services: impl Fn() -> Result<Vec<flyenv_core::package_manager::homebrew::OwnedService>>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        Self {
            terminals,
            packages: std::sync::Arc::new(HomebrewCoordinator::watching(services)),
        }
    }

    pub(crate) fn request(
        &self,
        operation: &str,
        body: &str,
        lookup_formula: impl Fn(&str) -> Option<&'static str>,
    ) -> Result<String> {
        match operation {
            "open" => self.open(parse(body)?, lookup_formula),
            "closeAll" => {
                self.shutdown()?;
                encode(())
            }
            "read" | "write" | "resize" | "close" => self.session(operation, parse(body)?),
            _ => Err(Error::new("unknown_operation", operation)),
        }
    }

    pub(crate) fn catalog_open(
        &self,
        body: &str,
        lookup: impl FnOnce(
            &str,
            &flyenv_module_api::package_catalog::CatalogTarget,
        ) -> Result<flyenv_module_api::package_catalog::CatalogSpec>,
    ) -> Result<String> {
        use flyenv_module_api::package_catalog::CatalogOpen;
        flyenv_platform::command::check_active()?;
        let req: CatalogOpen = parse(body)?;
        let spec = lookup(&req.module, &req.target)?;
        if !spec.row_actions {
            return Err(Error::new(
                "unsupported_capability",
                "Catalog operations were not registered",
            ));
        }
        let options = SessionOptions {
            namespace: Some(req.module),
            key: req.key,
            cols: req
                .cols
                .try_into()
                .map_err(|_| Error::new("argument", "Invalid terminal width"))?,
            rows: req
                .rows
                .try_into()
                .map_err(|_| Error::new("argument", "Invalid terminal height"))?,
            mode: if req.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        };
        let confirmed = if req.confirmed {
            Confirmation::Confirmed
        } else {
            Confirmation::Required
        };
        encode(self.packages.open_catalog(
            &self.terminals,
            options,
            &spec,
            &req.target,
            confirmed,
        )?)
    }

    fn open(
        &self,
        req: Open,
        lookup_formula: impl Fn(&str) -> Option<&'static str>,
    ) -> Result<String> {
        flyenv_platform::command::check_active()?;
        if let Some(module) = &req.module
            && (module.is_empty()
                || module.len() > 64
                || !module
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'))
        {
            return Err(Error::new("argument", "invalid terminal module"));
        }
        let mut options = SessionOptions {
            namespace: req.module,
            key: req.key,
            cols: req.cols.unwrap_or(80),
            rows: req.rows.unwrap_or(24),
            mode: if req.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        };
        let action = match req.action {
            WireAction::Shell => {
                let command = CommandSpec {
                    cwd: req.cwd,
                    env: req.env,
                    ..Default::default()
                };
                return encode(
                    self.terminals
                        .open(options, "shell", command)
                        .map_err(terminal_error)?,
                );
            }
            WireAction::Version => PackageAction::Version,
            WireAction::Install => PackageAction::Install,
            WireAction::Uninstall => PackageAction::Uninstall,
        };
        if !req.env.is_empty() {
            return Err(terminal_error("terminal.environment_for_shell_only"));
        }
        let formula = lookup_formula(options.namespace.as_deref().unwrap_or_default())
            .ok_or_else(|| Error::new("unsupported_capability", "terminal.homebrew_unavailable"))?;
        // Older clients identified the default package provider solely by its session key.
        if options.namespace.is_none() {
            options.namespace = Some(formula.to_owned());
        }
        let request = PackageRequest {
            formula: Formula::new(formula).map_err(terminal_error)?,
            action,
            confirmation: if req.confirmed {
                Confirmation::Confirmed
            } else {
                Confirmation::Required
            },
        };
        encode(
            self.packages
                .open(&self.terminals, options, request, req.cwd)?,
        )
    }

    fn session(&self, operation: &str, req: Request) -> Result<String> {
        match operation {
            "read" => encode(
                self.terminals
                    .read(req.id, req.after)
                    .map_err(terminal_error)?,
            ),
            "write" => encode(
                self.terminals
                    .write(req.id, &req.data)
                    .map_err(terminal_error)?,
            ),
            "resize" => {
                let cols = req
                    .cols
                    .ok_or_else(|| terminal_error("terminal.invalid_size"))?;
                let rows = req
                    .rows
                    .ok_or_else(|| terminal_error("terminal.invalid_size"))?;
                encode(
                    self.terminals
                        .resize(req.id, cols, rows)
                        .map_err(terminal_error)?,
                )
            }
            "close" => encode(self.terminals.close(req.id).map_err(terminal_error)?),
            _ => Err(Error::new("unknown_operation", operation)),
        }
    }

    pub(crate) fn shutdown(&self) -> Result<()> {
        self.terminals.close_all().map_err(terminal_error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn request(runtime: &TerminalRuntime, action: &str, body: Value) -> Result<Value> {
        let response = runtime.request(action, &body.to_string(), |module| match module {
            "" | "legacy-provider" => Some("legacy-provider"),
            "second" => Some("another-formula"),
            _ => None,
        })?;
        Ok(serde_json::from_str(&response).unwrap())
    }

    #[test]
    fn package_operations_require_a_registered_formula_and_reject_caller_commands() {
        let runtime = TerminalRuntime::default();
        for (body, code) in [
            (
                json!({"action":"install","key":"pkg","module":"unknown","confirmed":true}),
                "unsupported_capability",
            ),
            (
                json!({"action":"install","key":"pkg","module":"second"}),
                "terminal",
            ),
            (
                json!({"action":"version","key":"pkg","formula":"caller-value"}),
                "argument",
            ),
            (
                json!({"action":"shell","key":"console","argv":["/bin/echo"]}),
                "argument",
            ),
        ] {
            assert_eq!(request(&runtime, "open", body).unwrap_err().code, code);
        }
    }

    #[test]
    #[cfg(unix)]
    fn scoped_packages_resume_legacy_sessions_and_scope_each_module_independently() {
        let runtime = TerminalRuntime::default();
        let open = |module: Option<&str>, resume: bool| {
            request(
                &runtime,
                "open",
                json!({"action":"version","key":"pkg","module":module,"resumeOnly":resume}),
            )
        };
        let first = open(None, false).unwrap();
        let resumed = open(Some("legacy-provider"), true).unwrap();
        assert_eq!(first["id"], resumed["id"]);
        assert_eq!(resumed["resumed"], true);
        assert_eq!(
            open(Some("second"), true).unwrap_err().message,
            "terminal.session_missing"
        );
        let second = open(Some("second"), false).unwrap();
        assert_ne!(first["id"], second["id"]);
        runtime.shutdown().unwrap();
        assert_eq!(
            request(&runtime, "read", json!({"id":first["id"]}))
                .unwrap_err()
                .message,
            "terminal.session_missing"
        );
    }
}
