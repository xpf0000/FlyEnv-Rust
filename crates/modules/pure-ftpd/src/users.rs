//! Ordinary-account Pure-FTPd storage. The module serializes edits through
//! refreshUsers; this layer publishes only after pure-pw has finished successfully.
mod command;
#[cfg(test)]
mod tests;
use flyenv_platform::command::check_active;
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    fs::{self, OpenOptions},
    io::{ErrorKind, Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
    path::Path,
};

const PASSWD: &str = "pureftpd.passwd";
const PDB: &str = "pureftpd.pdb";
const JSON: &str = "pureftpd.json";
const LIMIT: u64 = 1024 * 1024;

#[derive(Serialize, Deserialize, Clone)]
pub(super) struct User {
    pub user: String,
    pub pass: String,
    pub dir: String,
}
#[derive(Serialize, Deserialize)]
struct Row {
    #[serde(flatten)]
    item: User,
    #[serde(flatten)]
    extra: serde_json::Map<String, serde_json::Value>,
}

fn invalid() -> Error {
    Error::new("accounts", "Invalid Pure-FTPd account data")
}
fn stale() -> Error {
    Error::new("stale", "Pure-FTPd accounts changed. Refresh and retry.")
}
fn missing() -> Error {
    Error::new("account", "FTP account no longer exists")
}

// Accept a directory alias, never a link in place of a fixed input. Open before
// checking the regular-file bit so a swapped FIFO cannot block a shutdown.
fn read(root: &Path, name: &str) -> Result<Option<Vec<u8>>> {
    let file = match OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
        .open(root.join(name))
    {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let meta = file.metadata()?;
    let limit = if name == JSON { 16 * LIMIT } else { LIMIT };
    if !meta.is_file() || meta.nlink() != 1 || meta.len() > limit {
        return Err(invalid());
    }
    let mut data = Vec::new();
    file.take(limit + 1).read_to_end(&mut data)?;
    if data.len() as u64 > limit {
        return Err(invalid());
    }
    Ok(Some(data))
}

pub(super) fn inputs(root: &Path) -> Result<String> {
    let users =
        String::from_utf8(read(root, PASSWD)?.unwrap_or_default()).map_err(|_| invalid())?;
    let size = serde_json::to_vec(&serde_json::json!({"users":users}))
        .map_err(|_| invalid())?
        .len();
    if size > LIMIT as usize - 8192 {
        return Err(Error::new(
            "accounts",
            "FTP inputs exceed the Helper request size limit",
        ));
    }
    Ok(users)
}

fn rows(root: &Path) -> Result<(Vec<Row>, String)> {
    let raw = read(root, JSON)?.unwrap_or_else(|| b"[]".to_vec());
    let rows: Vec<Row> = serde_json::from_slice(&raw).map_err(|_| invalid())?;
    let mut names = HashSet::new();
    for row in &rows {
        if row.item.user.is_empty() || !names.insert(&row.item.user) {
            return Err(invalid());
        }
    }
    Ok((rows, format!("{:x}", Sha256::digest(&raw))))
}

pub(super) fn list(root: &Path) -> Result<(Vec<User>, String)> {
    let (entries, revision) = rows(root)?;
    Ok((entries.into_iter().map(|r| r.item).collect(), revision))
}

pub(super) fn save(
    root: &Path,
    install_dir: &Path,
    revision: &str,
    mut item: User,
    editing: bool,
) -> Result<()> {
    item.user = item.user.trim().into();
    item.pass = item.pass.trim().into();
    let dir = Path::new(&item.dir);
    if !dir.is_absolute() || !dir.is_dir() {
        return Err(Error::new("directory", "Folder does not exist"));
    }
    if item.dir.contains([':', '\r', '\n', '\0'])
        || item.pass.is_empty()
        || item.pass.contains(['\r', '\n', '\0'])
    {
        return Err(invalid());
    }
    let user = item.user.clone();
    change(root, install_dir, revision, &user, Some((item, editing)))
}
pub(super) fn remove(root: &Path, install_dir: &Path, revision: &str, user: &str) -> Result<()> {
    change(root, install_dir, revision, user, None)
}

fn change(
    root: &Path,
    install_dir: &Path,
    revision: &str,
    user: &str,
    save: Option<(User, bool)>,
) -> Result<()> {
    check_active()?;
    if user.is_empty()
        || user.len() > 128
        || user.starts_with('-')
        || user.contains([':', '\r', '\n', '\0'])
    {
        return Err(invalid());
    }
    let (mut entries, current) = rows(root)?;
    if current != revision {
        return Err(stale());
    }
    let index = entries.iter().position(|r| r.item.user == user);
    let insert = match save {
        Some((item, true)) => {
            let i = index.ok_or_else(missing)?;
            entries[i].item = item;
            Some(&entries[i].item)
        }
        Some((item, false)) => {
            if index.is_some() {
                return Err(stale());
            }
            entries.insert(
                0,
                Row {
                    item,
                    extra: Default::default(),
                },
            );
            Some(&entries[0].item)
        }
        None => {
            entries.remove(index.ok_or_else(missing)?);
            None
        }
    };
    let tool = command::tool(install_dir)?;
    let before = inputs(root)?;
    let existed = contains(&before, user);
    let stage = tempfile::Builder::new()
        .prefix(".accounts-")
        .tempdir_in(root)?;
    fs::set_permissions(stage.path(), fs::Permissions::from_mode(0o700))?;
    let mut names = Vec::new();
    if existed || insert.is_some() {
        write(stage.path(), PASSWD, before.as_bytes())?;
        if existed {
            command::delete(&tool, stage.path(), user)?;
        }
        if let Some(item) = insert {
            command::add(&tool, stage.path(), item)?;
        }
        let after = inputs(stage.path())?;
        if contains(&after, user) != insert.is_some() {
            return Err(invalid());
        }
        for name in [PASSWD, PDB] {
            let file = stage.path().join(name);
            if read(stage.path(), name)?.is_none()
                || file.metadata()?.uid() != stage.path().metadata()?.uid()
            {
                return Err(invalid());
            }
            fs::set_permissions(file, fs::Permissions::from_mode(0o600))?;
            names.push(name);
        }
    }
    let encoded = serde_json::to_vec(&entries).map_err(|_| invalid())?;
    if encoded.len() as u64 > 16 * LIMIT {
        return Err(invalid());
    }
    write(stage.path(), JSON, &encoded)?;
    names.push(JSON);
    check_active()?;
    if rows(root)?.1 != revision || inputs(root)? != before {
        return Err(stale());
    }
    publish(root, stage.path(), &names)
}

fn contains(data: &str, user: &str) -> bool {
    data.lines()
        .any(|line| line.split_once(':').is_some_and(|(name, _)| name == user))
}

fn write(root: &Path, name: &str, data: &[u8]) -> Result<()> {
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(root.join(name))?;
    file.write_all(data)?;
    file.sync_all()?;
    Ok(())
}

// Keep previous files inside the private staging directory for rollback if
// publishing a later file fails. No helper call occurs within this transaction.
fn publish(root: &Path, stage: &Path, names: &[&str]) -> Result<()> {
    let backups = stage.join("old");
    fs::create_dir(&backups)?;
    for name in names {
        if let Some(data) = read(root, name)? {
            write(&backups, name, &data)?
        }
    }
    for (index, name) in names.iter().enumerate() {
        if let Err(error) = fs::rename(stage.join(name), root.join(name)) {
            let mut failed = false;
            for previous in names[..index].iter().rev() {
                let original = backups.join(previous);
                let target = root.join(previous);
                let restore = if original.exists() {
                    fs::rename(original, target)
                } else {
                    fs::remove_file(target)
                };
                failed |= restore.is_err();
            }
            if failed {
                return Err(Error::new(
                    "accounts",
                    "Could not restore the previous FTP account files",
                ));
            }
            return Err(error.into());
        }
    }
    Ok(())
}
