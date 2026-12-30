//! Only the fixed system hosts file, application mappings and the validated
//! public root certificate reach this code. No path comes from the bridge.
use flyenv_shared::{Error, Result};
use std::{
    path::Path,
    process::{Command, Stdio},
};

#[cfg(windows)]
fn file_manager(path: &Path) -> Result<Command> {
    use std::os::windows::process::CommandExt;
    let system = flyenv_platform::windows_helper::system_directory()?;
    let folder = system
        .parent()
        .ok_or_else(|| Error::new("open", "Missing Explorer directory"))?;
    let mut command = Command::new(folder.join("explorer.exe"));
    let raw = path
        .to_str()
        .ok_or_else(|| Error::new("path", "Invalid file path"))?;
    let conventional = raw.strip_prefix(r"\\?\").unwrap_or(raw);
    command
        .current_dir(folder)
        .raw_arg("/select,")
        .arg(conventional);
    Ok(command)
}

#[cfg(target_os = "linux")]
fn file_manager(path: &Path) -> Result<Command> {
    let parent = path
        .parent()
        .ok_or_else(|| Error::new("open", "Missing file directory"))?;
    let mut command = Command::new("/usr/bin/xdg-open");
    command.arg(parent);
    Ok(command)
}

pub(crate) fn show(path: &Path) -> Result<bool> {
    let mut child = file_manager(path)?
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(true)
}
