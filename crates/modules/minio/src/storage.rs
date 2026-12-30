//! Registered data directories belong to the module lease and their on-disk device/inode.
use super::*;
use flyenv_core::files;
use flyenv_core::user_config::DirectoryUse;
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
pub(super) struct Grant {
    bin: PathBuf,
    path: PathBuf,
    identity: fs::File,
}
fn identity(path: &Path) -> Result<(u64, u64)> {
    let meta = path.symlink_metadata()?;
    if !meta.is_dir() || path.canonicalize()? != path {
        return Err(Error::new(
            "ownership",
            "Select a real MinIO directory without links",
        ));
    }
    Ok((meta.dev(), meta.ino()))
}
impl MinioModule {
    // Only the native folder picker can issue a grant. Holding the directory
    // open prevents inode reuse between the panel and the user's confirmation.
    pub(super) fn pick_storage(&self, bin: &Path, path: &Path) -> Result<PathBuf> {
        let _files = lock(&self.files)?;
        self.verified_version(bin)?;
        let mut grant = lock(&self.picked)?;
        grant.take();
        if path.starts_with(&self.owner.path) {
            return self.private_directory(path);
        }
        let app = self.owner.path.parent().unwrap_or(&self.owner.path);
        if path.starts_with(app)
            && !flyenv_core::user_config::desktop_default(&self.owner.path, path, "data")?
            || app.starts_with(path)
            || bin.starts_with(path)
            || bin.parent().is_some_and(|d| path.starts_with(d))
        {
            return Err(Error::new(
                "ownership",
                "Select storage outside the application and installation directories",
            ));
        }
        identity(path)?;
        *grant = Some(Grant {
            bin: bin.into(),
            path: path.into(),
            identity: fs::File::open(path)?,
        });
        Ok(path.into())
    }
    pub(super) fn cancel_storage(&self, bin: &Path, path: &Path) -> Result<bool> {
        Ok(lock(&self.picked)?
            .take_if(|g| g.bin == bin && g.path == path)
            .is_some())
    }
    fn external(&self, bin: &Path, path: &Path, release: &str, db: &mut Database) -> Result<()> {
        let grant = lock(&self.picked)?
            .take()
            .filter(|g| g.bin == bin && g.path == path)
            .ok_or_else(|| {
                Error::new(
                    "outsideRoot",
                    "Choose this directory in the system folder picker first",
                )
            })?;
        let meta = grant.identity.metadata()?;
        let (dev, inode) = identity(path)?;
        if (dev, inode) != (meta.dev(), meta.ino())
            || db
                .receipts
                .keys()
                .any(|p| p != path && (p.starts_with(path) || path.starts_with(p)))
        {
            return Err(Error::new(
                "ownership",
                "Choose a separate, unchanged object store",
            ));
        }
        if db.receipts.contains_key(path) {
            return self.check_storage(path, release, false);
        }
        inspect_external(path)?;
        db.receipts.insert(
            path.into(),
            Receipt {
                dev,
                inode,
                release: release.into(),
            },
        );
        Ok(())
    }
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
        if !path.starts_with(&self.owner.path) {
            let db = self.database()?;
            if let Some(r) = db.receipts.get(path)
                && identity(path)? == (r.dev, r.inode)
            {
                return Ok(path.into());
            }
            return Err(Error::new(
                "ownership",
                "The external MinIO directory is missing or has been replaced",
            ));
        }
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
    fn target(&self, bin: &Path, purpose: DirectoryUse) -> Result<Storage> {
        let release = self.verified_version(bin)?;
        let db = self.database()?;
        let path = match db.locations.get(bin) {
            Some(path) => path.clone(),
            None => {
                let default = self.owner.path.join("data");
                if let Some(old) = flyenv_core::user_config::desktop_directory(
                    &self.owner.path,
                    "flyenv-minio-storage-dir",
                    bin,
                    "minio/data",
                    db.receipts.contains_key(&default),
                )? {
                    if purpose == DirectoryUse::Access {
                        return Err(Error::new(
                            "ownership",
                            "Choose and confirm the desktop MinIO directory before starting",
                        ));
                    }
                    return self.storage_for_display(bin, &release, old);
                }
                default
            }
        };
        self.storage_for_display(bin, &release, path)
    }

    fn storage_for_display(&self, bin: &Path, release: &str, path: PathBuf) -> Result<Storage> {
        // Resolve log identities even when a removable drive is offline.
        // Opening and starting use selected_path, which verifies the receipt.
        let identity = self.document_target(bin, release)?;
        Ok(Storage {
            root: self.owner.path.join("volumes"),
            path,
            stdout_kind: identity.0,
            stderr_kind: identity.1,
        })
    }
    pub(super) fn storage(&self, bin: &Path) -> Result<Storage> {
        let _guard = lock(&self.files)?;
        self.target(bin, DirectoryUse::Display)
    }
    pub(super) fn selected_path(&self, bin: &Path) -> Result<PathBuf> {
        self.private_directory(&self.target(bin, DirectoryUse::Access)?.path)
    }
    pub(super) fn set_storage(&self, bin: &Path, path: &Path) -> Result<Storage> {
        let _guard = lock(&self.files)?;
        let release = self.verified_version(bin)?;
        let path = if path.is_absolute() {
            path.to_owned()
        } else {
            self.owner.path.join("volumes").join(path)
        };
        let mut db = self.database()?;
        let path = if path.starts_with(&self.owner.path) {
            let private = self.private_directory(&path)?;
            self.check_storage(&private, &release, false)?;
            private
        } else {
            self.external(bin, &path, &release, &mut db)?;
            path
        };
        db.locations.insert(bin.to_owned(), path);
        self.save_database(&db)?;
        self.target(bin, DirectoryUse::Display)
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
                return if path.starts_with(&self.owner.path) {
                    inspect_tree(&path)
                } else {
                    inspect_external(&path)
                };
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

fn inspect_external(path: &Path) -> Result<()> {
    inspect_tree(path)?;
    if fs::read_dir(path)?.next().is_some() {
        let file = path.join(".minio.sys/format.json");
        if !file.is_file() || file.metadata()?.len() > 1048576 {
            return Err(Error::new(
                "ownership",
                "Select an empty directory or a single-drive MinIO store",
            ));
        }
        let format: serde_json::Value = serde_json::from_slice(&fs::read(file)?)
            .map_err(|_| Error::new("ownership", "Invalid MinIO format"))?;
        let drive = &format["xl"]["this"];
        if !matches!(format["format"].as_str(), Some("xl-single" | "xl"))
            || drive.as_str().is_none_or(str::is_empty)
            || format["xl"]["sets"] != serde_json::json!([[drive]])
        {
            return Err(Error::new("ownership", "Select a single-drive MinIO store"));
        }
    }
    Ok(())
}
