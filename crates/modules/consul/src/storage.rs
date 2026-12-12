use super::*;
use flyenv_core::{
    files,
    release_claim::{MARKER, ReleaseClaim},
};
use serde::{Deserialize, Serialize};
use std::{io::Write, os::unix::fs::MetadataExt};

#[derive(Default, Serialize, Deserialize)]
struct Registry {
    choices: BTreeMap<PathBuf, PathBuf>,
    records: BTreeMap<PathBuf, Record>,
}
#[derive(Serialize, Deserialize)]
struct Record {
    major: String,
    dev: u64,
    ino: u64,
    node_id: Option<String>,
}
#[derive(Serialize)]
pub(super) struct Storage {
    pub root: PathBuf,
    pub path: PathBuf,
}
fn ownership() -> Error {
    Error::new(
        "ownership",
        "Select an empty directory or the original registered Consul directory for this major version",
    )
}
impl Registry {
    fn read(root: &Path) -> Result<Self> {
        let path = root.join("storage.json");
        if !path.is_symlink() && !path.try_exists()? {
            return Ok(Self::default());
        }
        files::checked_private_file(&path, root)?;
        serde_json::from_str(&files::read_config(&path, root)?.text).map_err(|_| ownership())
    }
    fn save(&self, root: &Path) -> Result<()> {
        let path = root.join("storage.json");
        if path.is_symlink() || path.try_exists()? {
            files::checked_private_file(&path, root)?;
        }
        let mut f = tempfile::NamedTempFile::new_in(root)?;
        f.write_all(&serde_json::to_vec(self).map_err(|_| ownership())?)?;
        f.as_file().sync_all()?;
        f.persist(path).map_err(|e| e.error)?;
        Ok(())
    }
    fn check(&self, path: &Path, major: &str) -> Result<()> {
        if !path.is_absolute()
            || path.canonicalize()? != path
            || !path.is_dir()
            || self
                .records
                .keys()
                .any(|p| p != path && (path.starts_with(p) || p.starts_with(path)))
        {
            return Err(ownership());
        }
        let Some(record) = self.records.get(path) else {
            return if fs::read_dir(path)?.next().is_none() {
                Ok(())
            } else {
                Err(ownership())
            };
        };
        let meta = path.metadata()?;
        if record.major != major || (record.dev, record.ino) != (meta.dev(), meta.ino()) {
            return Err(ownership());
        }
        if path.join(MARKER).try_exists()? || path.join(MARKER).is_symlink() {
            let marker = files::checked_private_file(&path.join(MARKER), path)?;
            if files::read_config(&marker, path)?.text != format!("consul-{major}\n") {
                return Err(ownership());
            }
        } else if record.node_id.is_some() || fs::read_dir(path)?.next().is_some() {
            return Err(ownership());
        }
        if let Some(identity) = &record.node_id
            && &node_id(path)? != identity
        {
            return Err(ownership());
        }
        Ok(())
    }
}
fn node_id(path: &Path) -> Result<String> {
    // Consul will bootstrap an empty server if the Raft files were moved.
    let raft = path.join("raft");
    if raft.is_symlink() || !raft.is_dir() || fs::read_dir(&raft)?.next().is_none() {
        return Err(ownership());
    }
    let id = files::checked_private_file(&path.join("node-id"), path)?;
    let id = files::read_config(&id, path)?.text;
    if id.len() != 36 || !id.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        return Err(ownership());
    }
    Ok(id)
}
fn inspect(path: &Path) -> Result<()> {
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        flyenv_platform::command::check_active()?;
        for entry in fs::read_dir(dir)? {
            let item = entry?;
            let kind = item.file_type()?;
            if kind.is_dir() {
                stack.push(item.path())
            } else if !kind.is_file() || item.metadata()?.nlink() != 1 {
                return Err(ownership());
            }
        }
    }
    Ok(())
}

impl ConsulModule {
    fn default_path(&self, major: &str) -> PathBuf {
        self.owner.path.join(format!("consul-{major}-data"))
    }
    pub(super) fn storage(&self, bin: &Path) -> Result<Storage> {
        let _guard = lock(&self.files)?;
        let install = self.verified_installation(bin)?;
        let db = Registry::read(&self.owner.path)?;
        let root = self.default_path(install.major());
        let path = db.choices.get(bin).unwrap_or(&root).clone();
        if path == root && !db.records.contains_key(&path) && !path.try_exists()? {
            self.owner
                .create_subdirectory(Path::new(&format!("consul-{}-data", install.major())))?;
        }
        if path != root && !db.records.contains_key(&path) {
            return Err(ownership());
        }
        db.check(&path, install.major())?;
        Ok(Storage { root, path })
    }
    /// Called only by the host after a user chooses the directory in the native picker.
    pub fn set_storage(&self, bin: &Path, path: &Path) -> Result<PathBuf> {
        let _guard = lock(&self.files)?;
        let version = self.verified_installation(bin)?;
        self.register_directory(bin, version.major(), Some(path))
    }
    pub(super) fn register_directory(
        &self,
        bin: &Path,
        major: &str,
        chosen: Option<&Path>,
    ) -> Result<PathBuf> {
        let root = &self.owner.path;
        let mut db = Registry::read(root)?;
        let default = self.default_path(major);
        let path = chosen
            .or_else(|| db.choices.get(bin).map(PathBuf::as_path))
            .unwrap_or(&default)
            .to_owned();
        if path == default && !db.records.contains_key(&path) && !path.try_exists()? {
            self.owner
                .create_subdirectory(Path::new(&format!("consul-{major}-data")))?;
        }
        if path != default
            && (path.starts_with(root) || (chosen.is_none() && !db.records.contains_key(&path)))
        {
            return Err(ownership());
        }
        db.check(&path, major)?;
        let mut changed = false;
        if !db.records.contains_key(&path) {
            let meta = path.metadata()?;
            db.records.insert(
                path.clone(),
                Record {
                    dev: meta.dev(),
                    ino: meta.ino(),
                    major: major.into(),
                    node_id: None,
                },
            );
            changed = true;
        }
        if chosen.is_some() {
            db.choices.insert(bin.to_path_buf(), path.clone());
            changed = true;
        }
        if changed {
            db.save(root)?;
        }
        Ok(path)
    }
    pub(super) fn check_directory(&self, path: &Path, major: &str) -> Result<()> {
        let db = Registry::read(&self.owner.path)?;
        if !db.records.contains_key(path) {
            return Err(ownership());
        }
        db.check(path, major)?;
        inspect(path)
    }
    pub(super) fn claim(&self, path: &Path, major: &str) -> Result<Option<ReleaseClaim>> {
        self.check_directory(path, major)?;
        if path.join(MARKER).try_exists()? {
            Ok(None)
        } else {
            Ok(Some(ReleaseClaim::create(
                path,
                &format!("consul-{major}"),
            )?))
        }
    }
    pub(super) fn remember_node(&self, path: &Path, major: &str) -> Result<()> {
        let mut db = Registry::read(&self.owner.path)?;
        db.check(path, major)?;
        let record = db.records.get_mut(path).ok_or_else(ownership)?;
        if record.node_id.is_none() {
            record.node_id = Some(node_id(path)?);
            db.save(&self.owner.path)?;
        }
        Ok(())
    }
}
