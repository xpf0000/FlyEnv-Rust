use super::*;
use flyenv_core::files::checked_private_file;
use flyenv_shared::preferences;
use sha2::{Digest, Sha256};
use std::{collections::HashSet, path::PathBuf};
const FILE: &str = "ftp-srv.json";
#[derive(Serialize, Deserialize, Clone)]
pub(super) struct User {
    pub user: String,
    pub pass: String,
    pub dir: String,
}
#[derive(Serialize, Deserialize)]
struct Stored {
    #[serde(flatten)]
    item: User,
    #[serde(flatten)]
    extra: serde_json::Map<String, serde_json::Value>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Save {
    pub item: User,
    pub revision: String,
    pub editing: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Target {
    pub user: String,
    pub revision: String,
}
pub(super) struct Store {
    owner: ManagedDirectory,
    gate: Mutex<()>,
}
fn invalid() -> Error {
    Error::new("accounts", "Cannot read FTP accounts")
}
fn stale() -> Error {
    Error::new("stale", "FTP accounts changed. Refresh the list.")
}
pub(super) fn directory(value: &str) -> Result<PathBuf> {
    let path = Path::new(value);
    if !path.is_absolute() || !path.is_dir() {
        return Err(Error::new("directory", "Folder does not exist"));
    }
    Ok(path.canonicalize()?)
}
impl Store {
    pub fn new(owner: ManagedDirectory) -> Self {
        Self {
            owner,
            gate: Default::default(),
        }
    }
    fn read(&self, expected: Option<&str>) -> Result<(Vec<Stored>, String)> {
        let root = &self.owner.path;
        let file = root.join(FILE);
        let bytes = if file.is_symlink() || file.try_exists()? {
            fs::read(checked_private_file(&file, root)?)?
        } else {
            b"[]".to_vec()
        };
        let revision = format!("{:x}", Sha256::digest(&bytes));
        if expected.is_some_and(|v| v != revision) {
            return Err(stale());
        }
        let rows: Vec<Stored> = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
        let mut names = HashSet::new();
        for row in &rows {
            if row.item.user.is_empty()
                || row.item.pass.is_empty()
                || !Path::new(&row.item.dir).is_absolute()
                || !names.insert(&row.item.user)
            {
                return Err(invalid());
            }
        }
        Ok((rows, revision))
    }
    fn write(&self, rows: &[Stored]) -> Result<()> {
        preferences::write(&self.owner.path, FILE, rows)
            .map_err(|_| Error::new("save", "Cannot save FTP accounts"))?;
        Ok(())
    }
    pub fn list(&self) -> Result<(Vec<User>, String)> {
        let _guard = lock(&self.gate)?;
        let (rows, revision) = self.read(None)?;
        Ok((rows.into_iter().map(|v| v.item).collect(), revision))
    }
    pub fn save(&self, req: Save) -> Result<bool> {
        let _guard = lock(&self.gate)?;
        let (mut rows, _) = self.read(Some(&req.revision))?;
        let mut item = req.item;
        item.user = item.user.trim().to_owned();
        item.pass = item.pass.trim().to_owned();
        if [&item.user, &item.pass]
            .iter()
            .any(|s| s.is_empty() || s.chars().any(char::is_control))
        {
            return Err(Error::new("account", "Invalid username or password"));
        }
        directory(&item.dir)?;
        match (
            rows.iter_mut().find(|row| row.item.user == item.user),
            req.editing,
        ) {
            (Some(row), true) => row.item = item,
            (None, false) => rows.insert(
                0,
                Stored {
                    item,
                    extra: Default::default(),
                },
            ),
            _ => return Err(stale()),
        }
        self.write(&rows)?;
        Ok(true)
    }
    pub fn remove(&self, req: &Target) -> Result<()> {
        let _guard = lock(&self.gate)?;
        let (mut rows, _) = self.read(Some(&req.revision))?;
        let index = rows
            .iter()
            .position(|r| r.item.user == req.user)
            .ok_or_else(stale)?;
        rows.remove(index);
        self.write(&rows)
    }
    pub fn directory(&self, req: &Target) -> Result<PathBuf> {
        let _guard = lock(&self.gate)?;
        let (rows, _) = self.read(Some(&req.revision))?;
        directory(
            &rows
                .iter()
                .find(|r| r.item.user == req.user)
                .ok_or_else(stale)?
                .item
                .dir,
        )
    }
}
