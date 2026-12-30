//! Windows Toolbox port queries use the account's local PowerShell. This
//! route has no UAC or Helper fallback, including after taskkill failures.
use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use flyenv_platform::{
    command::{command_output, command_output_with_limit},
    windows_helper::system_directory,
};
use std::{os::windows::process::CommandExt, process::Command, time::Duration};

fn read(script: &str, megabytes: u64) -> Result<Vec<Value>> {
    let home = system_directory()?.join(r"WindowsPowerShell\v1.0");
    let encoded = STANDARD.encode(
        script
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>(),
    );
    let result = command_output_with_limit(
        Command::new(home.join("powershell.exe"))
            .current_dir(&home)
            .env("PSModulePath", home.join("Modules"))
            .creation_flags(0x0800_0000)
            .args(["-NoProfile", "-NonInteractive", "-EncodedCommand", &encoded]),
        Duration::from_secs(60),
        megabytes * 1024 * 1024,
    )?;
    if !result.status.success() {
        return Err(Error::new(
            "portQuery",
            String::from_utf8_lossy(&result.stderr),
        ));
    }
    let raw = std::str::from_utf8(&result.stdout).map_err(|_| invalid())?;
    Ok(
        match serde_json::from_str(raw.trim_start_matches('\u{feff}')).map_err(|_| invalid())? {
            Value::Array(rows) => rows,
            Value::Null => vec![],
            row => vec![row],
        },
    )
}

fn number(value: &Value) -> Result<u32> {
    if let Some(pid) = value.as_u64().and_then(|n| n.try_into().ok()) {
        return Ok(pid);
    }
    value
        .as_str()
        .filter(|n| n.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|n| n.parse().ok())
        .ok_or_else(invalid)
}

pub(super) fn owners(port: u16) -> Result<Vec<u32>> {
    let script = include_str!("tcp.ps1").replace("#PORT#", &port.to_string());
    let mut roots = vec![];
    for item in read(&script, 2)? {
        let pid = number(&item)?;
        if pid != 0 && !roots.contains(&pid) {
            roots.push(pid)
        }
    }
    Ok(roots)
}

pub(super) fn list() -> Result<Vec<Row>> {
    read(include_str!("list.ps1"), 10)?
        .into_iter()
        .map(|row| {
            Ok(Row {
                pid: number(&row["ProcessId"])?,
                ppid: number(&row["ParentProcessId"])?,
                command: row["CommandLine"].as_str().unwrap_or_default().to_owned(),
                created: row["Created"].as_str().unwrap_or_default().to_owned(),
                user: String::new(),
            })
        })
        .collect()
}

pub(super) fn stop(pids: &[u32]) -> Result<()> {
    let system = system_directory()?;
    let exe = system.join("taskkill.exe");
    let mut args = vec!["/F".to_string()];
    for pid in pids {
        if *pid < 2 {
            return Err(invalid());
        }
        args.extend(["/PID".into(), pid.to_string()]);
    }
    if exe.as_os_str().len() + args.join(" ").len() + 4 >= 32767 {
        return Err(Error::new(
            "portStop",
            "Windows stop command exceeds the command-line limit",
        ));
    }
    let result = command_output(
        Command::new(exe)
            .args(args)
            .current_dir(system)
            .creation_flags(0x0800_0000),
        Duration::from_secs(10),
    )?;
    if result.status.success()
        || (result.status.code().is_some()
            && pids
                .iter()
                .copied()
                .all(flyenv_platform::process::pid_missing))
    {
        return Ok(());
    }
    Err(Error::new(
        "portStop",
        format!(
            "taskkill {}: {}",
            result.status,
            String::from_utf8_lossy(&result.stderr)
        ),
    ))
}
