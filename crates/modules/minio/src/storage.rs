//! Registered data directories belong to the module lease and their on-disk device/inode.
use super::*;
use flyenv_core::files;
use serde::{Deserialize, Serialize};
use std::{io::Write, os::unix::fs::MetadataExt};

#[derive(Default, Deserialize, Serialize)]
struct Database {
    locations: BTreeMap<PathBuf, PathBuf>,
    receipts: BTreeMap<PathBuf, Receipt>,
}
#[derive(Deserialize, Serialize)]
struct Receipt {
    dev: u64,
    inode: u64,
    release: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Storage {
    pub root: PathBuf,
    pub path: PathBuf,
    pub stdout_kind: String,
    pub stderr_kind: String,
}
impl MinioModule {
    fn database(&self) -> Result<Database> {
        let p = self.owner.path.join("storage.json");
        if !p.try_exists()? && !p.is_symlink() {
            return Ok(Database::default());
        }
        files::checked_private_file(&p, &self.owner.path)?;
        serde_json::from_str(&files::read_config(&p, &self.owner.path)?.text)
            .map_err(|_| Error::new("storage", "Invalid MinIO storage registry"))
    }
    fn save_database(&self, data: &Database) -> Result<()> {
        let p = self.owner.path.join("storage.json");
        if p.try_exists()? || p.is_symlink() {
            files::checked_private_file(&p, &self.owner.path)?;
        }
        let mut tmp = tempfile::NamedTempFile::new_in(&self.owner.path)?;
        tmp.write_all(
            &serde_json::to_vec(data)
                .map_err(|_| Error::new("storage", "Cannot encode MinIO storage registry"))?,
        )?;
        tmp.as_file().sync_all()?;
        tmp.persist(p).map_err(|e| e.error)?;
        Ok(())
    }
    fn private_directory(&self, path: &Path) -> Result<PathBuf> {
        let relative = path.strip_prefix(&self.owner.path).map_err(|_| {
            Error::new(
                "outsideRoot",
                "Choose a directory under this MinIO instance's private volumes folder",
            )
        })?;
        let mut components = relative.components();
        match components.next() {
            Some(std::path::Component::Normal(first))
                if first == "data" && components.next().is_none() => {}
            Some(std::path::Component::Normal(first))
                if first == "volumes"
                    && components
                        .next()
                        .is_some_and(|c| matches!(c, std::path::Component::Normal(_)))
                    && components.all(|c| matches!(c, std::path::Component::Normal(_))) => {}
            _ => {
                return Err(Error::new(
                    "outsideRoot",
                    "Choose the default store or a subdirectory in private volumes",
                ));
            }
        }
        if self.database()?.receipts.keys().any(|existing| {
            existing != path && (existing.starts_with(path) || path.starts_with(existing))
        }) {
            return Err(Error::new(
                "ownership",
                "Choose a directory separate from the existing object store",
            ));
        }
        self.owner.create_subdirectory(relative)
    }
    fn target(&self, bin: &Path) -> Result<Storage> {
        let release = self.verified_version(bin)?;
        let db = self.database()?;
        let path = db
            .locations
            .get(bin)
            .cloned()
            .unwrap_or_else(|| self.owner.path.join("data"));
        let path = self.private_directory(&path)?;
        let identity = self.document_target(bin, &release)?;
        Ok(Storage {
            root: self.owner.path.join("volumes"),
            path,
            stdout_kind: identity.0,
            stderr_kind: identity.1,
        })
    }
    pub(super) fn storage(&self, bin: &Path) -> Result<Storage> {
        let _guard = lock(&self.files)?;
        self.target(bin)
    }
    pub(super) fn selected_path(&self, bin: &Path) -> Result<PathBuf> {
        Ok(self.target(bin)?.path)
    }
    pub(super) fn set_storage(&self, bin: &Path, path: &Path) -> Result<Storage> {
        let _guard = lock(&self.files)?;
        let release = self.verified_version(bin)?;
        let path = if path.is_absolute() {
            path.to_owned()
        } else {
            self.owner.path.join("volumes").join(path)
        };
        let path = self.private_directory(&path)?;
        self.check_storage(&path, &release, false)?;
        let mut db = self.database()?;
        db.locations.insert(bin.to_owned(), path);
        self.save_database(&db)?;
        self.target(bin)
    }
    pub(super) fn check_storage(&self, path: &Path, release: &str, claim: bool) -> Result<()> {
        let mut db = self.database()?;
        let path = self.private_directory(path)?;
        let meta = path.metadata()?;
        let empty = fs::read_dir(&path)?.next().is_none();
        if let Some(record) = db.receipts.get(&path) {
            if (record.dev, record.inode) != (meta.dev(), meta.ino()) {
                return Err(Error::new(
                    "ownership",
                    "The registered MinIO storage directory was replaced",
                ));
            }
            if record.release == release {
                return inspect_tree(&path);
            }
            if !empty {
                return Err(Error::new(
                    "dataVersion",
                    "Use a separate private object store for a different release",
                ));
            }
        } else if !empty {
            return Err(Error::new(
                "ownership",
                "Existing objects have no private MinIO registration",
            ));
        }
        if claim {
            db.receipts.insert(
                path,
                Receipt {
                    dev: meta.dev(),
                    inode: meta.ino(),
                    release: release.into(),
                },
            );
            self.save_database(&db)?;
        }
        Ok(())
    }
}
fn inspect_tree(path: &Path) -> Result<()> {
    let mut dirs = vec![path.to_owned()];
    while let Some(dir) = dirs.pop() {
        for e in fs::read_dir(dir)? {
            let entry = e?;
            let ty = entry.file_type()?;
            if ty.is_dir() {
                dirs.push(entry.path())
            } else if !ty.is_file() || entry.metadata()?.nlink() != 1 {
                return Err(Error::new(
                    "ownership",
                    "Object store contains a linked or unsupported entry",
                ));
            }
        }
    }
    Ok(())
}
