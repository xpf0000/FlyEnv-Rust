use super::*;
use std::{fs, os::unix::fs::symlink, path::PathBuf};
use tempfile::TempDir;

fn fixture() -> Result<(TempDir, PathBuf)> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path().canonicalize()?;
    let db = Connection::open(dir.join(STORE)).map_err(sql_error)?;
    db.execute_batch(
        "PRAGMA journal_mode=DELETE;
        CREATE TABLE user(id TEXT,email TEXT,firstName TEXT,lastName TEXT,
                          roleSlug TEXT,disabled INTEGER,password TEXT);
        INSERT INTO user(id) VALUES('sample');",
    )
    .map_err(sql_error)?;
    fs::write(dir.join(LEGACY), "{}")?;
    Ok((temp, dir))
}

#[test]
fn exclusive_transaction_stops_reset_while_another_connection_reads() -> Result<()> {
    let (_temp, dir) = fixture()?;
    let expected = target(&dir, "r1")?;
    let file = dir.join(STORE);
    let before = fs::read(&file)?;
    let reader =
        Connection::open_with_flags(&file, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(sql_error)?;
    reader
        .execute_batch("BEGIN; SELECT id FROM user;")
        .map_err(sql_error)?;
    assert_eq!(remove(&dir, "r1", &expected).unwrap_err().code, "busy");
    assert!(before == fs::read(&file)?);
    assert!(dir.join(LEGACY).exists());
    reader.execute_batch("ROLLBACK").map_err(sql_error)?;
    drop(reader);
    assert!(remove(&dir, "r1", &expected)?);
    assert!(!file.exists() && !dir.join(LEGACY).exists());
    Ok(())
}

#[test]
fn idle_open_handle_is_busy_even_without_a_sqlite_transaction() -> Result<()> {
    let (_temp, dir) = fixture()?;
    let expected = target(&dir, "rev")?;
    for name in [STORE, LEGACY] {
        let handle = fs::File::open(dir.join(name))?;
        assert_eq!(remove(&dir, "rev", &expected).unwrap_err().code, "busy");
        assert!(dir.join(STORE).exists() && dir.join(LEGACY).exists());
        drop(handle);
    }
    Ok(())
}

#[test]
fn confirmation_is_bound_to_directory_files_and_configuration() -> Result<()> {
    let (_temp, dir) = fixture()?;
    let (_other, other) = fixture()?;
    let expected = target(&dir, "v1")?;
    assert_eq!(
        remove(&other, "v1", &expected).unwrap_err().code,
        "conflict"
    );
    assert_eq!(remove(&dir, "v2", &expected).unwrap_err().code, "conflict");
    for name in [STORE, LEGACY] {
        let expected = target(&dir, "v1")?;
        let path = dir.join(name);
        let previous = dir.join(format!("{name}.saved"));
        fs::rename(&path, &previous)?;
        fs::copy(&previous, &path)?;
        assert_eq!(remove(&dir, "v1", &expected).unwrap_err().code, "conflict");
        assert!(dir.join(STORE).exists() && dir.join(LEGACY).exists());
    }
    fs::remove_file(dir.join(LEGACY))?;
    let expected = target(&dir, "v1")?;
    fs::write(dir.join(LEGACY), "late")?;
    assert_eq!(remove(&dir, "v1", &expected).unwrap_err().code, "conflict");
    assert_eq!(fs::read_to_string(dir.join(LEGACY))?, "late");
    assert!(dir.join(STORE).exists());
    Ok(())
}

#[test]
fn sidecars_and_aliases_are_never_reset_targets() -> Result<()> {
    let (_temp, dir) = fixture()?;
    let expected = target(&dir, "v1")?;
    for suffix in ["-wal", "-journal", "-shm"] {
        let path = dir.join(format!("{STORE}{suffix}"));
        fs::write(&path, "marker")?;
        assert_eq!(remove(&dir, "v1", &expected).unwrap_err().code, "busy");
        assert_eq!(fs::read_to_string(&path)?, "marker");
        fs::remove_file(path)?;
    }
    let alias = dir.join("alias");
    symlink(&dir, &alias)?;
    assert!(target(&alias, "v1").is_err());
    let journal = dir.join("database.sqlite-wal");
    symlink(dir.join("missing"), &journal)?;
    assert_eq!(remove(&dir, "v1", &expected).unwrap_err().code, "busy");
    fs::remove_file(journal)?;
    let other = dir.join("other");
    fs::hard_link(dir.join(STORE), &other)?;
    assert!(target(&dir, "v1").is_err());
    fs::remove_file(other)?;
    fs::remove_file(dir.join(LEGACY))?;
    symlink(dir.join(STORE), dir.join(LEGACY))?;
    assert!(target(&dir, "v1").is_err());
    assert!(dir.join(STORE).is_file());
    Ok(())
}

#[test]
fn missing_store_stays_absent_and_unrelated_database_is_refused() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let dir = tmp.path().canonicalize()?;
    let absent = dir.join("missing");
    assert!(remove(&absent, "v", &target(&absent, "v")?)?);
    assert!(!absent.exists());
    fs::write(dir.join(LEGACY), "{}")?;
    let expected = target(&dir, "v")?;
    assert!(remove(&dir, "v", &expected)?);
    assert!(!dir.join(STORE).exists() && !dir.join(LEGACY).exists());
    let db = Connection::open(dir.join(STORE)).map_err(sql_error)?;
    db.execute_batch("CREATE TABLE data(n INTEGER)")
        .map_err(sql_error)?;
    drop(db);
    assert!(target(&dir, "v").is_err());
    assert!(dir.join(STORE).exists());
    Ok(())
}

#[test]
fn reset_cleanly_closed_wal_database() -> Result<()> {
    let (_temp, dir) = fixture()?;
    let db = Connection::open(dir.join(STORE)).map_err(sql_error)?;
    db.execute_batch("PRAGMA journal_mode=WAL; INSERT INTO user(id) VALUES('wal');")
        .map_err(sql_error)?;
    drop(db);
    check_journals(&dir, false)?;
    let expected = target(&dir, "rev")?;
    assert!(remove(&dir, "rev", &expected)?);
    check_journals(&dir, false)?;
    assert!(!dir.join(STORE).exists());
    Ok(())
}

#[test]
fn stopped_wal_pair_is_bound_to_confirmation_and_external_connections_block_reset() -> Result<()> {
    let (_temp, dir) = fixture()?;
    let db = Connection::open(dir.join(STORE)).map_err(sql_error)?;
    db.execute_batch("PRAGMA journal_mode=WAL; INSERT INTO user(id) VALUES('pending');")
        .map_err(sql_error)?;
    assert_eq!(target(&dir, "rev").unwrap_err().code, "busy");
    let (_other, saved) = fixture()?;
    for file in [STORE, "database.sqlite-wal", "database.sqlite-shm"] {
        fs::copy(dir.join(file), saved.join(file))?;
    }
    drop(db);
    let expected = target(&saved, "rev")?;
    let wal = saved.join("database.sqlite-wal");
    let handle = fs::File::open(&wal)?;
    assert_eq!(remove(&saved, "rev", &expected).unwrap_err().code, "busy");
    drop(handle);
    let bytes = fs::read(&wal)?;
    fs::rename(&wal, saved.join("previous"))?;
    fs::write(&wal, &bytes)?;
    assert_eq!(
        remove(&saved, "rev", &expected).unwrap_err().code,
        "conflict"
    );
    assert_eq!(fs::read(&wal)?, bytes);
    assert!(remove(&saved, "rev", &target(&saved, "rev")?)?);
    check_journals(&saved, false)?;
    Ok(())
}
