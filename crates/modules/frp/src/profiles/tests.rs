use super::*;
use tempfile::tempdir;

#[test]
fn legacy_state_active_removal_and_notes() -> Result<()> {
    let temp = tempdir()?;
    let root = temp.path();
    fs::write(root.join(DEFAULT), "# default profile")?;
    fs::write(root.join("office.toml"), "# office profile")?;
    fs::write(
        root.join(STATE),
        r#"{"active":"office.toml","notes":{"office.toml":"Office","frpc.toml":8,"gone.toml":"gone"}}"#,
    )?;
    let profiles = Profiles::new(root, false);
    assert_eq!(profiles.active()?, root.join("office.toml"));
    assert_eq!(profiles.get(None)?.note, "Office");
    assert!(profiles.remove("office.toml")?);
    assert_eq!(profiles.active()?, root.join(DEFAULT));
    assert_eq!(profiles.raw(None)?.content, "# default profile");
    assert!(!read(&root.join(STATE))?.contains("gone"));
    assert!(profiles.get(Some("office.toml")).is_err());
    Ok(())
}

#[test]
fn serialized_deletes_keep_one_and_failures_do_not_poison_the_queue() -> Result<()> {
    let temp = tempdir()?;
    let profiles = Profiles::new(temp.path(), false);
    profiles.create("office", "Work")?;
    let lock = std::sync::Mutex::new(());
    std::thread::scope(|scope| {
        let first = lock.lock().unwrap();
        let second = scope.spawn(|| {
            let _guard = lock.lock().unwrap();
            profiles.remove("office.toml")
        });
        assert!(profiles.remove(DEFAULT).unwrap());
        drop(first);
        assert_eq!(second.join().unwrap().unwrap_err().code, "lastProfile");
    });
    assert_eq!(profiles.get(None)?.name, "office.toml");
    for bad in [
        "../outside",
        "COM1",
        "aux.test",
        "a/b",
        "",
        ".toml",
        "Office.TOML",
    ] {
        assert!(profiles.create(bad, "").is_err(), "{bad}");
    }
    profiles.create(" test ", "")?;
    assert_eq!(profiles.list()?.len(), 2);
    Ok(())
}

#[test]
fn bad_state_cannot_trigger_creation_or_overwrite() -> Result<()> {
    let temp = tempdir()?;
    let profiles = Profiles::new(temp.path(), false);
    for raw in ["not json", "[]", "null", "false"] {
        fs::write(temp.path().join(STATE), raw)?;
        assert!(matches!(
            profiles.list(),
            Err(Error {
                code: "invalidProfileState",
                ..
            })
        ));
        assert!(!temp.path().join(DEFAULT).exists());
        assert_eq!(read(&temp.path().join(STATE))?, raw);
    }
    Ok(())
}

#[test]
fn notes_raw_conflict_locale_and_stale_proxy_target() -> Result<()> {
    let temp = tempdir()?;
    let profiles = Profiles::new(temp.path(), false);
    let original = profiles.raw(None)?;
    assert!(original.content.contains("Use the same auth.token"));
    assert_eq!(
        original.content.parse::<toml::Table>().unwrap()["auth"]["token"].as_str(),
        Some("")
    );
    let zh = Profiles::new(temp.path(), true);
    zh.create("b.TOML", "  Work ")?;
    let raw = zh.raw(Some("b.TOML"))?;
    assert!(raw.content.contains("必须与 frps"));
    assert_eq!(zh.get(Some("b.TOML"))?.note, "Work");
    zh.set_note("b.TOML", " ")?;
    assert_eq!(zh.get(Some("b.TOML"))?.note, "");
    assert!(!zh.save_raw("b.TOML", &raw.content, "# changed")?);
    assert_eq!(
        zh.save_raw("b.TOML", &raw.content, "# clash")
            .unwrap_err()
            .code,
        "conflict"
    );
    assert_eq!(
        zh.save_raw("b.TOML", "# changed", " ").unwrap_err().code,
        "emptyConfig"
    );
    assert!(zh.activate("b.TOML")?);
    assert!(!zh.activate("b.TOML")?);
    assert_eq!(
        zh.change_proxy(DEFAULT, Some("x"), None).unwrap_err().code,
        "profileChanged"
    );
    assert_eq!(profiles.raw(Some(DEFAULT))?.content, original.content);
    Ok(())
}

#[test]
fn restores_state_on_unlink_failure_and_distinguishes_failed_rollback() -> Result<()> {
    let temp = tempdir()?;
    let profiles = Profiles::new(temp.path(), false);
    profiles.create("office", "Work")?;
    profiles.activate("office.toml")?;
    let failure = profiles.remove_with("office.toml", |_| Err(Error::new("permission", "denied")));
    assert_eq!(failure.unwrap_err().code, "permission");
    assert_eq!(profiles.get(None)?.note, "Work");
    let failure = profiles.remove_with("office.toml", |_| {
        let path = temp.path().join(STATE);
        fs::remove_file(&path)?;
        fs::create_dir(path)?;
        Err(Error::new("permission", "denied"))
    });
    assert_eq!(failure.unwrap_err().code, "deleteFailed");
    assert!(temp.path().join("office.toml").is_file());
    Ok(())
}

#[cfg(unix)]
#[test]
fn private_atomic_files_reject_links() -> Result<()> {
    use std::os::unix::fs::{MetadataExt, symlink};
    let temp = tempdir()?;
    let outside = tempdir()?;
    let path = temp.path().join(DEFAULT);
    let other = outside.path().join(DEFAULT);
    fs::write(&other, "private")?;
    for link in [false, true] {
        if link {
            symlink(&other, &path)?;
        } else {
            fs::hard_link(&other, &path)?;
        }
        assert!(Profiles::new(temp.path(), false).active().is_err());
        assert!(read(&path).is_err());
        assert!(write(&path, "bad", false).is_err());
        assert_eq!(fs::read_to_string(&other)?, "private");
        fs::remove_file(&path)?;
    }
    write(&path, "v1", true)?;
    assert!(write(&path, "bad", true).is_err());
    let before = path.metadata()?;
    write(&path, "v2", false)?;
    let after = path.metadata()?;
    assert_ne!(before.ino(), after.ino());
    assert_eq!(after.mode() & 0o777, 0o600);
    assert_eq!(fs::read_dir(temp.path())?.count(), 1);
    Ok(())
}
