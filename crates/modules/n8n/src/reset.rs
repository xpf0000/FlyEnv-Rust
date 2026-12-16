//! N8N10. The UI confirms a specific set of files. Keep one SQLite connection
//! and its exclusive transaction alive until both confirmed removals finish.
#[cfg(test)]
mod tests;

use super::{conflict, invalid};
use flyenv_core::files;
use flyenv_platform::command::{check_active, command_output};
use flyenv_shared::{Error, Result};
use rusqlite::{Connection, ErrorCode, OpenFlags, TransactionBehavior};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{io::ErrorKind, os::unix::fs::MetadataExt, path::Path, process::Command, time::Duration};

const STORE: &str = "database.sqlite";
const LEGACY: &str = ".n8n-user-management.json";

fn busy() -> Error {
    Error::new(
        "busy",
        "Close all users of the n8n database before resetting it.",
    )
}
fn sql_error(error: rusqlite::Error) -> Error {
    match error.sqlite_error_code() {
        Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => busy(),
        _ => Error::new("n8nDatabase", "Cannot verify the n8n database for reset."),
    }
}

#[derive(Serialize)]
struct Target<'a> {
    path: &'a Path,
    identity: String,
}

#[derive(PartialEq, Eq)]
struct Selection {
    directory: Option<String>,
    database: Option<String>,
    legacy: Option<String>,
    wal: Option<(String, String)>,
}

fn file_stamp(dir: &Path, name: &str) -> Result<Option<String>> {
    let path = dir.join(name);
    let meta = match path.symlink_metadata() {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        other => other?,
    };
    if !meta.is_file() || meta.nlink() != 1 {
        return Err(invalid());
    }
    files::checked_private_file(&path, dir)?;
    Ok(Some(format!(
        "{}:{}:{}:{}:{}:{}",
        files::file_id(&meta)?,
        meta.len(),
        meta.mtime(),
        meta.mtime_nsec(),
        meta.ctime(),
        meta.ctime_nsec()
    )))
}

fn check_journals(dir: &Path, locked: bool) -> Result<()> {
    for name in [
        "database.sqlite-wal",
        "database.sqlite-shm",
        "database.sqlite-journal",
    ] {
        match dir.join(name).symlink_metadata() {
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
            // SQLite in exclusive locking mode creates its own empty WAL.
            // Never accept a pre-existing sidecar, frames, or another holder.
            Ok(m)
                if locked
                    && name == "database.sqlite-wal"
                    && m.is_file()
                    && m.nlink() == 1
                    && m.len() == 0 =>
            {
                check_handles(&dir.join(name), true)?;
            }
            Ok(_) => return Err(busy()),
        }
    }
    Ok(())
}

impl Selection {
    fn read(dir: &Path, locked: bool) -> Result<Self> {
        check_active()?;
        if !dir.is_absolute() || dir.parent().is_none() {
            return Err(invalid());
        }
        let directory = match dir.symlink_metadata() {
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            other => {
                let meta = other?;
                if !meta.is_dir() || dir.canonicalize()? != dir {
                    return Err(invalid());
                }
                Some(files::file_id(&meta)?)
            }
        };
        let wal = if !locked
            && dir.join("database.sqlite-wal").try_exists()?
            && dir.join("database.sqlite-shm").try_exists()?
        {
            if !dir.join(STORE).is_file()
                || dir
                    .join("database.sqlite-journal")
                    .symlink_metadata()
                    .is_ok()
            {
                return Err(busy());
            }
            let sidecar = |name: &str| -> Result<String> {
                let stamp = file_stamp(dir, name)?.ok_or_else(busy)?;
                check_handles(&dir.join(name), false)?;
                Ok(stamp)
            };
            check_handles(&dir.join(STORE), false)?;
            Some((
                sidecar("database.sqlite-wal")?,
                sidecar("database.sqlite-shm")?,
            ))
        } else {
            check_journals(dir, locked)?;
            None
        };
        Ok(Self {
            directory,
            wal,
            database: file_stamp(dir, STORE)?,
            legacy: file_stamp(dir, LEGACY)?,
        })
    }
    fn token(&self, dir: &Path, revision: &str) -> Result<String> {
        let mut hash = Sha256::new();
        hash.update(revision);
        for field in [&self.directory, &self.database, &self.legacy] {
            hash.update([0]);
            if let Some(stamp) = field {
                hash.update(stamp);
            }
        }
        if let Some((wal, shm)) = &self.wal {
            hash.update(wal);
            hash.update([0]);
            hash.update(shm);
        }
        serde_json::to_string(&Target {
            path: dir,
            identity: format!("{:x}", hash.finalize()),
        })
        .map_err(|_| invalid())
    }
    fn verify(&self, dir: &Path, locked: bool) -> Result<()> {
        if *self != Self::read(dir, locked)? {
            return Err(conflict());
        }
        Ok(())
    }
}

fn open(dir: &Path, flags: OpenFlags) -> Result<Connection> {
    // The preview must not create WAL sidecars. The directory and file stamps
    // are checked on both sides of this read and again under the removal lock.
    let mut uri = url::Url::from_file_path(dir.join(STORE)).map_err(|_| invalid())?;
    if flags.contains(OpenFlags::SQLITE_OPEN_READ_ONLY) {
        uri.set_query(Some("immutable=1"));
    }
    let db = Connection::open_with_flags(
        uri.as_str(),
        flags | OpenFlags::SQLITE_OPEN_NOFOLLOW | OpenFlags::SQLITE_OPEN_URI,
    )
    .map_err(sql_error)?;
    db.busy_timeout(Duration::ZERO).map_err(sql_error)?;
    db.execute_batch("PRAGMA trusted_schema=OFF;")
        .map_err(sql_error)?;
    Ok(db)
}

fn check_schema(db: &Connection) -> Result<()> {
    // Match the fields required by db::list without opening a second
    // connection or fetching any account values.
    db.prepare(
        "SELECT id,email,firstName,lastName,roleSlug,disabled,password FROM main.user LIMIT 0",
    )
    .map_err(sql_error)?;
    Ok(())
}

pub(super) fn target(dir: &Path, revision: &str) -> Result<String> {
    let selection = Selection::read(dir, false)?;
    if selection.database.is_some() {
        let db = open(dir, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        check_schema(&db)?;
    }
    selection.verify(dir, false)?;
    selection.token(dir, revision)
}

// BEGIN EXCLUSIVE blocks DELETE-mode transactions. It cannot detect an idle
// external connection. On macOS ask only for PIDs and descriptors of this file.
// No path, process listing or SQL error is exposed to the renderer.
fn check_handles(file: &Path, our_database: bool) -> Result<()> {
    let out = command_output(
        Command::new("/usr/sbin/lsof")
            .args(["-nP", "-Fpf", "--"])
            .arg(file),
        Duration::from_secs(3),
    )?;
    if !out.stderr.is_empty() {
        return Err(busy());
    }
    if !our_database {
        return if out.status.code() == Some(1) && out.stdout.is_empty() {
            Ok(())
        } else {
            Err(busy())
        };
    }
    let fields = std::str::from_utf8(&out.stdout).map_err(|_| busy())?;
    let mut lines = fields.lines();
    let own = format!("p{}", std::process::id());
    if !out.status.success()
        || lines.next() != Some(own.as_str())
        || !lines.next().is_some_and(|field| field.starts_with('f'))
        || lines.next().is_some()
    {
        return Err(busy());
    }
    Ok(())
}

pub(super) fn remove(dir: &Path, revision: &str, expected: &str) -> Result<bool> {
    let mut selection = Selection::read(dir, false)?;
    if selection.token(dir, revision)? != expected {
        return Err(conflict());
    }
    if selection.wal.is_some() {
        // A stopped n8n may leave a WAL and shared memory behind. Only
        // SQLite may merge its committed frames, after explicit confirmation.
        let id = || files::file_id(&dir.join(STORE).symlink_metadata()?);
        let before = id()?;
        let conn = open(dir, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        check_handles(&dir.join(STORE), true)?;
        check_schema(&conn)?;
        let mode: String = conn
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))
            .map_err(sql_error)?;
        if mode != "wal" {
            return Err(busy());
        }
        let status: i32 = conn
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))
            .map_err(sql_error)?;
        if status != 0 {
            return Err(busy());
        }
        conn.close().map_err(|(_, e)| sql_error(e))?;
        check_journals(dir, false)?;
        if id()? != before {
            return Err(conflict());
        }
        selection.wal = None;
        selection.database = file_stamp(dir, STORE)?;
        selection.verify(dir, false)?;
    }
    let mut db;
    let exclusive = if selection.database.is_some() {
        db = open(dir, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        db.execute_batch("PRAGMA locking_mode=EXCLUSIVE;")
            .map_err(sql_error)?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Exclusive)
            .map_err(sql_error)?;
        check_schema(&tx)?;
        check_handles(&dir.join(STORE), true)?;
        Some(tx)
    } else {
        None
    };
    if selection.legacy.is_some() {
        check_handles(&dir.join(LEGACY), false)?;
    }
    selection.verify(dir, exclusive.is_some())?;
    if selection.database.is_some() {
        // SQLite cannot unlink its own empty WAL on close once the main file
        // is gone. Remove only the verified descriptor while still exclusive.
        let wal = "database.sqlite-wal";
        if file_stamp(dir, wal)?.is_some() {
            check_journals(dir, true)?;
            files::remove_private_files(dir, Path::new(""), &[wal.to_owned()])?;
            selection.verify(dir, false)?;
        }
        files::remove_private_files(dir, Path::new(""), &[STORE.to_owned()])?;
        selection.database = None;
    }
    if selection.legacy.is_some() {
        // The legacy name may have changed while removing the database.
        let deleted = exclusive.is_some();
        selection
            .verify(dir, deleted)
            .and_then(|()| files::remove_private_files(dir, Path::new(""), &[LEGACY.to_owned()]))
            .map_err(|e| {
                if deleted {
                    Error::new("partial", "Database removed, but the legacy file remains")
                } else {
                    e
                }
            })?;
    }
    Ok(true)
}
