//! A fixed pure-pw sibling, no shell, no persistent stdin file, no password
//! in argv, environment, logs or error text. Two lines cover the interactive
//! prompts independently of how the tool buffers its stdout.
use super::{PASSWD, PDB, User};
use flyenv_platform::command::check_active;
use flyenv_shared::{Error, Result};
use std::{
    fs::OpenOptions,
    io::{Read, Write},
    net::Shutdown,
    os::{
        fd::OwnedFd,
        unix::{
            fs::{MetadataExt, OpenOptionsExt},
            net::UnixStream,
        },
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

fn unavailable() -> Error {
    Error::new("selection", "Select a Pure-FTPd installation with pure-pw")
}
// The installation prefix comes from discovery. A custom daemon may sit
// directly in its prefix, whereas package managers use bin/ or sbin/.
pub(super) fn tool(install_dir: &Path) -> Result<PathBuf> {
    let exe = install_dir.join("bin/pure-pw");
    if !install_dir.is_absolute() || exe.canonicalize().map_err(|_| unavailable())? != exe {
        return Err(unavailable());
    }
    let mut file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&exe)?;
    let meta = file.metadata()?;
    if !meta.is_file() || meta.mode() & 0o111 == 0 || meta.len() > 128 * 1024 * 1024 {
        return Err(unavailable());
    }
    let mut header = [0; 16];
    file.read_exact(&mut header)?;
    #[cfg(target_os = "macos")]
    let native = (header[..4] == [0xcf, 0xfa, 0xed, 0xfe] && header[12..16] == [2, 0, 0, 0])
        || matches!(&header[..4], [0xca, 0xfe, 0xba, 0xbe | 0xbf]);
    #[cfg(target_os = "linux")]
    let native = header.starts_with(b"\x7fELF");
    if !native {
        return Err(unavailable());
    }
    Ok(exe)
}

pub(super) fn add(tool: &Path, stage: &Path, item: &User) -> Result<()> {
    let owner = Path::new(&item.dir).metadata()?;
    if !owner.is_dir() || owner.uid() == 0 || owner.gid() == 0 {
        return Err(Error::new(
            "directory",
            "Pure-FTPd requires a non-root directory owner and group",
        ));
    }
    let mut command = Command::new(tool);
    command.args([
        "useradd",
        &item.user,
        "-u",
        &owner.uid().to_string(),
        "-g",
        &owner.gid().to_string(),
        "-d",
        &item.dir,
    ]);
    let (input, mut sender) = UnixStream::pair()?;
    sender.set_write_timeout(Some(Duration::from_millis(300)))?;
    for _ in 0..2 {
        sender.write_all(item.pass.as_bytes())?;
        sender.write_all(b"\n")?;
    }
    sender.shutdown(Shutdown::Write)?;
    command.stdin(Stdio::from(OwnedFd::from(input)));
    run(command, stage)
}
pub(super) fn delete(tool: &Path, stage: &Path, user: &str) -> Result<()> {
    let mut command = Command::new(tool);
    command.args(["userdel", user]).stdin(Stdio::null());
    run(command, stage)
}
fn run(mut command: Command, stage: &Path) -> Result<()> {
    check_active()?;
    let mut child = command
        .arg("-f")
        .arg(stage.join(PASSWD))
        .arg("-F")
        .arg(stage.join(PDB))
        .arg("-m")
        .current_dir(stage)
        .env_clear()
        .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
        .env("HOME", stage)
        .env("TMPDIR", stage)
        .env("LANG", "C")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let deadline = Instant::now() + Duration::from_secs(20);
    let result = (|| loop {
        check_active()?;
        if let Some(status) = child.try_wait()? {
            if status.success() {
                return Ok(());
            }
            return Err(Error::new("purePw", format!("pure-pw failed ({status})")));
        }
        if Instant::now() >= deadline {
            return Err(Error::new("timeout", "pure-pw timed out"));
        }
        thread::sleep(Duration::from_millis(20));
    })();
    if result.is_err() && child.try_wait().ok().flatten().is_none() {
        // An exit racing kill is harmless once wait confirms the owned child exited.
        let _ = child.kill();
        child.wait()?;
    }
    result
}
