use super::*;
use std::io::Cursor;

fn session(data: &Path, release: &str) -> String {
    let path = data.display();
    format!(
        "I20261026 12:45:12.000001 123 typesense_server_utils.cpp:362] Starting Typesense {release}\n\
         I20261026 12:45:12.000002 123 store.cpp:39] Initializing DB by opening state dir: {path}/db\n\
         I20261026 12:45:12.000003 123 store.cpp:39] Initializing DB by opening state dir: {path}/meta\n\
         I20261026 12:45:12.000004 123 http_server.cpp:180] Typesense has started listening on port 8108\n\
         I20261026 12:45:12.000005 456 store.cpp:39] Initializing DB by opening state dir: {path}/db\n\
         I20261026 12:45:13.000000 123 typesense_server_utils.cpp:640] Bye.\n"
    )
}

#[test]
fn only_the_last_complete_boot_for_these_stores_is_evidence() -> Result<()> {
    let data = Path::new("/server/typesense/index");
    let last = |s: &str| last_writer(Cursor::new(s), data);
    let first = session(data, "29.1");
    let current = session(data, "30.2");
    assert_eq!(last(&first)?.as_deref(), Some("29.1"));
    assert_eq!(last(&(first.clone() + &current))?.as_deref(), Some("30.2"));
    for tail in [
        session(Path::new("/other"), "30.2"),
        current.replace("/meta", "/wrong"),
        current.split_once('\n').unwrap().1.replace("123 ", "777 "),
        current.lines().nth(3).unwrap().replace("123 ", "777 ") + "\n",
        current.lines().last().unwrap().replace("123 ", "777 ") + "\n",
        current.replace("123 store", "234 store"),
        current.replace("123 http", "345 http"),
        current.replace("8108", "0"),
        current.replace("Bye.", "Exiting..."),
        current.trim_end().to_string(),
        current.split_once("123 store").unwrap().0.to_string(),
        "x".repeat(100_000) + "\n",
    ] {
        assert!(last(&(first.clone() + &tail))?.is_none());
    }
    assert!(last(&current.replace("I20261026", "INFO"))?.is_none());
    assert!(last(&current.replace("123 ", "0 "))?.is_none());
    assert!(last(&current.replace("typesense_server_utils.cpp", "other.cpp"))?.is_none());
    Ok(())
}

fn fixture() -> Result<(tempfile::TempDir, PathBuf, PathBuf)> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let data = root.join("data");
    for name in ["log", "meta", "snapshot"] {
        fs::create_dir_all(data.join("state").join(name))?;
    }
    for name in ["meta/raft_meta", "log/log_meta"] {
        fs::write(data.join("state").join(name), "state")?;
    }
    for store in ["meta", "db"] {
        let path = data.join(store);
        fs::create_dir_all(&path)?;
        fs::write(path.join("CURRENT"), "MANIFEST-000001\n")?;
        fs::write(path.join("MANIFEST-000001"), b"manifest")?;
        fs::write(path.join("IDENTITY"), "index")?;
    }
    fs::create_dir(root.join("log"))?;
    fs::write(root.join("log/typesense.log"), session(&data, "30.2"))?;
    Ok((temp, root, data))
}

#[test]
fn checking_old_stores_does_not_claim_them_or_trust_the_ui_selection() -> Result<()> {
    let (_temp, root, data) = fixture()?;
    let marker = data.join(flyenv_core::release_claim::MARKER);
    assert!(matches!(Existing::verify(&root, &data, "29.1"), Err(e) if e.code == "dataVersion"));
    let index = Existing::verify(&root, &data, "30.2")?;
    assert!(!marker.exists());
    fs::rename(root.join("log/typesense.log"), root.join("log/startup.log"))?;
    assert!(Existing::verify(&root, &data, "30.2").is_err());
    assert!(!marker.exists());
    fs::write(&marker, "29.1\n")?;
    assert!(index.record(&data, "30.2").is_err());
    assert_eq!(fs::read_to_string(&marker)?, "29.1\n");
    Ok(())
}

#[test]
fn release_cannot_be_published_to_a_replaced_store_or_directory() -> Result<()> {
    let (_temp, root, data) = fixture()?;
    let marker = data.join(flyenv_core::release_claim::MARKER);
    let index = Existing::verify(&root, &data, "30.2")?;
    fs::rename(data.join("meta/IDENTITY"), data.join("original"))?;
    fs::write(data.join("meta/IDENTITY"), "index")?;
    assert!(index.record(&data, "30.2").is_err());
    assert!(!marker.exists());
    fs::rename(data.join("original"), data.join("meta/IDENTITY"))?;
    fs::rename(&data, root.join("original"))?;
    fs::create_dir_all(data.join("meta"))?;
    fs::rename(
        root.join("original/meta/IDENTITY"),
        data.join("meta/IDENTITY"),
    )?;
    assert!(index.record(&data, "30.2").is_err());
    assert!(!marker.exists());
    Ok(())
}

#[test]
fn a_linked_log_or_table_does_not_prove_a_private_index() -> Result<()> {
    let (_temp, root, data) = fixture()?;
    fs::hard_link(root.join("log/typesense.log"), root.join("log-copy"))?;
    assert!(Existing::verify(&root, &data, "30.2").is_err());
    fs::remove_file(root.join("log-copy"))?;
    fs::hard_link(data.join("db/CURRENT"), root.join("file"))?;
    assert!(Existing::verify(&root, &data, "30.2").is_err());
    assert!(super::super::private_index_tree(&data).is_err());
    Ok(())
}

#[test]
fn both_rocksdb_manifests_must_resolve_to_private_nonempty_files() -> Result<()> {
    for store in ["db", "meta"] {
        let (_temp, root, data) = fixture()?;
        let dir = data.join(store);
        let manifest = dir.join("MANIFEST-000001");
        let valid = || Existing::verify(&root, &data, "30.2").is_ok();
        assert!(valid());
        File::options()
            .append(true)
            .open(&manifest)?
            .write_all(b"final edit")?;
        assert!(valid(), "the last manifest flush can postdate Bye");
        fs::hard_link(&manifest, root.join("external"))?;
        assert!(!valid());
        fs::remove_file(root.join("external"))?;
        fs::remove_file(&manifest)?;
        assert!(!valid());
        fs::write(&manifest, "")?;
        assert!(!valid());
        fs::write(&manifest, "manifest")?;
        for name in [
            "",
            "MANIFEST-\n",
            "../db/MANIFEST-000001\n",
            "IDENTITY\n",
            "MANIFEST-000001",
            "MANIFEST-000001\nMANIFEST-000001\n",
        ] {
            fs::write(dir.join("CURRENT"), name)?;
            assert!(!valid());
        }
        assert!(!data.join(".flyenv-release").exists());
    }
    Ok(())
}

#[test]
fn launch_rechecks_both_stores_but_allows_the_engine_to_regenerate_db() -> Result<()> {
    let (_temp, root, data) = fixture()?;
    let index = Existing::verify(&root, &data, "30.2")?;
    index.before_launch(&data)?;
    fs::rename(data.join("db"), root.join("old-db"))?;
    fs::create_dir(data.join("db"))?;
    fs::write(data.join("db/IDENTITY"), "index")?;
    assert!(index.before_launch(&data).is_err());
    assert!(Existing::verify(&root, &data, "30.2").is_err());
    // Both 29.1 and 30.2 actually rebuild db on launch. State must survive.
    fs::rename(data.join("state"), root.join("old-state"))?;
    fs::create_dir(data.join("state"))?;
    assert!(index.record(&data, "30.2").is_err());
    assert!(!data.join(".flyenv-release").exists());
    Ok(())
}

#[test]
fn a_cancelled_start_cannot_publish_a_legacy_release() -> Result<()> {
    let (_temp, root, data) = fixture()?;
    let index = Existing::verify(&root, &data, "30.2")?;
    let cancel = flyenv_platform::command::Cancellation::default();
    cancel.cancel();
    let result = cancel.run(|| index.record(&data, "30.2"));
    assert!(result.is_err());
    assert!(!data.join(".flyenv-release").exists());
    assert!(fs::read_dir(data)?.all(|e| {
        !e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".flyenv-")
    }));
    Ok(())
}

#[test]
fn a_writable_parent_or_store_cannot_vouch_for_a_log() -> Result<()> {
    for name in [
        "log",
        "data",
        "data/meta",
        "data/db/IDENTITY",
        "log/typesense.log",
    ] {
        let (_temp, root, data) = fixture()?;
        fs::set_permissions(root.join(name), fs::Permissions::from_mode(0o777))?;
        assert!(Existing::verify(&root, &data, "30.2").is_err());
    }
    Ok(())
}

#[test]
#[ignore = "read-only verification of a supplied original Typesense server tree"]
fn installed_legacy_index_evidence() -> Result<()> {
    let data = PathBuf::from(std::env::var_os("FLYENV_TEST_TYPESENSE_LEGACY_DATA").unwrap())
        .canonicalize()?;
    let root = data.parent().unwrap();
    let version = std::env::var("FLYENV_TEST_TYPESENSE_LEGACY_VERSION").unwrap();
    let marker = data.join(flyenv_core::release_claim::MARKER);
    assert!(!marker.try_exists()?);
    super::super::private_index_tree(&data)?;
    Existing::verify(root, &data, &version)?.before_launch(&data)?;
    assert!(!marker.try_exists()?);
    Ok(())
}

#[test]
fn an_empty_or_damaged_raft_state_must_not_rebuild_a_live_database() -> Result<()> {
    for name in [
        "log/log_meta",
        "meta/raft_meta",
        "snapshot",
        "log",
        "meta",
        "",
    ] {
        let (_temp, root, data) = fixture()?;
        let path = data.join("state").join(name);
        if path.is_file() {
            fs::write(&path, "")?;
        } else {
            fs::remove_dir_all(&path)?;
            if name.is_empty() {
                fs::create_dir(&path)?;
            }
        }
        assert!(Existing::verify(&root, &data, "30.2").is_err(), "{name}");
    }
    Ok(())
}

mod split;
