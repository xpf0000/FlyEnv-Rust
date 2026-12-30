use super::*;
use std::os::unix::fs::{PermissionsExt, symlink};

fn history(data: &Path) -> String {
    let mut log = session(data, "29.1");
    let close = log.split_off(log.rfind("I20261026").unwrap());
    for name in ["log", "snapshot", "meta"] {
        log.push_str(&format!(
            "W20261026 12:45:12.000006 456 storage.h:90] Removed 1 spaces from \x60{}'\n",
            data.join("state").join(name).display()
        ));
    }
    let target = data.parent().unwrap().join("olddata/state/meta");
    log.push_str(&format!("I20261026 12:45:12.000007 456 raft_meta.cpp:521] Loaded single stable meta, path {} term 4 votedfor 0.0.0.0:0:0 time: 16\n",target.display()));
    log + &close
}

fn pair() -> Result<(tempfile::TempDir, PathBuf, PathBuf, PathBuf)> {
    let (temp, root, old) = fixture()?;
    let data = root.join("old data");
    let side = root.join("olddata");
    fs::rename(old, &data)?;
    fs::create_dir(&side)?;
    fs::rename(data.join("state"), side.join("state"))?;
    fs::write(root.join("log/typesense.log"), history(&data))?;
    Ok((temp, root, data, side))
}

#[test]
fn only_one_complete_session_may_bind_the_raft_worker_to_the_configured_stores() -> Result<()> {
    let data = Path::new("/engine/old data");
    let valid = history(data);
    let last = |s: &str| last_writer(Cursor::new(s), data);
    assert_eq!(last(&valid)?.as_deref(), Some("29.1"));
    for broken in [
        session(data, "29.1"),
        valid.replace("storage.h:90", "other.h:90"),
        valid.replace("W20261026", "I20261026"),
        valid.replace("Removed 1 spaces", "Removed 2 spaces"),
        valid.replace("456 storage", "123 storage"),
        valid.replace("456 store", "321 store"),
        valid.replace("456 raft", "987 raft"),
        valid.replace("snapshot", "meta"),
        valid.replace("olddata/state/meta", "olddata/state/meta-other"),
        valid.replace("old data/state/log", "old data/state/fake"),
        valid.replace("Loaded single stable meta", "Could not load"),
        valid.replace(" term 4", " term -1"),
        valid.replace("Bye.", "exit"),
    ] {
        assert!(last(&(valid.clone() + &broken))?.is_none());
    }
    Ok(())
}

#[test]
fn require_unique_private_state_on_both_first_and_marked_runs() -> Result<()> {
    for case in [
        "multiple",
        "duplicate",
        "link",
        "hard-link",
        "other-index",
        "marker",
        "permissions",
        "no-state",
    ] {
        let (_temp, root, data, side) = pair()?;
        let before = Existing::verify(&root, &data, "29.1")?;
        let backup = root.join("away");
        let file = side.join("state/meta/raft_meta");
        match case {
            "multiple" => fs::create_dir(root.join("o lddata"))?,
            "duplicate" => fs::create_dir(data.join("state"))?,
            "link" => {
                fs::rename(&side, &backup)?;
                symlink(&backup, &side)?;
            }
            "hard-link" => fs::hard_link(&file, &backup)?,
            "other-index" => fs::create_dir(side.join("db"))?,
            "marker" => fs::write(side.join(".flyenv-release"), "29.1")?,
            "permissions" => fs::set_permissions(&side, fs::Permissions::from_mode(0o777))?,
            _ => fs::remove_dir_all(side.join("state"))?,
        }
        assert!(Existing::verify(&root, &data, "29.1").is_err(), "{case}");
        assert!(Stable::marked(&root, &data).is_err(), "{case}");
        assert!(before.record(&data, "29.1").is_err(), "{case}");
        assert!(!data.join(".flyenv-release").exists());
    }
    Ok(())
}

#[test]
fn clearing_the_log_preserves_the_release_but_does_not_unlock_replaced_state() -> Result<()> {
    let (_temp, root, data, side) = pair()?;
    let index = Existing::verify(&root, &data, "29.1")?;
    index.record(&data, "29.1")?;
    assert_eq!(fs::read_to_string(data.join(".flyenv-release"))?, "29.1\n");
    assert!(!side.join(".flyenv-release").exists());
    fs::write(root.join("log/typesense.log"), "")?;
    let stable = Stable::marked(&root, &data)?;
    fs::rename(&side, root.join("moved"))?;
    fs::create_dir(&side)?;
    fs::rename(root.join("moved/state"), side.join("state"))?;
    assert!(stable.check(&data).is_err());
    Ok(())
}

#[test]
fn a_running_index_keeps_the_original_state_even_when_a_new_binding_would_pass() -> Result<()> {
    for target in ["custom", "state", "meta"] {
        let (_temp, root, data, side) = pair()?;
        let index = Existing::verify(&root, &data, "29.1")?;
        index.record(&data, "29.1")?;
        let active = Index::Legacy(index).binding().unwrap();
        let marked = Index::Split(Stable::marked(&root, &data)?.into())
            .binding()
            .unwrap();
        let old = root.join("away");
        let state = side.join("state");
        match target {
            "custom" => {
                fs::rename(&side, &old)?;
                fs::create_dir(&side)?;
                fs::rename(old.join("state"), &state)?;
            }
            "state" => {
                fs::rename(&state, &old)?;
                fs::create_dir(&state)?;
                for name in ["log", "meta", "snapshot"] {
                    fs::rename(old.join(name), state.join(name))?;
                }
            }
            _ => {
                let id = data.join("meta/IDENTITY");
                fs::rename(&id, &old)?;
                fs::write(id, fs::read(old)?)?;
            }
        }
        Stable::marked(&root, &data)?;
        assert!(active.check(&data).is_err(), "{target}");
        assert!(marked.check(&data).is_err(), "{target}");
    }
    Ok(())
}

#[test]
fn cannot_authorize_a_stripped_ancestor_or_reserved_name() {
    for name in [
        "a b/index",
        " .",
        ". .",
        "  ",
        "h ome",
        "L og",
        "run time",
        ".flyenv- release",
    ] {
        assert!(
            sibling(&Path::new("/server/typesense").join(name)).is_err(),
            "{name}"
        );
    }
}
