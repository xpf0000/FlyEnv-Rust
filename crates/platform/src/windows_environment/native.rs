use super::{Values, registry_output};
use crate::{command::command_output_with_limit, windows_helper::system_directory};
use flyenv_shared::{Error, Result};
use std::{os::windows::process::CommandExt, process::Command, time::Duration};

fn script(source: &str) -> Result<Command> {
    let system = system_directory()?;
    let home = system.join(r"WindowsPowerShell\v1.0");
    let mut command = Command::new(home.join("powershell.exe"));
    command
        .current_dir(system)
        .env("PSModulePath", home.join("Modules"))
        .creation_flags(0x0800_0000)
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            source,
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

#[derive(serde::Deserialize)]
pub struct ShellUser {
    pub documents: std::path::PathBuf,
    pub home: std::path::PathBuf,
    pub warning: String,
}

/// CurrentUser changes belong only to the original process. Successful
/// policy repair is reused until exit, whereas failures remain retryable.
pub fn shell_user() -> Result<ShellUser> {
    static REPAIRED: std::sync::Mutex<bool> = std::sync::Mutex::new(false);
    let _environment = super::snapshot();
    let mut done = flyenv_shared::lock(&REPAIRED)?;
    let mut process = script(include_str!("shell-user.ps1"))?;
    process.env("FLYENV_SHELL_POLICY", if *done { "skip" } else { "repair" });
    let user: ShellUser = serde_json::from_str(&output(&mut process, 30)?)
        .map_err(|_| Error::new("shell", "Invalid Windows project shell response"))?;
    *done = user.warning.is_empty();
    Ok(user)
}

pub fn raw_path() -> Result<String> {
    let direct =
        script(include_str!("path-read.ps1")).and_then(|mut command| output(&mut command, 30));
    if let Ok(path) = direct {
        return Ok(path);
    }
    crate::command::check_active()?;
    let system = system_directory()?;
    let text = output(
        Command::new(system.join("reg.exe"))
            .current_dir(system)
            .creation_flags(0x0800_0000)
            .args([
                "query",
                r"HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
                "/v",
                "Path",
            ]),
        30,
    )?;
    registry_output(&text).ok_or_else(|| {
        Error::new(
            "environment",
            "Failed to parse machine PATH from reg.exe output",
        )
    })
}

pub(super) fn read() -> (Values, Duration) {
    let mut values: Values = std::env::vars_os()
        .filter_map(|(key, value)| {
            Some((
                key.into_string().ok()?.to_ascii_lowercase(),
                value.into_string().ok()?,
            ))
        })
        .collect();
    let mut ttl = Duration::from_secs(5);
    if let Ok(mut cmd) = script(include_str!("variables.ps1"))
        && let Ok(body) = output(&mut cmd, 60)
        && let Ok(fresh) = serde_json::from_str::<Values>(&body)
    {
        values.extend(
            fresh
                .into_iter()
                .map(|(name, value)| (name.to_ascii_lowercase(), value)),
        );
        ttl = Duration::from_secs(300);
    }
    if let Ok(directory) = system_directory() {
        let registry = values.remove("path").unwrap_or_default();
        values.insert(
            "path".into(),
            format!(
                r"{};{}\WindowsPowerShell\v1.0;C:\Program Files\RedHat\Podman;{}",
                directory.display(),
                directory.display(),
                registry
            ),
        );
    }
    (values, ttl)
}
pub fn notify() {
    let _ = std::thread::Builder::new()
        .name("windows-environment-notification".into())
        .spawn(|| {
            if let Ok(mut command) = script(include_str!("broadcast.ps1")) {
                let _ = output(&mut command, 30);
            }
        });
}
