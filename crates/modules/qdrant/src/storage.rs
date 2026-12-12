//! Register only fresh per-installation stores. Do not claim an existing unknown database.
use super::*;
use flyenv_core::files;
use sha2::{Digest, Sha256};
use std::{io::Write, os::unix::fs::MetadataExt};
fn invalid() -> Error {
    Error::new(
        "ownership",
        "Cannot confirm Qdrant storage. Restore this installation's original storage and snapshots before starting.",
    )
}
fn directory(dir: &Path) -> Result<(u64, u64)> {
    let m = fs::symlink_metadata(dir)?;
    if !m.is_dir() || dir.canonicalize()? != dir {
        return Err(invalid());
    }
    Ok((m.dev(), m.ino()))
}
#[derive(PartialEq)]
pub(super) struct FreshStore([(u64, u64); 3]);

impl FreshStore {
    fn capture(root: &Path) -> Result<Self> {
        Ok(Self([
            directory(root)?,
            directory(&root.join("storage"))?,
            directory(&root.join("snapshots"))?,
        ]))
    }
}
pub(super) fn inspect_links(root: &Path) -> Result<()> {
    let mut dirs = vec![root.to_owned()];
    while let Some(dir) = dirs.pop() {
        for e in fs::read_dir(dir)? {
            flyenv_platform::command::check_active()?;
            let e = e?;
            let ty = e.file_type()?;
            if ty.is_dir() {
                dirs.push(e.path());
            } else if !ty.is_file() || e.metadata()?.nlink() != 1 {
                return Err(invalid());
            }
        }
    }
    Ok(())
}
fn record(root: &Path) -> Result<Vec<u8>> {
    let storage = root.join("storage");
    let snapshots = root.join("snapshots");
    let dirs = [
        directory(&storage)?,
        directory(&storage.join("collections"))?,
        directory(&storage.join("aliases"))?,
        directory(&snapshots)?,
    ];
    inspect_links(&storage)?;
    inspect_links(&snapshots)?;
    let state = files::checked_private_file(&storage.join("raft_state.json"), &storage)?;
    let state: serde_json::Value =
        serde_json::from_str(&files::read_config(&state, &storage)?.text).map_err(|_| invalid())?;
    let peer = state["this_peer_id"]
        .as_u64()
        .filter(|p| *p != 0)
        .ok_or_else(invalid)?;
    serde_json::to_vec(&(dirs, peer)).map_err(|_| invalid())
}
impl QdrantModule {
    fn marker(&self, bin: &Path) -> PathBuf {
        let id = Sha256::digest(bin.as_os_str().as_encoded_bytes());
        self.owner.path.join(format!("storage-{id:x}.json"))
    }
    pub(super) fn check_directory(&self, bin: &Path) -> Result<()> {
        let root = installation_dir(bin)?;
        let initialized = root.join(".qdrant-initialized");
        if initialized.is_symlink() || initialized.try_exists()? {
            files::checked_private_file(&initialized, root)?;
        }
        let marker = self.marker(bin);
        if marker.is_symlink() || marker.try_exists()? {
            files::checked_private_file(&marker, &self.owner.path)?;
            if fs::read(marker)? != record(root)? {
                return Err(invalid());
            }
        } else {
            if initialized.try_exists()? {
                return Err(invalid());
            }
            for name in ["storage", "snapshots"] {
                let dir = root.join(name);
                if dir.is_symlink() || dir.try_exists()? {
                    directory(&dir)?;
                    if fs::read_dir(dir)?.next().is_some() {
                        return Err(invalid());
                    }
                }
            }
        }
        Ok(())
    }
    pub(super) fn prepare_storage(&self, bin: &Path) -> Result<Option<FreshStore>> {
        self.check_directory(bin)?;
        if self.marker(bin).try_exists()? {
            return Ok(None);
        }
        let root = installation_dir(bin)?;
        for name in ["storage", "snapshots"] {
            let dir = root.join(name);
            if !dir.try_exists()? {
                fs::create_dir(dir)?;
            }
        }
        let fresh = FreshStore::capture(root)?;
        self.check_directory(bin)?;
        Ok(Some(fresh))
    }
    pub(super) fn remember_data(&self, bin: &Path, fresh: Option<&FreshStore>) -> Result<()> {
        let marker = self.marker(bin);
        if marker.is_symlink() || marker.try_exists()? {
            return self.check_directory(bin);
        }
        let root = installation_dir(bin)?;
        let data = record(root)?;
        if Some(&FreshStore::capture(root)?) != fresh {
            return Err(invalid());
        }
        let mut temp = tempfile::NamedTempFile::new_in(&self.owner.path)?;
        temp.write_all(&data)?;
        temp.persist_noclobber(marker).map_err(|e| e.error)?;
        Ok(())
    }
}
