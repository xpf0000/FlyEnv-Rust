//! Kernel advisory locks replace legacy PID and reaper directories. Files are
//! never unlinked on release, and worker death releases the open descriptor.
use super::*;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};

pub(super) fn directory(parent: &Path, name: &str) -> Result<PathBuf> {
    if parent.canonicalize()? != parent {
        return Err(invalid());
    }
    let path = parent.join(name);
    if let Err(e) = fs::DirBuilder::new().mode(0o700).create(&path)
        && e.kind() != io::ErrorKind::AlreadyExists
    {
        return Err(e.into());
    }
    if !path.symlink_metadata()?.is_dir() || path.canonicalize()? != path {
        return Err(invalid());
    }
    Ok(path)
}

pub(super) fn acquire(dir: &Path, name: &str, check: impl Fn() -> Result<()>) -> Result<File> {
    check()?;
    if dir.canonicalize()? != dir {
        return Err(invalid());
    }
    let path = dir.join(format!("{name}.lock"));
    let file = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .mode(0o600)
        .open(&path)?;
    let meta = file.metadata()?;
    if !meta.is_file() || meta.nlink() != 1 {
        return Err(invalid());
    }
    loop {
        check()?;
        match file.try_lock() {
            Ok(()) => {
                let now = path.symlink_metadata()?;
                if path.canonicalize()? != path
                    || (meta.dev(), meta.ino()) != (now.dev(), now.ino())
                {
                    return Err(invalid());
                }
                return Ok(file);
            }
            Err(fs::TryLockError::WouldBlock) => thread::sleep(Duration::from_millis(75)),
            Err(fs::TryLockError::Error(e)) => return Err(e.into()),
        }
    }
}

pub(super) fn replace(dir: &Path, name: &str, bytes: &[u8]) -> Result<()> {
    if dir.canonicalize()? != dir {
        return Err(invalid());
    }
    let path = dir.join(name);
    if path.is_symlink() || path.try_exists()? {
        flyenv_core::files::checked_private_file(&path, dir)?;
    }
    let mut new = tempfile::NamedTempFile::new_in(dir)?;
    new.write_all(bytes)?;
    new.as_file().sync_all()?;
    new.persist(path).map_err(|e| e.error)?;
    Ok(())
}

pub(super) fn read(dir: &Path) -> Result<String> {
    let path = dir.join("generation");
    flyenv_core::files::checked_private_file(&path, dir)?;
    if path.metadata()?.len() != 36 {
        return Err(invalid());
    }
    let token = fs::read_to_string(path)?;
    uuid::Uuid::parse_str(&token).map_err(|_| invalid())?;
    Ok(token)
}

fn update(dir: &Path, force: bool) -> Result<String> {
    let until = Instant::now() + Duration::from_secs(5);
    let _owner = acquire(dir, "generation", || {
        if Instant::now() < until {
            Ok(())
        } else {
            Err(cancelled())
        }
    })?;
    if !force && dir.join("generation").try_exists()? {
        return read(dir);
    }
    let token = uuid::Uuid::new_v4().to_string();
    replace(dir, "generation", token.as_bytes())?;
    Ok(token)
}
pub(super) fn generation(dir: &Path) -> Result<String> {
    update(dir, false)
}
pub(super) fn invalidate(root: &Path) -> Result<File> {
    let dir = directory(&directory(root, "opensearch-dashboards")?, ".coordination")?;
    update(&dir, true)?;
    let deadline = Instant::now() + Duration::from_secs(5);
    acquire(&dir, "lifecycle", || {
        if Instant::now() >= deadline {
            return Err(Error::new(
                "dashboardsStopPartial",
                "Could not acquire the Dashboards lifecycle lock",
            ));
        }
        Ok(())
    })
}
