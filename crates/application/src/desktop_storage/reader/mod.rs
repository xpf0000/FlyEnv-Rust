//! Read-only Chromium snapshot. Open only the two stores belonging to the
//! production file: renderer. No LevelDB open/repair or Electron runtime.
mod bytes;
mod catalog;
mod log;
mod table;
mod value;

use catalog::Catalog;
use flyenv_core::files;
use flyenv_shared::{Error, Result};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs::{self, File, Metadata},
    io::Read,
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Store {
    #[default]
    Indexed,
    Local,
}

pub(super) type Items = BTreeMap<String, Result<Value>>;
const MAX_VALUE: usize = 32 * 1024 * 1024;
const MAX_STORE: u64 = 512 * 1024 * 1024;
const INDEXED: &str = "IndexedDB/file__0.indexeddb.leveldb";
const LOCAL: &str = "Local Storage/leveldb";

pub(super) fn invalid() -> Error {
    Error::new("desktopStorage", "Unable to read the existing FlyEnv store")
}
pub(super) fn busy() -> Error {
    Error::new(
        "storageInUse",
        "The original FlyEnv data is in use. Quit it and reopen FlyEnv.",
    )
}

#[derive(PartialEq, Eq)]
struct Stamp {
    #[cfg(unix)]
    identity: (u64, u64, i64, i64),
    #[cfg(windows)]
    identity: String,
    len: u64,
    modified: SystemTime,
}
impl Stamp {
    fn at(path: &Path) -> Result<Self> {
        Self::file(
            path.symlink_metadata()?,
            #[cfg(windows)]
            flyenv_platform::windows_private::selected_stamp(path)?.0,
        )
    }
    fn opened(file: &File) -> Result<Self> {
        Self::file(
            file.metadata()?,
            #[cfg(windows)]
            flyenv_platform::windows_private::file_stamp(file)?.0,
        )
    }
    fn file(m: Metadata, #[cfg(windows)] identity: String) -> Result<Self> {
        if !m.is_file() {
            return Err(invalid());
        }
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;
        #[cfg(unix)]
        if m.nlink() != 1 {
            return Err(invalid());
        }
        Ok(Self {
            #[cfg(unix)]
            identity: (m.dev(), m.ino(), m.ctime(), m.ctime_nsec()),
            #[cfg(windows)]
            identity,
            len: m.len(),
            modified: m.modified()?,
        })
    }
}

fn open(path: &Path, root: &Path) -> Result<File> {
    files::checked_private_file(path, root)?;
    #[cfg(windows)]
    return Ok(flyenv_platform::windows_private::open(path, false)?);
    #[cfg(not(windows))]
    {
        let mut options = fs::OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use rustix::fs::OFlags;
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags((OFlags::NOFOLLOW | OFlags::NONBLOCK).bits() as i32);
        }
        Ok(options.open(path)?)
    }
}

fn read_file(root: &Path, path: &Path, stamp: &Stamp) -> Result<Vec<u8>> {
    let file = open(path, root)?;
    if Stamp::opened(&file)? != *stamp || stamp.len > MAX_STORE {
        return Err(busy());
    }
    let mut data = Vec::new();
    (&file).take(stamp.len + 1).read_to_end(&mut data)?;
    if data.len() as u64 != stamp.len
        || Stamp::opened(&file)? != *stamp
        || Stamp::at(path)? != *stamp
    {
        return Err(busy());
    }
    Ok(data)
}

struct Files<'a> {
    root: &'a Path,
    entries: BTreeMap<String, Stamp>,
}
impl<'a> Files<'a> {
    fn snapshot(root: &'a Path) -> Result<Self> {
        if root.canonicalize()? != root {
            return Err(invalid());
        }
        let mut entries = BTreeMap::new();
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if name == "CURRENT"
                || name == "LOCK"
                || name.starts_with("MANIFEST-")
                || name.ends_with(".log")
                || name.ends_with(".ldb")
                || name.ends_with(".sst")
            {
                entries.insert(name, Stamp::at(&entry.path())?);
            }
        }
        Ok(Self { root, entries })
    }
    fn read(&self, name: &str) -> Result<Vec<u8>> {
        let stamp = self.entries.get(name).ok_or_else(invalid)?;
        read_file(self.root, &self.root.join(name), stamp)
    }
    fn lease(&self) -> Result<Option<File>> {
        if !self.entries.contains_key("LOCK") {
            return Ok(None);
        }
        let lock = open(&self.root.join("LOCK"), self.root);
        // A sharing violation on Windows also means the writer is active.
        #[cfg(windows)]
        let lock = lock.map_err(|_| busy());
        let lock = lock?;
        lock.try_lock_shared().map_err(|_| busy())?;
        #[cfg(unix)]
        rustix::fs::fcntl_lock(&lock, rustix::fs::FlockOperation::NonBlockingLockShared)
            .map_err(|_| busy())?;
        Ok(Some(lock))
    }
}

/// Native file helpers take canonical paths. On Windows, canonicalization
/// also changes the namespace prefix, even when no link is involved.
pub(super) fn canonical(path: &Path) -> Result<PathBuf> {
    let actual = path.canonicalize()?;
    #[cfg(not(windows))]
    if path != actual {
        return Err(invalid());
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        for parent in path.ancestors() {
            if parent.symlink_metadata()?.file_attributes() & 0x400 != 0 {
                return Err(invalid());
            }
        }
    }
    Ok(actual)
}

pub(super) fn directory(profile: &Path, store: Store) -> Result<Option<PathBuf>> {
    let name = if store == Store::Indexed {
        INDEXED
    } else {
        LOCAL
    };
    let root = profile.join(name);
    if root.parent().is_some_and(Path::is_symlink) || root.is_symlink() {
        return Err(invalid());
    }
    #[cfg(windows)]
    flyenv_platform::paths::check_profile(&root)?;
    if !root.try_exists()? {
        return Ok(None);
    }
    if !root.is_dir() {
        return Err(invalid());
    }
    Ok(Some(canonical(&root)?))
}

/// The lock and all source file identities stay valid until selected values,
/// including external blobs, have been materialized in memory.
pub(super) fn snapshot(root: &Path, store: Store) -> Result<Option<Items>> {
    let files = Files::snapshot(root)?;
    let _lock = files.lease()?;
    let catalog = log::open(&files, store)?;
    let items = catalog.values(root)?;
    if Files::snapshot(root)?.entries != files.entries {
        return Err(busy());
    }
    Ok(items)
}
