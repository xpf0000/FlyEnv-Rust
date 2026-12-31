use super::*;
use flyenv_core::service_files as files;
#[cfg(windows)]
use flyenv_platform::windows_private;
#[cfg(unix)]
use rustix::fs::{Access, Mode, OFlags, access, open};
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

fn permission(path: &Path, cause: impl Into<std::io::Error>) -> Error {
    Error::new(
        "permission",
        format!(
            "etcd must reopen {} for writing: {}",
            path.display(),
            cause.into()
        ),
    )
}

/// Check the actual open modes needed when reopening an already serving member.
/// Do not create probe files in live WAL/snap directories or acquire the DB lock.
pub(super) fn reopenable(profile: &Path, data: &Path, wal: &Path, root: &Path) -> Result<()> {
    let member = data.join("member");
    for dir in [profile, data, &member, &member.join("snap"), wal] {
        if dir.is_symlink() {
            return Err(Error::new("ownership", dir.display()));
        }
        if !dir.try_exists()? {
            continue;
        }
        if dir.canonicalize()? != dir || !dir.is_dir() {
            return Err(Error::new("ownership", dir.display()));
        }
        #[cfg(windows)]
        windows_private::check_directory_write(dir).map_err(|e| permission(dir, e))?;
        #[cfg(unix)]
        access(dir, Access::WRITE_OK | Access::EXEC_OK).map_err(|e| permission(dir, e))?;
    }
    let check = |path: &Path| -> Result<()> {
        files::checked_private_file(path, root)?;
        #[cfg(windows)]
        windows_private::check_file_write(path).map_err(|e| permission(path, e))?;
        #[cfg(unix)]
        open(
            path,
            OFlags::RDWR | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(|e| permission(path, e))?;
        Ok(())
    };
    let db = member.join("snap/db");
    if db.try_exists()? || db.is_symlink() {
        check(&db)?;
    }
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

/// A release marker identifies the software, not the live member. The database
/// changes on writes and WAL segments rotate, so track the DB and directory
/// identities, not sizes, timestamps or individual segment names.
#[derive(PartialEq, Eq, serde::Serialize)]
pub(super) struct MemberIdentity {
    db: (u64, u64),
    wal: (u64, u64),
    data: (u64, u64),
}

impl MemberIdentity {
    pub(super) fn read(data: &Path, wal: &Path) -> Result<Self> {
        let changed = || {
            Error::new(
                "ownership",
                format!(
                    "Missing or incomplete etcd member in {}. Restore its original data and WAL before restarting.",
                    data.display()
                ),
            )
        };
        let identity = |path: &Path, dir: bool| {
            let meta = fs::symlink_metadata(path).map_err(|_| changed())?;
            if (dir && !meta.is_dir()) || (!dir && (!meta.is_file() || meta.len() == 0)) {
                return Err(changed());
            }
            #[cfg(windows)]
            {
                if dir {
                    windows_private::directory_index(path)
                } else {
                    windows_private::shared_file_index(path)
                }
                .map_err(|_| changed())
            }
            #[cfg(unix)]
            Ok((meta.dev(), meta.ino()))
        };
        let member = Self {
            data: identity(data, true)?,
            db: identity(&data.join("member/snap/db"), false)?,
            wal: identity(wal, true)?,
        };
        for entry in fs::read_dir(wal)? {
            let path = entry?.path();
            if path.extension().is_some_and(|ext| ext == "wal") {
                identity(&path, false)?;
                return Ok(member);
            }
        }
        Err(changed())
    }
}
