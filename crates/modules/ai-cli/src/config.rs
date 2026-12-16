//! The renderer names an item from getConfigPath, never an arbitrary source or destination.
mod common;
#[cfg(test)]
mod tests;

use super::{Client, paths::Paths};
use flyenv_core::files;
use flyenv_module_api::{
    files::ConfigFile,
    module::{ConfigProvider, ModuleOperation},
};
use flyenv_shared::{Error, Result, lock};
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

// Two clients can share a config directory through environment overrides.
pub(super) static EDIT: Mutex<()> = Mutex::new(());

pub(super) struct Config {
    client: Client,
    root: PathBuf,
}

fn conflict() -> Error {
    Error::new("conflict", "Configuration changed. Reload before saving.")
}
fn denied() -> Error {
    Error::new("ownership", "Unavailable client configuration file")
}

struct Document {
    file: ConfigFile,
    root: PathBuf,
    identity: String,
    index: usize,
}
impl Document {
    fn bound(&self) -> String {
        let mut hash = Sha256::new();
        hash.update(self.file.path.as_os_str().as_encoded_bytes());
        hash.update([0]);
        hash.update(&self.identity);
        hash.update([0]);
        hash.update(&self.file.revision);
        format!("{}:{:x}", self.index, hash.finalize())
    }
    fn finish(mut self) -> ConfigFile {
        self.file.revision = self.bound();
        self.file
    }
}

fn document(paths: &Paths, index: usize, expected: Option<&Path>) -> Result<Document> {
    let (_, path) = paths.files.get(index).ok_or_else(denied)?;
    if expected.is_some_and(|original| original != path) {
        return Err(conflict());
    }
    let root = path.parent().ok_or_else(denied)?;
    if !path.is_absolute()
        || ["/etc", "/private/etc", "/opt/local"]
            .iter()
            .any(|dir| path.starts_with(dir))
        || (paths.fixture && !path.starts_with(&paths.home))
    {
        return Err(denied());
    }
    if !path.try_exists()? {
        return Err(Error::new("missing", "Configuration file is missing"));
    }
    if root.canonicalize()? != root {
        return Err(denied());
    }
    let checked = files::checked_private_file(path, root)?;
    let identity = files::file_id(&checked.metadata()?)?;
    let file = files::read_config(&checked, root)?;
    if files::file_id(&files::checked_private_file(path, root)?.metadata()?)? != identity {
        return Err(conflict());
    }
    Ok(Document {
        file,
        root: root.into(),
        identity,
        index,
    })
}

fn save(paths: &Paths, text: &str, revision: &str) -> Result<ConfigFile> {
    let index = revision
        .split_once(':')
        .and_then(|(value, _)| value.parse::<usize>().ok())
        .ok_or_else(conflict)?;
    let mut doc = document(paths, index, None)?;
    if doc.bound() != revision {
        return Err(conflict());
    }
    doc.file = files::save_private_config_bound(
        &doc.file.path,
        &doc.root,
        text,
        &doc.file.revision,
        &doc.identity,
    )?;
    doc.identity =
        files::file_id(&files::checked_private_file(&doc.file.path, &doc.root)?.metadata()?)?;
    Ok(doc.finish())
}

impl Config {
    pub(super) fn new(client: Client, root: &Path) -> Self {
        Self {
            client,
            root: root.into(),
        }
    }
    pub(super) fn operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![ModuleOperation::new("commonConfig", |req| {
            common::apply(self.client, req)
        })]
    }
}
impl ConfigProvider for Config {
    fn read(&self) -> Result<ConfigFile> {
        let _guard = lock(&EDIT)?;
        Ok(document(&Paths::for_root(self.client, &self.root)?, 0, None)?.finish())
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        if target.is_empty() {
            return self.read();
        }
        let (index, path): (usize, PathBuf) = serde_json::from_str(target).map_err(|_| denied())?;
        let _guard = lock(&EDIT)?;
        Ok(document(
            &Paths::for_root(self.client, &self.root)?,
            index,
            Some(&path),
        )?
        .finish())
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&EDIT)?;
        save(&Paths::for_root(self.client, &self.root)?, text, revision)
    }
}
