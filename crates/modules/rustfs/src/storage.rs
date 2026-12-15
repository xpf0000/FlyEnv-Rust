//! Directory assignments use the exact, currently verified RustFS binary as their key.
use super::{RustFsModule, releases::RustFsRelease};
use flyenv_core::download::managed_zip::Publisher;
use flyenv_shared::{Error, Result, lock, preferences};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

const FILE: &str = "storage.json";
type Choices = BTreeMap<PathBuf, PathBuf>;

impl RustFsModule {
    pub(super) fn storage_directory(&self, bin: &Path) -> Result<PathBuf> {
        let _files = lock(&self.files)?;
        self.verified_installation(bin)?;
        self.read_storage(bin)
    }

    pub(super) fn read_storage(&self, bin: &Path) -> Result<PathBuf> {
        let values: Choices = preferences::read(&self.owner.path, FILE)
            .map_err(|error| Error::new("preferences", error))?;
        let Some(path) = values.get(bin) else {
            return Ok(self.owner.path.join("data"));
        };
        self.verify_storage(bin, path)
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
        choices.insert(bin.to_owned(), path.clone());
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
        let packages = self.owner.path.join(RustFsRelease::DIRECTORY);
        if !path.is_dir()
            || path.starts_with(&packages)
            || self.owner.path.starts_with(&path)
            || bin.parent().is_some_and(|parent| path.starts_with(parent))
        {
            return Err(Error::new(
                "ownership",
                "Choose a RustFS data directory outside its installations",
            ));
        }
        Ok(path)
    }
}
