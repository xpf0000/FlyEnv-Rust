use super::*;
use flyenv_core::files;
use rustix::fs::{Access, Mode, OFlags, access, open};

fn permission(path: &Path, cause: rustix::io::Errno) -> Error {
    Error::new(
        "permission",
        format!(
            "etcd must reopen {} for writing: {}",
            path.display(),
            std::io::Error::from(cause)
        ),
    )
}

/// Check the actual open modes needed when reopening an already serving member.
/// Do not create probe files in live WAL/snap directories or acquire the DB lock.
pub(super) fn reopenable(profile: &Path, root: &Path) -> Result<()> {
    for sub in ["", "data", "data/member", "data/member/snap", "wal"] {
        let dir = if sub.is_empty() {
            profile.to_path_buf()
        } else {
            profile.join(sub)
        };
        if dir.is_symlink() {
            return Err(Error::new("ownership", dir.display()));
        }
        if !dir.try_exists()? {
            continue;
        }
        if dir.canonicalize()? != dir || !dir.is_dir() {
            return Err(Error::new("ownership", dir.display()));
        }
        access(&dir, Access::WRITE_OK | Access::EXEC_OK).map_err(|e| permission(&dir, e))?;
    }
    let check = |path: &Path| -> Result<()> {
        files::checked_private_file(path, root)?;
        open(
            path,
            OFlags::RDWR | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(|e| permission(path, e))?;
        Ok(())
    };
    let db = profile.join("data/member/snap/db");
    if db.try_exists()? || db.is_symlink() {
        check(&db)?;
    }
    let wal = profile.join("wal");
    if wal.is_dir() {
        for entry in fs::read_dir(wal)? {
            let path = entry?.path();
            if path.extension().is_some_and(|ext| ext == "wal") {
                check(&path)?;
            }
        }
    }
    Ok(())
}
