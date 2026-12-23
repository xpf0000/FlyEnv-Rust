use super::*;
use std::os::unix::fs::symlink;
use tempfile::TempDir;

fn fixture() -> Result<(TempDir, std::path::PathBuf, Connection)> {
    let tmp = tempfile::tempdir()?;
    let dir = tmp.path().canonicalize()?;
    let db = Connection::open(dir.join(DATABASE)).map_err(database_error)?;
    db.execute_batch(
        "CREATE TABLE user(
        id TEXT PRIMARY KEY,email TEXT,firstName TEXT,lastName TEXT,password TEXT,
        roleSlug TEXT,disabled INTEGER,createdAt TEXT,updatedAt TEXT);
        INSERT INTO user(id,email,password,roleSlug,disabled)
        VALUES ('one','one@example.invalid','fixture-only','global:owner',0),
               ('two','two@example.invalid',NULL,'global:member',1),
               ('three','three@example.invalid','','global:admin',0);",
    )
    .map_err(database_error)?;
    Ok((tmp, dir, db))
}

#[cfg(test)]
fn change(rev: &str, action: &str, id: &str) -> Change {
    serde_json::from_value(serde_json::json!({"action":action,"revision":rev,"id":id})).unwrap()
}

#[test]
fn listing_returns_only_display_fields_and_handles_null_values() -> Result<()> {
    let (_tmp, dir, _db) = fixture()?;
    let snapshot = list(&dir)?;
    assert_eq!(snapshot.rows.len(), 3);
    let rows = serde_json::to_value(snapshot.rows).unwrap();
    assert!(!rows.to_string().contains("fixture-only"));
    assert!(
        rows.as_array()
            .unwrap()
            .iter()
            .all(|r| r.get("password").is_none())
    );
    assert_eq!(
        rows[1],
        serde_json::json!({
            "id":"two","email":"two@example.invalid","firstName":"","lastName":"",
            "roleSlug":"global:member","disabled":true,"isPending":true
        })
    );
    assert_eq!(rows[0]["isPending"], false);
    assert_eq!(rows[2]["isPending"], true);
    Ok(())
}

#[test]
fn missing_database_never_creates_any_file_and_replacement_invalidates_snapshot() -> Result<()> {
    let (_tmp, dir, db) = fixture()?;
    let rev = list(&dir)?.revision;
    let stale = || change(&rev, "delete", "two");
    drop(db);
    let file = dir.join(DATABASE);
    fs::rename(&file, dir.join("previous"))?;
    assert!(list(&dir)?.rows.is_empty());
    assert!(list(&dir.join("absent"))?.rows.is_empty());
    assert!(mutate(&dir, stale(), None).is_err());
    assert!(!file.exists());
    fs::copy(dir.join("previous"), &file)?;
    assert_eq!(mutate(&dir, stale(), None).unwrap_err().code, "conflict");
    let (_other, other_dir, _db) = fixture()?;
    assert!(mutate(&other_dir, stale(), None).is_err());
    assert_eq!(list(&other_dir)?.rows.len(), 3);
    assert_eq!(list(&dir)?.rows.len(), 3);
    Ok(())
}

#[test]
fn database_directory_and_journal_links_are_refused() -> Result<()> {
    let (_tmp, dir, db) = fixture()?;
    drop(db);
    let revision = list(&dir)?.revision;
    let attempt = || mutate(&dir, change(&revision, "delete", "two"), None);
    let alias = dir.join("alias");
    symlink(&dir, &alias)?;
    assert!(list(&alias).is_err());
    let file = dir.join(DATABASE);
    let journal = dir.join("database.sqlite-wal");
    symlink(&file, &journal)?;
    assert!(attempt().is_err());
    fs::remove_file(&journal)?;
    fs::hard_link(&file, dir.join("copy"))?;
    assert!(attempt().is_err());
    fs::remove_file(dir.join("copy"))?;
    fs::rename(&file, dir.join("original"))?;
    symlink(dir.join("original"), &file)?;
    assert!(attempt().is_err());
    assert!(list(&dir).is_err());
    Ok(())
}

#[test]
fn mutations_recheck_owner_and_disappeared_rows_in_transaction() -> Result<()> {
    let (_tmp, dir, db) = fixture()?;
    let rev = list(&dir)?.revision;
    db.execute("UPDATE user SET roleSlug='global:owner' WHERE id='two'", [])
        .map_err(database_error)?;
    for action in ["role", "disabled", "delete"] {
        let mut request = change(&rev, action, "two");
        request.role_slug = MEMBER.into();
        assert!(mutate(&dir, request, None).is_err());
    }
    let mut request = change(&rev, "role", "three");
    request.role_slug = OWNER.into();
    assert!(mutate(&dir, request, None).is_err());
    let mut rename = change(&rev, "name", "one");
    rename.first_name = "Taylor's".into();
    assert!(mutate(&dir, rename, None)?);
    let mut role = change(&rev, "role", "three");
    role.role_slug = MEMBER.into();
    assert!(mutate(&dir, role, None)?);
    let mut disable = change(&rev, "disabled", "three");
    disable.disabled = true;
    assert!(mutate(&dir, disable, None)?);
    let rows = list(&dir)?.rows;
    assert_eq!(rows[0].first_name, "Taylor's");
    assert!(rows[1].disabled && rows[1].role_slug == OWNER);
    assert!(rows[2].disabled && rows[2].role_slug == MEMBER);
    assert!(mutate(&dir, change(&rev, "delete", "three"), None)?);
    assert!(mutate(&dir, change(&rev, "name", "three"), None).is_err());
    assert_eq!(list(&dir)?.rows.len(), 2);
    Ok(())
}

#[test]
fn create_and_reset_use_compatible_hashes_and_owner_email_is_checked() -> Result<()> {
    let (_tmp, dir, db) = fixture()?;
    let rev = list(&dir)?.revision;
    let secret = Uuid::new_v4().to_string();
    let create = || {
        let mut req = change(&rev, "create", "");
        req.email = "new@example.invalid".into();
        req.password = secret.clone();
        req
    };
    assert!(mutate(&dir, create(), None)?);
    assert_eq!(mutate(&dir, create(), None).unwrap_err().code, "duplicate");
    let created = list(&dir)?
        .rows
        .into_iter()
        .find(|r| r.email == "new@example.invalid")
        .unwrap();
    assert!(Uuid::parse_str(&created.id).is_ok());
    assert!(!created.disabled && !created.is_pending && created.role_slug == MEMBER);
    let timestamp: String = db
        .query_row(
            "SELECT createdAt FROM user WHERE id=?1 AND createdAt=updatedAt",
            [&created.id],
            |r| r.get(0),
        )
        .map_err(database_error)?;
    assert!(chrono::NaiveDateTime::parse_from_str(&timestamp, "%Y-%m-%d %H:%M:%S%.3f").is_ok());
    let verified = |id: &str| -> Result<bool> {
        let hash: String = db
            .query_row("SELECT password FROM user WHERE id=?1", [id], |r| r.get(0))
            .map_err(database_error)?;
        Ok(hash.split('$').nth(2) == Some("10")
            && bcrypt::verify(secret.as_bytes(), &hash).unwrap_or(false))
    };
    assert!(verified(&created.id)?);
    assert!(mutate(&dir, change(&rev, "password", "two"), None).is_err());
    let mut reset = change(&rev, "password", "two");
    reset.password = secret.clone();
    assert!(mutate(&dir, reset, None)?);
    assert!(verified("two")?);
    let owner = || {
        let mut request = change(&rev, "ownerPassword", "");
        request.password = secret.clone();
        request
    };
    assert!(mutate(&dir, owner(), None).is_err());
    assert!(mutate(&dir, owner(), Some("three@example.invalid")).is_err());
    assert!(mutate(&dir, owner(), Some("one@example.invalid"))?);
    assert!(verified("one")?);
    assert!(!verified("three")?);
    Ok(())
}

#[test]
fn ambiguous_write_rolls_back_and_trigger_details_stay_private() -> Result<()> {
    let (_tmp, dir, db) = fixture()?;
    let rev = list(&dir)?.revision;
    db.execute_batch(
        "CREATE TRIGGER reject_name BEFORE UPDATE ON user BEGIN
        SELECT RAISE(ABORT,'private-fixture');END;",
    )
    .map_err(database_error)?;
    let error = mutate(&dir, change(&rev, "name", "one"), None).unwrap_err();
    assert!(!error.message.contains("private-fixture"));
    db.execute_batch("DROP TRIGGER reject_name;
        INSERT INTO user(id,email,password,roleSlug) VALUES ('four','one@example.invalid','','global:owner')").map_err(database_error)?;
    let mut req = change(&rev, "ownerPassword", "");
    req.password = Uuid::new_v4().to_string();
    assert!(mutate(&dir, req, Some("one@example.invalid")).is_err());
    assert!(
        list(&dir)?
            .rows
            .iter()
            .find(|r| r.id == "four")
            .unwrap()
            .is_pending
    );
    Ok(())
}
