//! Operations owned by the desktop, never callable as MCP tools.
mod install;
use super::runtime::MemoryRequest;
use flyenv_shared::{Error, Result, preferences};
use serde_json::{Value, json};
use std::{path::Path, process::Command};
fn invalid() -> Error {
    Error::new("memory", "Invalid AI Memory desktop action")
}
fn settings(message: String) -> Error {
    Error::new("memory", message)
}
const PREFS: &str = "flyenv-plugin-ai-memory-v1.json";
pub(crate) fn rules(zh: bool) -> &'static str {
    if zh {
        include_str!("memory-rules.zh.md")
    } else {
        include_str!("memory-rules.md")
    }
}
pub(super) fn desktop(root: &Path, input: &MemoryRequest) -> Result<Value> {
    let args = &input.args;
    match input.method.as_str() {
        "readPreferences" if args.is_empty() => preferences::read(root, PREFS).map_err(settings),
        "writePreferences" if args.len() == 1 => {
            let target = &args[0];
            let valid = match target.as_object().map(|v| v.len()) {
                Some(1) if target["scope"] == "global" => true,
                Some(1) => target["projectId"]
                    .as_str()
                    .is_some_and(|s| uuid::Uuid::parse_str(s).is_ok()),
                Some(2) if target["scope"] == "project" => {
                    target["project_path"].as_str().is_some_and(|s| {
                        s.len() <= 8192 && Path::new(s).is_absolute() && !s.contains('\0')
                    })
                }
                _ => false,
            };
            if !valid {
                return Err(invalid());
            }
            preferences::write(root, PREFS, target).map_err(settings)?;
            Ok(json!(true))
        }
        "installRules" => Ok(install::run(args)),
        "rules" if args.len() == 1 => Ok(json!(rules(args[0].as_bool().ok_or_else(invalid)?))),
        "openDirectory" | "openTerminal" if args.len() == 1 => {
            let path = Path::new(
                args[0]
                    .as_str()
                    .filter(|s| s.len() <= 8192)
                    .ok_or_else(invalid)?,
            );
            if !path.is_absolute() || !path.is_dir() {
                return Err(invalid());
            }
            let mut app = Command::new("/usr/bin/open");
            if input.method == "openTerminal" {
                app.args(["-a", "/System/Applications/Utilities/Terminal.app"]);
            }
            if !app.arg(path.canonicalize()?).status()?.success() {
                return Err(Error::new("memory", "Directory unavailable"));
            }
            Ok(json!(true))
        }
        _ => Err(invalid()),
    }
}
