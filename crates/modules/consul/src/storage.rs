mod original;
mod raft;
use super::*;
use flyenv_core::{
    release_claim::{MARKER, ReleaseClaim},
    service_files as files,
};
#[cfg(windows)]
use flyenv_platform::windows_private;
pub(crate) use original::Original;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

fn same_default(pending: &Path, default: &Path) -> bool {
    #[cfg(windows)]
    if let (Some(p), Some(d)) = (pending.to_str(), default.to_str()) {
        use flyenv_platform::discovery::windows::external_path;
        return Path::new(&external_path(p)) == Path::new(&external_path(d));
    }
    pending == default
}

fn directory_id(path: &Path) -> Result<(u64, u64)> {
    #[cfg(unix)]
    {
        let meta = path.metadata()?;
        Ok((meta.dev(), meta.ino()))
    }
    #[cfg(windows)]
    Ok(windows_private::directory_index(path)?)
}

/// Only a directory selected in the native panel may update the per-bin choice.
/// MCPTools.startServiceImpl passes no DATA_DIR to the original fork.
pub(super) enum DirectorySource<'a> {
    Desktop,
    ForkDefault,
    Picker(&'a Path),
}

#[derive(Default, Serialize, Deserialize)]
struct Registry {
    choices: BTreeMap<PathBuf, PathBuf>,
    records: BTreeMap<PathBuf, Record>,
}
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Record {
    major: String,
    dev: u64,
    ino: u64,
    node_id: Option<String>,
    // Earlier records have only the node ID. Bind them after a verified reopen.
    #[serde(default)]
    wal: Option<WalIdentity>,
    // Original desktop members have a pinned node-id file instead of a
    // native .flyenv-release marker in their existing Raft directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    original: Option<(u64, u64)>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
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
    fn check_location(&self, path: &Path) -> Result<()> {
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
        Ok(())
    }
    fn check(&self, path: &Path, major: &str) -> Result<()> {
        self.check_location(path)?;
        let Some(record) = self.records.get(path) else {
            return if fs::read_dir(path)?.next().is_none() {
                Ok(())
            } else {
                Err(ownership())
            };
        };
        if record.major != major || (record.dev, record.ino) != directory_id(path)? {
            return Err(ownership());
        }
        if record.original.is_some() {
            if &original::record(path, major)? != record {
                return Err(ownership());
            }
            return Ok(());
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
        #[cfg(windows)]
        {
            // Windows defaults to BoltDB. Keep existing WAL profiles readable
            // without accepting a missing store as a new member.
            let raft = data.join("raft");
            let db = raft.join("raft.db");
            if db.is_symlink() || db.try_exists()? {
                files::checked_private_file(&db, &raft).map_err(|_| ownership())?;
                // BoltDB holds a byte-range lock. Check the file index and the
                // two required metadata pages without taking that lock.
                if fs::symlink_metadata(&db)?.len() < 8192 {
                    return Err(ownership());
                }
                return Ok(Self {
                    directory: directory_id(&raft)?,
                    metadata: windows_private::shared_file_index(&db)?,
                });
            }
        }
        let wal = data.join("raft/wal");
        if wal.canonicalize().ok().as_ref() != Some(&wal) || !wal.is_dir() {
            return Err(ownership());
        }
        let directory = directory_id(&wal)?;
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
            directory,
            metadata,
        })
    }
}

// Consul preallocates segment space. A nonzero file size alone cannot
// distinguish the initialized log from an empty preallocated file.
fn wal_file(path: &Path, wal: &Path) -> Result<(u64, u64)> {
    files::checked_private_file(path, wal).map_err(|_| ownership())?;
    let mut file = fs::File::open(path)?;
    #[cfg(unix)]
    let meta = file.metadata()?;
    #[cfg(windows)]
    let id = windows_private::shared_file_index(path)?;
    let mut prefix = [0; 32];
    file.read_exact(&mut prefix).map_err(|_| ownership())?;
    if prefix == [0; 32] {
        return Err(ownership());
    }
    #[cfg(windows)]
    {
        if id != windows_private::shared_file_index(path)? {
            return Err(ownership());
        }
        Ok(id)
    }
    #[cfg(unix)]
    {
        if meta.nlink() != 1 {
            return Err(ownership());
        }
        Ok((meta.dev(), meta.ino()))
    }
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
                #[cfg(windows)]
                windows_private::directory_index(&item.path())?;
                stack.push(item.path())
            } else {
                if !kind.is_file() {
                    return Err(ownership());
                }
                #[cfg(unix)]
                if item.metadata()?.nlink() != 1 {
                    return Err(ownership());
                }
                #[cfg(windows)]
                windows_private::shared_file_index(&item.path())?;
            }
        }
    }
    Ok(())
}

impl ConsulModule {
    fn default_path(&self, db: &Registry, major: &str) -> Result<PathBuf> {
        let name = format!("consul-{major}-data");
        let old = self.owner.path.join(&name);
        if db.records.contains_key(&old) || old.try_exists()? || old.is_symlink() {
            return Ok(old);
        }
        #[cfg(unix)]
        self.prepare_permissions(major)?;
        Ok(flyenv_core::user_config::server_directory(&self.owner.path)?.join(name))
    }
    fn create_default(&self, path: &Path, major: &str) -> Result<()> {
        let name = format!("consul-{major}-data");
        if path.starts_with(&self.owner.path) {
            self.owner.create_subdirectory(Path::new(&name))?;
            return Ok(());
        }
        #[cfg(windows)]
        fs::create_dir_all(path)?;
        #[cfg(unix)]
        use std::os::unix::fs::DirBuilderExt;
        #[cfg(unix)]
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(path)?;
        if !flyenv_core::user_config::desktop_default(&self.owner.path, path, &name)? {
            return Err(ownership());
        }
        Ok(())
    }
    fn pending(&self, db: &Registry, bin: &Path, major: &str) -> Result<Option<PathBuf>> {
        if db.choices.contains_key(bin) {
            return Ok(None);
        }
        let default = self.default_path(db, major)?;
        let pending = flyenv_core::user_config::desktop_directory(
            &self.owner.path,
            "flyenv-consul-storage-dir",
            bin,
            format!("consul/consul-{major}-data"),
            db.records.contains_key(&default),
        )?;
        // The old renderer did not write a per-bin preference for its default.
        // Only a proven member at that exact path can skip the native picker.
        if pending
            .as_deref()
            .is_some_and(|p| same_default(p, &default))
            && (db
                .records
                .get(&default)
                .is_some_and(|r| r.original.is_some())
                || (!db.records.contains_key(&default)
                    && db
                        .preview(self, bin, &default, major)
                        .is_ok_and(|p| p.is_some())))
        {
            return Ok(None);
        }
        Ok(pending)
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
        let root = self.default_path(&db, install.major())?;
        if self.pending(&db, bin, install.major())?.is_some() {
            return Err(ownership());
        }
        let path = db.choices.get(bin).unwrap_or(&root).clone();
        if path == root && !db.records.contains_key(&path) && !path.try_exists()? {
            self.create_default(&path, install.major())?;
        }
        if path != root && !db.records.contains_key(&path) {
            return Err(ownership());
        }
        db.preview(self, bin, &path, install.major())?;
        Ok(Storage { root, path })
    }
    /// Called only by the host after a user chooses the directory in the native picker.
    pub fn set_storage(&self, bin: &Path, path: &Path) -> Result<PathBuf> {
        let _guard = lock(&self.files)?;
        let version = self.verified_installation(bin)?;
        self.register_directory(bin, version.major(), DirectorySource::Picker(path))
            .map(|(path, _)| path)
    }
    pub(super) fn register_directory(
        &self,
        bin: &Path,
        major: &str,
        source: DirectorySource<'_>,
    ) -> Result<(PathBuf, Option<Original>)> {
        let root = &self.owner.path;
        let mut db = Registry::read(root)?;
        let default = self.default_path(&db, major)?;
        let picked = matches!(source, DirectorySource::Picker(_));
        let path = match source {
            DirectorySource::Desktop => {
                if self.pending(&db, bin, major)?.is_some() {
                    return Err(ownership());
                }
                db.choices.get(bin).unwrap_or(&default).clone()
            }
            DirectorySource::ForkDefault => default.clone(),
            DirectorySource::Picker(path) => path.to_owned(),
        };
        if path == default && !db.records.contains_key(&path) && !path.try_exists()? {
            self.create_default(&path, major)?;
        }
        if path != default
            && (path.starts_with(root) || (!picked && !db.records.contains_key(&path)))
        {
            return Err(ownership());
        }
        if !picked && path == default {
            if let Some(existing) = db.preview(self, bin, &path, major)? {
                return Ok((path, Some(existing)));
            }
        } else {
            db.check(&path, major)?;
        }
        let mut changed = false;
        if !db.records.contains_key(&path) {
            let (dev, ino) = directory_id(&path)?;
            db.records.insert(
                path.clone(),
                Record {
                    dev,
                    ino,
                    major: major.into(),
                    node_id: None,
                    wal: None,
                    original: None,
                },
            );
            changed = true;
        }
        if picked {
            db.choices.insert(bin.to_path_buf(), path.clone());
            changed = true;
        }
        if changed {
            db.save(root)?;
        }
        Ok((path, None))
    }
    pub(super) fn check_directory(&self, path: &Path, major: &str) -> Result<Record> {
        let mut db = Registry::read(&self.owner.path)?;
        db.check(path, major)?;
        let record = db.records.remove(path).ok_or_else(ownership)?;
        inspect(path)?;
        Ok(record)
    }
    pub(super) fn claim(&self, path: &Path, major: &str) -> Result<Option<ReleaseClaim>> {
        if self.check_directory(path, major)?.original.is_some() {
            original::available(path)?;
            return Ok(None);
        }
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

#[cfg(all(test, windows))]
#[test]
fn same_default_only_translates_the_windows_namespace() {
    for (normal, extended) in [
        (r"C:\FlyEnv\consul-2-data", r"\\?\C:\FlyEnv\consul-2-data"),
        (
            r"\\local\share\consul-2-data",
            r"\\?\UNC\local\share\consul-2-data",
        ),
    ] {
        assert!(same_default(Path::new(normal), Path::new(extended)));
        assert!(!same_default(
            Path::new(normal),
            Path::new(&format!("{extended}-other"))
        ));
    }
    assert!(!same_default(
        Path::new(r"D:\FlyEnv\consul-2-data"),
        Path::new(r"\\?\C:\FlyEnv\consul-2-data")
    ));
    assert!(!same_default(
        Path::new(r"\\local\other\consul-2-data"),
        Path::new(r"\\?\UNC\local\share\consul-2-data")
    ));
}
