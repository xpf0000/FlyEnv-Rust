use super::{
    Client, Error, Paths, Record, Result, Session, check_active, clip,
    files::{Target, files_in},
    invalid, iso,
};
use rusqlite::{Connection, OpenFlags, TransactionBehavior};
use std::{path::Path, time::Duration};
use url::Url;

fn db_error(_: rusqlite::Error) -> Error {
    Error::new("sessionDatabase", "Unable to access the session database")
}

fn open(path: &Path, target: &Target, writable: bool) -> Result<Connection> {
    let flags = if writable {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    };
    let db = Connection::open_with_flags(path, flags | OpenFlags::SQLITE_OPEN_NOFOLLOW)
        .map_err(db_error)?;
    target.matches()?;
    db.busy_timeout(Duration::from_millis(500))
        .map_err(db_error)?;
    db.execute_batch("PRAGMA trusted_schema=OFF;")
        .map_err(db_error)?;
    Ok(db)
}

fn workspace(bytes: &[u8]) -> Option<String> {
    let start = bytes.windows(8).position(|w| w == b"file:///")?;
    let raw = &bytes[start..];
    let end = raw
        .iter()
        .position(|b| !b.is_ascii_graphic() || *b == b'"')
        .unwrap_or(raw.len());
    let uri = Url::parse(std::str::from_utf8(&raw[..end]).ok()?).ok()?;
    uri.to_file_path().ok()?.into_os_string().into_string().ok()
}

pub(super) fn antigravity(paths: &Paths) -> Result<Vec<Record>> {
    let mut result = Vec::new();
    for path in files_in(&paths.data.join("conversations"), false)? {
        check_active()?;
        if path.extension().is_none_or(|ext| ext != "db") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let Ok(target) = Target::database(&path) else {
            continue;
        };
        let mut row = Session {
            id: stem.into(),
            ..Default::default()
        };
        if let Ok(db) = open(&path, &target, false) {
            if let Ok(id) = db.query_row(
                "SELECT CAST(cascade_id AS TEXT) FROM trajectory_meta LIMIT 1",
                [],
                |r| r.get::<_, String>(0),
            ) && !id.is_empty()
            {
                row.id = id;
            }
            if let Ok(blob)=db.query_row("SELECT substr(CAST(data AS BLOB),1,1048576) FROM trajectory_metadata_blob WHERE id='main' LIMIT 1",[],|r|r.get::<_,Vec<u8>>(0)){
                row.work_dir=workspace(&blob).unwrap_or_default();
            }
        }
        if let Ok(time) = path.symlink_metadata().and_then(|m| m.modified()) {
            row.updated_at = iso(time.into());
        }
        row.title = row.id.clone();
        result.push(Record {
            row,
            source: Some(target),
        });
    }
    Ok(result)
}

pub(super) fn copilot(paths: &Paths) -> Result<Vec<Record>> {
    let path = paths.data.join("session-store.db");
    let target = match Target::database(&path) {
        Err(e) if e.code == "missing" => return Ok(Vec::new()),
        other => other?,
    };
    let db = open(&path, &target, false)?;
    let mut query=db.prepare("SELECT CAST(s.id AS TEXT),s.cwd,s.summary,CAST(s.updated_at AS TEXT),
        (SELECT user_message FROM turns t WHERE t.session_id=s.id ORDER BY t.turn_index ASC LIMIT 1),
        (SELECT user_message FROM turns t WHERE t.session_id=s.id ORDER BY t.turn_index DESC LIMIT 1)
        FROM sessions s ORDER BY s.updated_at DESC").map_err(db_error)?;
    let mut rows = query.query([]).map_err(db_error)?;
    let mut out = Vec::new();
    while let Some(r) = rows.next().map_err(db_error)? {
        check_active()?;
        let Ok(id) = r.get::<_, String>(0) else {
            continue;
        };
        let value = |index: usize| r.get::<_, String>(index).unwrap_or_default();
        let summary = value(2);
        let first = value(4);
        let title = if !summary.is_empty() {
            &summary
        } else if !first.is_empty() {
            &first
        } else {
            &id
        };
        let row = Session {
            title: clip(title, 80),
            id,
            work_dir: value(1),
            updated_at: value(3),
            last_prompt: clip(&value(5), 120),
        };
        out.push(Record {
            row,
            source: Some(target.clone()),
        });
    }
    target.matches()?;
    Ok(out)
}

// An error means the SQL transaction never committed. After commit, cleanup
// failure is a distinct outcome and must not turn a deleted session into a retry.
pub(super) enum Removal {
    Complete,
    CleanupFailed,
}
pub(super) fn delete_copilot(paths: &Paths, id: &str, target: &Target) -> Result<Removal> {
    delete_with(paths, id, target, |folder| {
        folder.remove(Client::CopilotCli)
    })
}
fn delete_with(
    paths: &Paths,
    id: &str,
    target: &Target,
    cleanup: impl FnOnce(Target) -> Result<()>,
) -> Result<Removal> {
    let state = Target::folder(paths.data.join("session-state").join(id))?;
    let mut db = open(&paths.data.join("session-store.db"), target, true)?;
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(db_error)?;
    for table in [
        "turns",
        "checkpoints",
        "session_files",
        "session_refs",
        "forge_trajectory_events",
    ] {
        check_active()?;
        // Only absent optional tables are harmless. Roll back on a broken schema,
        // a busy database, or any failed deletion of dependent rows.
        let present = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1)",
                [table],
                |r| r.get::<_, bool>(0),
            )
            .map_err(db_error)?;
        if present {
            tx.execute(
                &format!("DELETE FROM {table} WHERE session_id=?1 COLLATE BINARY"),
                [id],
            )
            .map_err(db_error)?;
        }
    }
    if tx
        .execute("DELETE FROM sessions WHERE id=?1 COLLATE BINARY", [id])
        .map_err(db_error)?
        != 1
    {
        return Err(invalid());
    }
    target.matches()?;
    check_active()?;
    tx.commit().map_err(db_error)?;
    if let Some(folder) = state
        && cleanup(folder).is_err()
    {
        return Ok(Removal::CleanupFailed);
    }
    Ok(Removal::Complete)
}

#[test]
fn committed_delete_cannot_be_retried_when_directory_cleanup_fails() -> Result<()> {
    let home = tempfile::tempdir()?;
    let paths = Paths::fixture(Client::CopilotCli, home.path().canonicalize()?)?;
    let state = paths.data.join("session-state/Case");
    std::fs::create_dir_all(&state)?;
    let file = paths.data.join("session-store.db");
    Connection::open(&file).unwrap().execute_batch("CREATE TABLE sessions(id TEXT PRIMARY KEY); INSERT INTO sessions VALUES('Case'), ('case');").unwrap();
    let target = Target::database(&file)?;
    if state.with_file_name("case").exists() {
        assert!(delete_copilot(&paths, "case", &target).is_err());
    }
    let receipt = delete_with(&paths, "Case", &target, |_| Err(invalid()))?;
    assert!(matches!(receipt, Removal::CleanupFailed));
    assert!(state.is_dir());
    let left: String = Connection::open(&file)
        .unwrap()
        .query_row("select group_concat(id) from sessions", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(left, "case");
    Ok(())
}
