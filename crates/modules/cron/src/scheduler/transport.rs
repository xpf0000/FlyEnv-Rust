use flyenv_platform::command::command_output;
use flyenv_shared::{Error, Result};
use std::{
    ffi::OsStr,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

pub(super) struct Transport {
    program: PathBuf,
}
impl Transport {
    pub fn system() -> Self {
        Self {
            program: "/usr/bin/crontab".into(),
        }
    }
    #[cfg(test)]
    pub fn private(path: &Path) -> Self {
        Self {
            program: path.to_owned(),
        }
    }
    fn run(&self, arg: &OsStr) -> Result<std::process::Output> {
        let mut command = Command::new(&self.program);
        command.env("LC_ALL", "C").arg(arg);
        Ok(command_output(&mut command, Duration::from_secs(5))?)
    }
    pub fn read(&self) -> Result<String> {
        let output = self.run(OsStr::new("-l"))?;
        if !output.status.success() {
            let msg = String::from_utf8_lossy(&output.stderr);
            let reason = msg.trim().strip_prefix("crontab: ").unwrap_or(msg.trim());
            if output.status.code() == Some(1)
                && output.stdout.is_empty()
                && reason
                    .strip_prefix("no crontab for ")
                    .is_some_and(|name| !name.is_empty() && !name.contains(char::is_whitespace))
            {
                return Ok(String::new());
            }
            return Err(Error::new(
                "schedulerRead",
                format!("Could not read the user crontab: {}", msg.trim()),
            ));
        }
        String::from_utf8(output.stdout).map_err(|_| {
            Error::new(
                "schedulerEncoding",
                "The crontab is not UTF-8. Its contents have been preserved.",
            )
        })
    }
    pub fn install(&self, owner: &Path, expected: &str, text: &str) -> Result<()> {
        let mut file = tempfile::NamedTempFile::new_in(owner)?;
        file.write_all(text.as_bytes())?;
        file.as_file().sync_all()?;
        if self.read()? != expected {
            return Err(super::conflict());
        }
        let output = self.run(file.path().as_os_str())?;
        if !output.status.success() {
            return Err(Error::new(
                "schedulerWrite",
                format!(
                    "Could not install the crontab: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ),
            ));
        }
        Ok(())
    }
}
pub(super) struct AccountLock(fs::File);

impl Drop for AccountLock {
    fn drop(&mut self) {
        // A concurrently forked child can briefly retain this open file description.
        let _ = self.0.unlock();
    }
}

pub(super) fn account_lock(directory: &Path) -> Result<AccountLock> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    // SAFETY: reading the effective UID has no pointer arguments.
    let uid = unsafe { libc::geteuid() };
    let path = directory.join(format!("flyenv-user-crontab-{uid}.lock"));
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&path)?;
    let md = file.metadata()?;
    if !md.is_file() || md.uid() != uid || md.nlink() != 1 || md.mode() & 0o077 != 0 {
        return Err(Error::new("ownership", "Untrusted crontab lock"));
    }
    file.try_lock()
        .map_err(|_| Error::new("inUse", "Another FlyEnv scheduler update is running"))?;
    let lease = AccountLock(file);
    let current = path.symlink_metadata()?;
    if current.dev() != md.dev() || current.ino() != md.ino() {
        return Err(super::conflict());
    }
    Ok(lease)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn releasing_account_lock_allows_reentry_while_a_duplicate_is_open() {
        let directory = tempfile::tempdir().unwrap();
        let lease = account_lock(directory.path()).unwrap();
        let inherited = lease.0.try_clone().unwrap();
        assert!(matches!(account_lock(directory.path()), Err(error) if error.code == "inUse"));

        drop(lease);
        let next_lease = account_lock(directory.path()).unwrap();
        drop(inherited);
        assert!(matches!(account_lock(directory.path()), Err(error) if error.code == "inUse"));
        drop(next_lease);
    }
}
