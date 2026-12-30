//! An exclusive, migration-compatible directory for one module's runtime files.
use crate::{Error, Result};
use fs2::FileExt;
use std::{
    fs::{self, File},
    path::{Component, Path, PathBuf},
    sync::Arc,
};

pub struct ManagedDirectory {
    pub path: PathBuf,
    pub lease: Arc<File>,
}
impl ManagedDirectory {
    pub fn open(parent: &Path, name: &str) -> Result<Self> {
        if !matches!(
            Path::new(name).components().collect::<Vec<_>>().as_slice(),
            [Component::Normal(_)]
        ) {
            return Err(Error::new("outsideRoot", name));
        }
        fs::create_dir_all(parent)?;
        let path = parent.canonicalize()?.join(name);
        if path.is_symlink() {
            return Err(Error::new("outsideRoot", path.display()));
        }
        fs::create_dir_all(&path)?;
        let path = path.canonicalize()?;
        for marker in ["instance.lock", "initializing", "initialized"] {
            if path.join(marker).is_symlink() {
                return Err(Error::new("outsideRoot", marker));
            }
        }
        let marker = path.join("initialized");
        let pending = path.join("initializing");
        // Inspect an unfamiliar nonempty directory before creating even the lock file.
        if !marker.try_exists()? && !pending.try_exists()? {
            for entry in fs::read_dir(&path)? {
                if entry?.file_name() != "instance.lock" {
                    return Err(Error::new(
                        "ownership",
                        format!(
                            "Choose an empty PoC data directory; this {name} directory already contains files"
                        ),
                    ));
                }
            }
        }
        let file = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(path.join("instance.lock"))?;
        file.try_lock_exclusive()
            .map_err(|error| Error::new("inUse", error))?;
        if !marker.try_exists()? && !pending.try_exists()? {
            File::create_new(&pending)?;
        }
        Ok(Self {
            path,
            lease: Arc::new(file),
        })
    }

    pub fn create_subdirectory(&self, relative: &Path) -> Result<PathBuf> {
        create_subdirectory_in(&self.path, relative)
    }

    pub fn initialized(&self) -> Result<bool> {
        Ok(self.path.join("initialized").try_exists()?)
    }

    pub fn mark_initialized(&self) -> Result<()> {
        if !self.initialized()? {
            fs::rename(
                self.path.join("initializing"),
                self.path.join("initialized"),
            )?;
        }
        Ok(())
    }
}

/// Create a relative directory below a canonical application-owned root.
/// The shared desktop server tree has no per-module lease file.
pub fn create_subdirectory_in(root: &Path, relative: &Path) -> Result<PathBuf> {
    let mut path = root.to_path_buf();
    for segment in relative.components() {
        let Component::Normal(name) = segment else {
            return Err(Error::new("outsideRoot", relative.display()));
        };
        path.push(name);
        if path.is_symlink() {
            return Err(Error::new("outsideRoot", relative.display()));
        }
        fs::create_dir_all(&path)?;
        if !path.canonicalize()?.starts_with(root) {
            return Err(Error::new("outsideRoot", relative.display()));
        }
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_unknown_data_and_holds_the_lease_across_workers() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("foreign")).unwrap();
        fs::write(root.path().join("foreign/data"), b"keep").unwrap();
        assert!(ManagedDirectory::open(root.path(), "foreign").is_err());
        assert!(!root.path().join("foreign/instance.lock").exists());
        let owned = ManagedDirectory::open(root.path(), "one").unwrap();
        assert!(owned.create_subdirectory(Path::new("../escaped")).is_err());
        owned.mark_initialized().unwrap();
        let lease = owned.lease.clone();
        drop(owned);
        assert!(ManagedDirectory::open(root.path(), "one").is_err());
        drop(lease);
        assert!(
            ManagedDirectory::open(root.path(), "one")
                .unwrap()
                .initialized()
                .unwrap()
        );
    }
}
