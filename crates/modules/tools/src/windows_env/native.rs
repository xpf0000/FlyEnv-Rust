use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use flyenv_platform::windows_environment::{raw_path, snapshot as variables};
use flyenv_platform::{command::command_output_with_limit, windows_helper::system_directory};
use std::{
    os::windows::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
    time::Duration,
};

fn script(source: &str) -> Result<Command> {
    let system = system_directory()?;
    let home = system.join(r"WindowsPowerShell\v1.0");
    let encoded = STANDARD.encode(
        source
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>(),
    );
    let mut command = Command::new(home.join("powershell.exe"));
    command
        .current_dir(system)
        .env("PSModulePath", home.join("Modules"))
        .creation_flags(0x0800_0000)
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-EncodedCommand",
            &encoded,
        ]);
    Ok(command)
}

fn output(command: &mut Command, seconds: u64) -> Result<String> {
    let value = command_output_with_limit(command, Duration::from_secs(seconds), 2 * 1024 * 1024)?;
    if !value.status.success() {
        return Err(Error::new(
            "environment",
            String::from_utf8_lossy(&value.stderr),
        ));
    }
    Ok(String::from_utf8(value.stdout)
        .map_err(|_| Error::new("environment", "Invalid Windows response"))?
        .trim_start_matches('\u{feff}')
        .to_owned())
}

fn resolve(path: &str) -> Option<String> {
    let path = std::fs::canonicalize(path).ok()?;
    let text = path.to_str()?;
    Some(if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else {
        text.strip_prefix(r"\\?\").unwrap_or(text).to_owned()
    })
}

pub(super) fn list() -> Result<Listing> {
    let variables = variables();
    let path = raw_path()?;
    Ok(listing(path, |entry| {
        if Path::new(entry).is_absolute() {
            let Some(raw) = resolve(entry) else {
                return (String::new(), true);
            };
            let error = !Path::new(&raw).exists();
            return (raw, error);
        }
        if entry.contains('%') || entry.contains("$env:") {
            let raw = expand(entry, |key| variables.get(key).cloned());
            let error = raw.is_empty() || !Path::new(&raw).exists();
            return (raw, error);
        }
        (String::new(), false)
    }))
}

pub(super) fn check(path: &str) -> Result<String> {
    if Path::new(path).is_absolute() && Path::new(path).exists() {
        return Ok(path.to_string());
    }
    let vars = variables();
    let value = expand(path, |key| vars.get(key).cloned());
    let value = value.trim();
    if Path::new(value).is_absolute()
        && let Some(raw) = resolve(value)
    {
        return Ok(raw);
    }
    Err(Error::new("environment", "Invalid path"))
}

pub(super) fn open(path: &str) -> Result<bool> {
    // A PATH entry is a directory, not an application to execute.
    if !Path::new(path).is_absolute() || !Path::new(path).is_dir() {
        return Ok(false);
    }
    let system = system_directory()?;
    let folder = system.parent().ok_or_else(unsupported)?;
    let mut child = Command::new(folder.join("explorer.exe"))
        .arg(path)
        .current_dir(folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(true)
}

pub(super) fn properties() -> Result<bool> {
    let _snapshot = variables();
    output(&mut script(include_str!("sysdm.ps1"))?, 181).map(|_| true)
}
