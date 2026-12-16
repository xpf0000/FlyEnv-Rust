//! N8N12–16, FlyEnv c39c72d N8N/database.ts. Local SQLite operations
//! require neither a running n8n process nor a remote login.
#[cfg(test)]
mod tests;

use chrono::Utc;
use flyenv_platform::command::check_active;
use flyenv_shared::{Error, Result};
use rusqlite::{Connection, OpenFlags, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, Metadata},
    io::ErrorKind,
    os::unix::fs::MetadataExt,
    path::{Component, Path},
    time::Duration,
};
use uuid::Uuid;

const DATABASE: &str = "database.sqlite";
const OWNER: &str = "global:owner";
const MEMBER: &str = "global:member";
const ADMIN: &str = "global:admin";

#[derive(Serialize, Default)]
pub(super) struct Snapshot {
    pub(super) revision: String,
    pub(super) rows: Vec<User>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct User {
    pub(super) id: String,
    pub(super) email: String,
    pub(super) first_name: String,
    pub(super) last_name: String,
    pub(super) role_slug: String,
    pub(super) disabled: bool,
    pub(super) is_pending: bool,
}

// Requests may carry a password. Keep them out of logs and responses.
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Change {
    pub(super) revision: String,
    pub(super) action: String,
    #[serde(default)]
    pub(super) id: String,
    #[serde(default)]
    pub(super) email: String,
    #[serde(default)]
    pub(super) first_name: String,
    #[serde(default)]
    pub(super) last_name: String,
    #[serde(default)]
    pub(super) role_slug: String,
    #[serde(default)]
    pub(super) password: String,
    #[serde(default)]
    pub(super) disabled: bool,
}

fn invalid() -> Error {
    Error::new("argument", "Invalid n8n account request")
}
fn changed() -> Error {
    Error::new(
        "conflict",
        "The n8n database or account changed. Refresh the user list.",
    )
}
fn unsafe_path() -> Error {
    Error::new(
        "ownership",
        "Unexpected n8n data directory or database link",
    )
}
fn database_error(_: rusqlite::Error) -> Error {
    // A constraint or a trigger could include user data in its error text.
    Error::new("n8nDatabase", "Unable to access the n8n user database")
}

fn metadata(path: &Path) -> Result<Option<Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(meta) => Ok(Some(meta)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

// Bind a page to this directory and this file, without invalidating the page
// on each legitimate write from the service or another user action.
fn revision(dir: &Path) -> Result<Option<String>> {
    if !dir.is_absolute() || dir.components().any(|c| c == Component::ParentDir) {
        return Err(unsafe_path());
    }
    for part in dir.ancestors().collect::<Vec<_>>().into_iter().rev() {
        let Some(entry) = metadata(part)? else {
            return Ok(None);
        };
        if !entry.is_dir() {
            return Err(unsafe_path());
        }
    }
    let Some(db) = metadata(&dir.join(DATABASE))? else {
        return Ok(None);
    };
    if !db.is_file() || db.nlink() != 1 {
        return Err(unsafe_path());
    }
    for file in [
        "database.sqlite-journal",
        "database.sqlite-wal",
        "database.sqlite-shm",
    ] {
        if metadata(&dir.join(file))?.is_some_and(|m| !m.is_file() || m.nlink() != 1) {
            return Err(unsafe_path());
        }
    }
    let root = fs::symlink_metadata(dir)?;
    let mut hash = Sha256::new();
    hash.update(dir.as_os_str().as_encoded_bytes());
    for entry in [root, db] {
        hash.update(entry.dev().to_le_bytes());
        hash.update(entry.ino().to_le_bytes());
    }
    Ok(Some(format!("{:x}", hash.finalize())))
}

fn verify(dir: &Path, expected: &str) -> Result<()> {
    check_active()?;
    if revision(dir)?.as_deref() != Some(expected) {
        return Err(changed());
    }
    Ok(())
}

fn open(dir: &Path, expected: &str, flags: OpenFlags) -> Result<Connection> {
    let db =
        Connection::open_with_flags(dir.join(DATABASE), flags | OpenFlags::SQLITE_OPEN_NOFOLLOW)
            .map_err(database_error)?;
    verify(dir, expected)?;
    db.busy_timeout(Duration::from_millis(500))
        .map_err(database_error)?;
    db.execute_batch("PRAGMA trusted_schema=OFF;")
        .map_err(database_error)?;
    Ok(db)
}

pub(super) fn list(directory: &Path) -> Result<Snapshot> {
    check_active()?;
    let Some(revision) = revision(directory)? else {
        return Ok(Snapshot::default());
    };
    let db = open(directory, &revision, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut query = db
        .prepare(
            "SELECT id,coalesce(email,''),coalesce(firstName,''),coalesce(lastName,''),
            coalesce(roleSlug,''),coalesce(disabled,0),password IS NULL OR password = ''
         FROM user",
        )
        .map_err(database_error)?;
    let records = query
        .query_map([], |row| {
            Ok(User {
                id: row.get(0)?,
                email: row.get(1)?,
                first_name: row.get(2)?,
                last_name: row.get(3)?,
                role_slug: row.get(4)?,
                disabled: row.get(5)?,
                is_pending: row.get(6)?,
            })
        })
        .map_err(database_error)?;
    let mut rows = Vec::new();
    for user in records {
        check_active()?;
        rows.push(user.map_err(database_error)?);
    }
    verify(directory, &revision)?;
    Ok(Snapshot { revision, rows })
}

fn editable_role(role: &str) -> Result<&str> {
    match role {
        MEMBER | ADMIN => Ok(role),
        _ => Err(invalid()),
    }
}

fn create(db: &Connection, req: &Change, hash: &str, now: &str) -> Result<usize> {
    if req.email.is_empty() {
        return Err(invalid());
    }
    let role = if req.role_slug.is_empty() {
        MEMBER
    } else {
        editable_role(&req.role_slug)?
    };
    let exists: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM user WHERE email=?1)",
            [&req.email],
            |r| r.get(0),
        )
        .map_err(database_error)?;
    if exists {
        return Err(Error::new(
            "duplicate",
            "The n8n email address already exists",
        ));
    }
    db.execute(
        "INSERT INTO user
             (id,email,firstName,lastName,password,roleSlug,disabled,createdAt,updatedAt)
         VALUES(?1,?2,?3,?4,?5,?6,0,?7,?7)",
        params![
            Uuid::new_v4().to_string(),
            req.email,
            req.first_name,
            req.last_name,
            hash,
            role,
            now
        ],
    )
    .map_err(database_error)
}

fn apply(db: &Connection, req: &Change, owner_email: Option<&str>, hash: &str) -> Result<usize> {
    let now = Utc::now().format("%Y-%m-%d %H:%M:%S%.3f").to_string();
    let id = &req.id;
    match req.action.as_str() {
        "create" => return create(db, req, hash, &now),
        "ownerPassword" => {
            let email = owner_email
                .filter(|s| !s.is_empty())
                .ok_or_else(|| Error::new("ownerEmail", "N8N_OWNER_EMAIL is not configured"))?;
            db.execute(
                "UPDATE user SET password=?1,updatedAt=?2 WHERE email=?3 AND roleSlug=?4",
                params![hash, now, email, OWNER],
            )
        }
        _ if id.is_empty() => return Err(invalid()),
        "name" => db.execute(
            "UPDATE user SET firstName=?1,lastName=?2,updatedAt=?3 WHERE id=?4",
            params![req.first_name, req.last_name, now, id],
        ),
        "password" => db.execute(
            "UPDATE user SET password=?1,updatedAt=?2 WHERE id=?3",
            params![hash, now, id],
        ),
        "role" => db.execute(
            "UPDATE user SET roleSlug=?1,updatedAt=?2 WHERE id=?3 AND roleSlug<>?4",
            params![editable_role(&req.role_slug)?, now, id, OWNER],
        ),
        "disabled" => db.execute(
            "UPDATE user SET disabled=?1,updatedAt=?2 WHERE id=?3 AND roleSlug<>?4",
            params![req.disabled, now, id, OWNER],
        ),
        "delete" => db.execute(
            "DELETE FROM user WHERE id=?1 AND roleSlug<>?2",
            params![id, OWNER],
        ),
        _ => return Err(invalid()),
    }
    .map_err(database_error)
}

pub(super) fn mutate(directory: &Path, req: Change, owner_email: Option<&str>) -> Result<bool> {
    verify(directory, &req.revision)?;
    // Do the expensive hash outside the write transaction. Role conditions
    // are evaluated by SQLite in the same statement as the actual write.
    let hash = match req.action.as_str() {
        "create" | "password" | "ownerPassword" => {
            if req.password.is_empty() {
                return Err(invalid());
            }
            bcrypt::hash(req.password.as_bytes(), 10)
                .map_err(|_| Error::new("password", "Unable to encode the n8n password"))?
        }
        _ => String::new(),
    };
    verify(directory, &req.revision)?;
    let mut db = open(directory, &req.revision, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    let transaction = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(database_error)?;
    verify(directory, &req.revision)?;
    if apply(&transaction, &req, owner_email, &hash)? != 1 {
        return Err(changed());
    }
    verify(directory, &req.revision)?;
    transaction.commit().map_err(database_error)?;
    Ok(true)
}
