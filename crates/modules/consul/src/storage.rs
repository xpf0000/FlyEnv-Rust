use super::*;
use flyenv_core::{
    files,
    release_claim::{MARKER, ReleaseClaim},
};
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Write},
    os::unix::fs::MetadataExt,
};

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
    // Earlier records have only the node ID. Bind them after a verified reopen.
    #[serde(default)]
    wal: Option<WalIdentity>,
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
struct WalIdentity {
    directory: (u64, u64),
    metadata: (u64, u64),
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
        // The agent can create its node ID and Raft files before readiness
        // publishes their identities. Treat a partial first launch as existing data.
        if record.node_id.is_some()
            || record.wal.is_some()
            || path.join("node-id").try_exists()?
            || path.join("raft").try_exists()?
        {
            let id = node_id(path)?;
            if record
                .node_id
                .as_ref()
                .is_some_and(|identity| &id != identity)
            {
                return Err(ownership());
            }
            let wal = WalIdentity::read(path)?;
            if record.wal.as_ref().is_some_and(|prior| prior != &wal) {
                return Err(ownership());
            }
        }
        Ok(())
    }
}
// A populated snapshots directory or peers.info alone permits Consul to
// bootstrap a new server. Check the active store before retiring any member.
// WAL segments rotate, so only the directory and metadata file are pinned.
impl WalIdentity {
    fn read(data: &Path) -> Result<Self> {
        let wal = data.join("raft/wal");
        if wal.canonicalize().ok().as_ref() != Some(&wal) || !wal.is_dir() {
            return Err(ownership());
        }
        let directory = wal.metadata()?;
        let metadata = wal_file(&wal.join("wal-meta.db"), &wal)?;
        let mut found = false;
        for entry in fs::read_dir(&wal)? {
            flyenv_platform::command::check_active()?;
            let path = entry?.path();
            if !path.extension().is_some_and(|ext| ext == "wal") {
                continue;
            }
            let numbered = path
                .file_stem()
                .and_then(|name| name.to_str())
                .and_then(|stem| stem.split_once('-'))
                .is_some_and(|(index, id)| {
                    index.len() == 20
                        && index.bytes().all(|c| c.is_ascii_digit())
                        && id.len() == 16
                        && id.bytes().all(|c| c.is_ascii_hexdigit())
                });
            if !numbered {
                return Err(ownership());
            }
            wal_file(&path, &wal)?;
            found = true;
        }
        if !found {
            return Err(ownership());
        }
        Ok(Self {
            directory: (directory.dev(), directory.ino()),
            metadata,
        })
    }
}

// Consul preallocates segment space. A nonzero file size alone cannot
// distinguish the initialized log from an empty preallocated file.
fn wal_file(path: &Path, wal: &Path) -> Result<(u64, u64)> {
    files::checked_private_file(path, wal).map_err(|_| ownership())?;
    let mut file = fs::File::open(path)?;
    let meta = file.metadata()?;
    let mut prefix = [0; 32];
    file.read_exact(&mut prefix).map_err(|_| ownership())?;
    if prefix == [0; 32] || meta.nlink() != 1 {
        return Err(ownership());
    }
    Ok((meta.dev(), meta.ino()))
}

fn node_id(path: &Path) -> Result<String> {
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
    fn pending(&self, db: &Registry, bin: &Path, major: &str) -> Result<Option<PathBuf>> {
        if db.choices.contains_key(bin) {
            return Ok(None);
        }
        flyenv_core::user_config::desktop_directory(
            &self.owner.path,
            "flyenv-consul-storage-dir",
            bin,
            format!("consul/consul-{major}-data"),
            db.records.contains_key(&self.default_path(major)),
        )
    }
    pub(super) fn pending_storage(&self, bin: &Path) -> Result<Option<PathBuf>> {
        let _guard = lock(&self.files)?;
        let install = self.verified_installation(bin)?;
        self.pending(&Registry::read(&self.owner.path)?, bin, install.major())
    }
    pub(super) fn storage(&self, bin: &Path) -> Result<Storage> {
        let _guard = lock(&self.files)?;
        let install = self.verified_installation(bin)?;
        let db = Registry::read(&self.owner.path)?;
        let root = self.default_path(install.major());
        if self.pending(&db, bin, install.major())?.is_some() {
            return Err(ownership());
        }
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
        if chosen.is_none() && self.pending(&db, bin, major)?.is_some() {
            return Err(ownership());
        }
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
                    wal: None,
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
        if record.node_id.is_none() || record.wal.is_none() {
            record.node_id = Some(node_id(path)?);
            record.wal = Some(WalIdentity::read(path)?);
            db.save(&self.owner.path)?;
        }
        Ok(())
    }
}
