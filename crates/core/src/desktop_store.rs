//! Read-only checks for a provider recognizing a pre-existing desktop store.
//! Providers decide which layouts and launch records can establish continuity.
use crate::{download::managed_zip::directory_entry_matches, service_files};
use flyenv_platform::{
    command::check_active,
    discovery::version_components,
    paths::{ServerPaths, check_profile},
    version_cache::Fingerprint,
};
use flyenv_shared::{Error, Result};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

fn changed() -> Error {
    Error::new(
        "ownership",
        "Cannot verify the original FlyEnv service files",
    )
}

/// Return the exact server directory for a verified desktop installation.
/// Only check its parents here. The provider must check the directory itself.
pub fn installation(module: &Path, bin: &Path, version: &str) -> Result<PathBuf> {
    let profile = module.parent().ok_or_else(changed)?;
    let paths = ServerPaths::for_service_profile(profile)?.ok_or_else(changed)?;
    let name = module
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(changed)?;
    let install = paths.app.join(name).join(version);
    if version_components(version).is_none()
        || bin != install.join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
    {
        return Err(changed());
    }
    check_profile(&install)?;
    check_profile(module)?;
    check_profile(&paths.server)?;
    for dir in [
        profile,
        module,
        &paths.run,
        &paths.server,
        &paths.app,
        &paths.app.join(name),
        &install,
    ] {
        trusted(dir)?;
    }
    trusted(bin)?;
    Ok(paths.server.join(name))
}

/// Refuse redirected paths, other owners, shared write access and aliased files.
pub fn trusted(path: &Path) -> Result<()> {
    let meta = path.symlink_metadata()?;
    if (!meta.is_dir() && !meta.is_file()) || path.canonicalize()? != path {
        return Err(changed());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        // SAFETY: geteuid takes no arguments and always returns the effective uid.
        if meta.uid() != unsafe { libc::geteuid() } || meta.mode() & 0o022 != 0 {
            return Err(changed());
        }
    }
    if meta.is_dir() {
        #[cfg(windows)]
        flyenv_platform::windows_private::directory_index(path)?;
    } else {
        service_files::checked_private_file(path, path.parent().ok_or_else(changed)?)?;
    }
    Ok(())
}

pub fn check_tree(root: &Path) -> Result<()> {
    let mut stack = vec![root.to_owned()];
    while let Some(dir) = stack.pop() {
        trusted(&dir)?;
        for entry in fs::read_dir(&dir)? {
            check_active()?;
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                stack.push(entry.path());
            } else {
                trusted(&entry.path())?;
            }
        }
    }
    Ok(())
}

pub fn open_file(path: &Path) -> Result<File> {
    trusted(path)?;
    #[cfg(unix)]
    let file = {
        use rustix::fs::{Mode, OFlags, open};
        let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
        File::from(open(path, flags, Mode::empty()).map_err(std::io::Error::from)?)
    };
    #[cfg(windows)]
    let file = flyenv_platform::windows_private::open(path, false)?;
    if !file.metadata()?.is_file() || !directory_entry_matches(path, &file)? {
        return Err(changed());
    }
    Ok(file)
}

#[cfg(unix)]
pub fn open_directory(path: &Path) -> Result<File> {
    use rustix::fs::{Mode, OFlags, open};
    check_profile(path)?;
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::DIRECTORY;
    let file = File::from(open(path, flags, Mode::empty()).map_err(std::io::Error::from)?);
    if !directory_entry_matches(path, &file)? {
        return Err(changed());
    }
    Ok(file)
}

/// Only the newest nonempty startup output in the provider's scope is evidence.
/// Opening the next release's log before a switch may create an empty file.
#[derive(PartialEq, Eq)]
pub struct History {
    path: PathBuf,
    // On macOS opening an existing log for append may change ctime
    // without writing anything. Compare stable snapshots, retaining the
    // full fingerprint (including ctime) within each individual read.
    #[cfg(unix)]
    object: (u64, u64, u32, u32, u32),
    #[cfg(windows)]
    identity: Fingerprint,
    size: u64,
    modified: std::time::SystemTime,
    tail_digest: [u8; 32],
}

impl History {
    pub fn read(
        root: &Path,
        accepts: impl Fn(&str) -> bool,
        matches: impl Fn(&str, &str) -> bool,
    ) -> Result<Self> {
        trusted(root)?;
        let prefix = format!(
            "{}-",
            root.file_name()
                .and_then(|v| v.to_str())
                .ok_or_else(changed)?
        );
        let mut candidates = Vec::new();
        for entry in fs::read_dir(root)? {
            check_active()?;
            let entry = entry?;
            let name = entry.file_name();
            let Some(version) = name
                .to_str()
                .and_then(|s| s.strip_prefix(&prefix))
                .and_then(|s| s.strip_suffix("-start-out.log"))
            else {
                continue;
            };
            if version_components(version).is_some() && accepts(version) {
                trusted(&entry.path())?;
                let meta = entry.metadata()?;
                if meta.len() != 0 {
                    candidates.push((meta.modified()?, entry.path(), version.to_owned()));
                }
            }
        }
        candidates.sort_unstable();
        let (time, path, version) = candidates.pop().ok_or_else(changed)?;
        if candidates.last().is_some_and(|(t, ..)| *t == time) {
            return Err(changed());
        }
        let identity = Fingerprint::read(&path)?;
        let mut file = open_file(&path)?;
        const LIMIT: u64 = 4 * 1024 * 1024;
        let meta = file.metadata()?;
        let size = meta.len();
        if size == 0 || meta.modified()? != time {
            return Err(changed());
        }
        let start = size.saturating_sub(LIMIT);
        file.seek(SeekFrom::Start(start))?;
        let mut bytes = Vec::new();
        (&mut file).take(LIMIT).read_to_end(&mut bytes)?;
        if bytes.len() as u64 != size - start {
            return Err(changed());
        }
        let text = String::from_utf8_lossy(&bytes);
        let tail = if start == 0 {
            &text
        } else {
            text.split_once('\n').ok_or_else(changed)?.1
        };
        if !matches(&version, tail)
            || !directory_entry_matches(&path, &file)?
            || identity != Fingerprint::read(&path)?
        {
            return Err(changed());
        }
        Ok(Self {
            path,
            #[cfg(unix)]
            object: {
                use std::os::unix::fs::MetadataExt;
                (meta.dev(), meta.ino(), meta.uid(), meta.gid(), meta.mode())
            },
            #[cfg(windows)]
            identity,
            size,
            modified: time,
            tail_digest: Sha256::digest(&bytes).into(),
        })
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{os::unix::fs::PermissionsExt, thread, time::Duration};

    fn log() -> std::io::Result<(tempfile::TempDir, PathBuf)> {
        let temp = tempfile::tempdir()?;
        let dir = temp.path().canonicalize()?.join("rnacos");
        fs::create_dir(&dir)?;
        let path = dir.join("rnacos-0.8.6-start-out.log");
        fs::write(&path, b"ok\n\xff")?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
        Ok((temp, path))
    }

    fn read(path: &Path) -> Result<History> {
        History::read(path.parent().ok_or_else(changed)?, |_| true, |_, _| true)
    }

    #[test]
    fn append_open_metadata_change_preserves_only_the_same_history() {
        let (_temp, path) = log().unwrap();
        let original = read(&path).unwrap();
        let stamp = Fingerprint::read(&path).unwrap();
        let meta = path.metadata().unwrap();
        thread::sleep(Duration::from_millis(10));
        fs::set_permissions(&path, fs::Permissions::from_mode(0o400)).unwrap();
        assert!(read(&path).unwrap() != original);
        fs::set_permissions(&path, meta.permissions()).unwrap();
        assert!(Fingerprint::read(&path).unwrap() != stamp);
        assert!(read(&path).unwrap() == original);

        let rewrite = |bytes: &[u8]| {
            fs::write(&path, bytes).unwrap();
            fs::set_permissions(&path, meta.permissions()).unwrap();
            File::options()
                .write(true)
                .open(&path)
                .unwrap()
                .set_modified(meta.modified().unwrap())
                .unwrap();
        };
        // Both payloads decode to the same lossy UTF-8.
        rewrite(b"ok\n\xfe");
        assert!(read(&path).unwrap() != original);
        rewrite(b"ok\n\xff");
        assert!(read(&path).unwrap() == original);
        fs::rename(&path, path.with_extension("old")).unwrap();
        rewrite(b"ok\n\xff");
        assert!(read(&path).unwrap() != original);
    }

    #[test]
    fn history_rejects_changing_or_ambiguous_evidence() {
        let (_temp, path) = log().unwrap();
        let dir = path.parent().unwrap();
        thread::sleep(Duration::from_millis(10));
        let changed_during_read = History::read(
            dir,
            |_| true,
            |_, _| {
                fs::set_permissions(&path, fs::Permissions::from_mode(0o400)).unwrap();
                fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
                true
            },
        );
        assert!(changed_during_read.is_err());
        let other = dir.join("rnacos-0.7.10-start-out.log");
        fs::write(&other, b"other").unwrap();
        let modified = path.metadata().unwrap().modified().unwrap();
        let file = File::options().write(true).open(&other).unwrap();
        file.set_modified(modified).unwrap();
        assert!(read(&path).is_err());
        file.set_modified(modified + Duration::from_secs(1))
            .unwrap();
        assert!(History::read(dir, |_| true, |v, _| v == "0.8.6").is_err());
        fs::hard_link(&other, dir.join("alias")).unwrap();
        assert!(read(&path).is_err());
    }
}
