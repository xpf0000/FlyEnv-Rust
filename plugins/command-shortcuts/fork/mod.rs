use flyenv_shared::{Error, Result, preferences};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    path::Path,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

const FILE: &str = "flyenv-plugin-command-shortcuts-v1.json";
#[derive(Deserialize)]
#[serde(
    tag = "method",
    content = "input",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub(crate) enum Action {
    Read,
    Write(Value),
    ValidateDirectory(Location),
    OpenPath(Location),
    OpenTerminal(Value),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Location {
    path: String,
}
pub(crate) fn fault(code: &'static str) -> Error {
    Error::new(code, code)
}
fn invalid() -> Error {
    fault("invalidCatalog")
}
fn text(value: &Value) -> bool {
    value.as_str().is_some_and(|s| {
        !s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
            .is_empty()
    })
}
fn literal(value: &Value) -> bool {
    text(value) && !value.as_str().unwrap_or_default().contains('\0')
}

pub(crate) fn validate(value: &Value) -> Result<()> {
    let mut ids = HashSet::new();
    let mut unique = |v: &Value| {
        v["id"]
            .as_str()
            .is_some_and(|id| !id.is_empty() && ids.insert(id.to_owned()))
    };
    if value["version"] != 1 {
        return Err(invalid());
    }
    for folder in value["folders"].as_array().ok_or_else(invalid)? {
        if !unique(folder) || !text(&folder["name"]) || !literal(&folder["path"]) {
            return Err(invalid());
        }
        for item in folder["commands"].as_array().ok_or_else(invalid)? {
            if !unique(item) || !text(&item["description"]) || !literal(&item["command"]) {
                return Err(invalid());
            }
        }
    }
    Ok(())
}

fn read(root: &Path) -> Result<Value> {
    let path = root.join(FILE);
    match path.symlink_metadata() {
        Ok(meta) if meta.is_file() => (),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(json!({"version":1,"folders":[]}));
        }
        _ => return Err(invalid()),
    }
    let value: Value = preferences::read(root, FILE).map_err(|_| invalid())?;
    validate(&value)?;
    Ok(value)
}
fn directory(path: &str) -> Result<()> {
    if Path::new(path).is_absolute() && Path::new(path).is_dir() {
        Ok(())
    } else {
        Err(fault("invalidDirectory"))
    }
}
fn shell(input: &Value) -> Result<String> {
    let path = input["path"]
        .as_str()
        .ok_or_else(|| fault("invalidDirectory"))?;
    directory(path)?;
    let cd = format!("cd -- '{}'", path.replace('\'', r"'\''"));
    let command = match input.get("command") {
        None => cd,
        Some(value) if literal(value) => format!(
            "if {cd}; then\n{}\nelse\nfalse\nfi",
            value.as_str().ok_or_else(|| fault("invalidCommand"))?
        ),
        Some(_) => return Err(fault("invalidCommand")),
    };
    Ok(command)
}
fn terminal(input: &Value) -> Result<String> {
    let escaped = shell(input)?
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\r', "\\r")
        .replace('\n', "\\n");
    Ok(format!(
        "tell application \"Terminal\"\nactivate\ndo script \"{escaped}\"\nend tell"
    ))
}

fn spawn(command: &mut Command, failure: &'static str) -> Result<Child> {
    flyenv_platform::command::check_active()?;
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| fault(failure))
}
fn wait(mut child: Child, failure: &'static str) -> Result<Value> {
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return if status.success() {
                    Ok(json!(true))
                } else {
                    Err(fault(failure))
                };
            }
            Ok(None)
                if start.elapsed() < Duration::from_secs(60)
                    && flyenv_platform::command::check_active().is_ok() =>
            {
                std::thread::sleep(Duration::from_millis(25))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(fault(if failure == "launchFailed" {
                    "launchUnknown"
                } else {
                    failure
                }));
            }
        }
    }
}
// The host holds its admission guard through validation and process spawn only.
pub(crate) fn dispatch(root: &Path, action: Action, permit: impl Sized) -> Result<Value> {
    let (child, error) = match action {
        Action::Read => return read(root),
        Action::Write(value) => {
            validate(&value)?;
            read(root)?;
            preferences::write(root, FILE, &value).map_err(|_| fault("saveFailed"))?;
            return Ok(Value::Null);
        }
        Action::ValidateDirectory(loc) => {
            directory(&loc.path)?;
            return Ok(json!(true));
        }
        Action::OpenPath(loc) => {
            directory(&loc.path)?;
            (
                spawn(
                    Command::new("/usr/bin/open").arg(loc.path),
                    "pathOpenFailed",
                )?,
                "pathOpenFailed",
            )
        }
        Action::OpenTerminal(input) => {
            let script = terminal(&input)?;
            (
                spawn(
                    Command::new("/usr/bin/osascript").arg("-e").arg(script),
                    "launchFailed",
                )?,
                "launchFailed",
            )
        }
    };
    drop(permit);
    wait(child, error)
}
#[cfg(test)]
mod tests;
