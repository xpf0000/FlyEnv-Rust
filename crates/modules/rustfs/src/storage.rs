//! Directory assignments use the exact, currently verified RustFS binary as their key.
use super::RustFsModule;
use flyenv_core::user_config::DirectoryUse;
use flyenv_shared::{Error, Result, lock, preferences};
use serde::{Deserialize, Serialize};
use std::os::unix::fs::MetadataExt;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

const FILE: &str = "storage.json";
type Choices = BTreeMap<PathBuf, Choice>;

#[derive(Deserialize, Serialize, PartialEq)]
#[serde(untagged)]
enum Choice {
    Legacy(PathBuf),
    Pinned { path: PathBuf, dev: u64, inode: u64 },
}

fn pin(path: &Path) -> Result<Choice> {
    let meta = path.symlink_metadata()?;
    if !meta.is_dir() || path.canonicalize()? != path {
        return Err(Error::new(
            "ownership",
            "Select the original RustFS directory again",
        ));
    }
    Ok(Choice::Pinned {
        path: path.into(),
        dev: meta.dev(),
        inode: meta.ino(),
    })
}

impl RustFsModule {
    pub(super) fn display_directory(&self, bin: &Path) -> Result<PathBuf> {
        let _files = lock(&self.files)?;
        self.verified_installation(bin)?;
        self.resolve_storage(bin, DirectoryUse::Display)
    }

    pub(super) fn storage_directory(&self, bin: &Path) -> Result<PathBuf> {
        let _files = lock(&self.files)?;
        self.verified_installation(bin)?;
        self.read_storage(bin)
    }

    pub(super) fn read_storage(&self, bin: &Path) -> Result<PathBuf> {
        self.resolve_storage(bin, DirectoryUse::Access)
    }

    fn resolve_storage(&self, bin: &Path, purpose: DirectoryUse) -> Result<PathBuf> {
        let mut values: Choices = preferences::read(&self.owner.path, FILE)
            .map_err(|error| Error::new("preferences", error))?;
        let Some(choice) = values.get(bin) else {
            if let Some(old) = flyenv_core::user_config::desktop_directory(
                &self.owner.path,
                "flyenv-rustfs-storage-dir",
                bin,
                "rustfs/data",
                false,
            )? {
                if purpose == DirectoryUse::Display {
                    return Ok(old);
                }
                return Err(Error::new(
                    "ownership",
                    "Choose the desktop RustFS directory again before starting",
                ));
            }
            return Ok(self.owner.path.join("data"));
        };
        let path = match choice {
            Choice::Legacy(path) | Choice::Pinned { path, .. } => self.verify_storage(bin, path)?,
        };
        let current = pin(&path)?;
        match choice {
            Choice::Legacy(_) => {
                // Bind an existing path-only preference on its first validated read.
                values.insert(bin.into(), current);
                preferences::write(&self.owner.path, FILE, values)
                    .map_err(|error| Error::new("preferences", error))?;
            }
            saved if *saved == current => {}
            _ => {
                return Err(Error::new(
                    "ownership",
                    "The RustFS directory changed. Select it again.",
                ));
            }
        }
        Ok(path)
    }

    pub(super) fn prepare_storage(&self, bin: &Path, path: &Path) -> Result<PathBuf> {
        if path == self.owner.path.join("data") {
            return self.owner.create_subdirectory(Path::new("data"));
        }
        self.verify_storage(bin, path)
    }

    pub(super) fn set_storage_directory(&self, bin: &Path, path: &Path) -> Result<PathBuf> {
        let _files = lock(&self.files)?;
        self.verified_installation(bin)?;
        let path = self.verify_storage(bin, path)?;
        let mut choices: Choices = preferences::read(&self.owner.path, FILE)
            .map_err(|error| Error::new("preferences", error))?;
        choices.insert(bin.to_owned(), pin(&path)?);
        preferences::write(&self.owner.path, FILE, &choices)
            .map_err(|error| Error::new("preferences", error))?;
        Ok(path)
    }

    fn verify_storage(&self, bin: &Path, value: &Path) -> Result<PathBuf> {
        if !value.is_absolute() {
            return Err(Error::new(
                "path",
                "Select an existing RustFS storage directory",
            ));
        }
        let path = value.canonicalize()?;
        if path != value
            || !path.is_dir()
            || (path.starts_with(&self.owner.path) && path != self.owner.path.join("data"))
            || self.owner.path.starts_with(&path)
            || lock(&self.verified)?
                .keys()
                .map(PathBuf::as_path)
                .chain(std::iter::once(bin))
                .any(|exe| {
                    exe.starts_with(&path)
                        || exe.parent().is_some_and(|parent| path.starts_with(parent))
                })
        {
            return Err(Error::new(
                "ownership",
                "Choose a RustFS data directory outside its installations",
            ));
        }
        Ok(path)
    }
}
