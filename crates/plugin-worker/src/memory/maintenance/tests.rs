use super::*;
use std::{
    fs::{self, File, Permissions},
    os::unix::fs::{MetadataExt, PermissionsExt, symlink},
    path::{Path, PathBuf},
};
use tempfile::TempDir;

struct Workspace {
    _tmp: TempDir,
    base: PathBuf,
    root: PathBuf,
    runner: Maintenance,
}
#[cfg(test)]
impl Workspace {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let root = base.join("memory");
        fs::create_dir(&root).unwrap();
        fs::write(root.join(OWNER), "host lease").unwrap();
        fs::create_dir_all(root.join("global/records")).unwrap();
        fs::create_dir_all(root.join("projects/empty")).unwrap();
        fs::write(root.join("global/records/example.json"), "original").unwrap();
        Self {
            _tmp: tmp,
            base,
            root,
            runner: Maintenance::default(),
        }
    }
    fn request(&self, method: &str, path: &Path) -> Value {
        self.runner.call(
            &self.root,
            method,
            &[json!(path), json!(Uuid::new_v4().to_string())],
        )
    }
    fn backup(&self) -> PathBuf {
        let result = self.request("backup", &self.base);
        assert_eq!(result["outcome"], "success", "{result}");
        assert_eq!(result["data"]["files"], 1);
        PathBuf::from(result["data"]["path"].as_str().unwrap())
    }
    fn marker(&self) -> PathBuf {
        self.root.join("global/records/example.json")
    }
    fn log(&self) -> PathBuf {
        self.base.join(".memory.memory-restore.json")
    }
}

#[test]
fn renamed_snapshot_and_safety_copy_restore_without_releasing_the_host_lock() {
    let env = Workspace::new();
    let lock = File::open(env.root.join(OWNER)).unwrap();
    lock.try_lock().unwrap();
    let inode = lock.metadata().unwrap().ino();
    let backup = env.backup();
    assert!(!backup.join("data").join(OWNER).exists());
    assert!(backup.join("data/projects/empty").is_dir());
    let moved = env.base.join("renamed");
    fs::rename(backup, &moved).unwrap();
    fs::write(env.marker(), "newer").unwrap();
    fs::write(env.root.join("retained"), "unrelated").unwrap();
    let result = env.request("restoreBackup", &moved);
    assert_eq!(result["outcome"], "success", "{result}");
    let saved = PathBuf::from(result["data"]["safetyBackupPath"].as_str().unwrap());
    assert_eq!(fs::read_to_string(env.marker()).unwrap(), "original");
    assert_eq!(
        fs::read_to_string(saved.join("data/retained")).unwrap(),
        "unrelated"
    );
    assert_eq!(env.request("restoreBackup", &saved)["outcome"], "success");
    assert_eq!(fs::read_to_string(env.marker()).unwrap(), "newer");
    assert_eq!(
        fs::read_to_string(env.root.join("retained")).unwrap(),
        "unrelated"
    );
    assert_eq!(fs::metadata(env.root.join(OWNER)).unwrap().ino(), inode);
    assert!(
        File::open(env.root.join(OWNER))
            .unwrap()
            .try_lock()
            .is_err()
    );
    assert!(!env.log().exists());
}

#[test]
fn tampering_links_unsafe_paths_and_oversized_files_are_rejected() {
    let env = Workspace::new();
    for path in [&env.root, &env.root.join("global")] {
        assert_eq!(
            env.request("backup", path)["error_code"],
            "backup_location_invalid"
        );
        assert_eq!(
            env.request("restoreBackup", path)["error_code"],
            "backup_location_invalid"
        );
    }
    assert_eq!(
        env.request("restoreBackup", &env.base)["error_code"],
        "backup_location_invalid"
    );
    let folder = env.backup();
    let manifest = folder.join("manifest.json");
    let original: Value = serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
    for path in [
        "../escape",
        "absolute:/file",
        "/path",
        "global//record",
        "not-present",
    ] {
        let mut tampered = original.clone();
        tampered["files"][0]["path"] = json!(path);
        fs::write(&manifest, tampered.to_string()).unwrap();
        assert_eq!(
            env.request("restoreBackup", &folder)["error_code"],
            "restore_failed"
        );
    }
    fs::write(&manifest, original.to_string()).unwrap();
    let file = folder.join("data/global/records/example.json");
    fs::write(&file, "tampered").unwrap();
    assert_eq!(
        env.request("restoreBackup", &folder)["error_code"],
        "restore_failed"
    );
    fs::remove_file(&file).unwrap();
    symlink(env.marker(), &file).unwrap();
    assert_eq!(
        env.request("restoreBackup", &folder)["error_code"],
        "restore_failed"
    );
    assert_eq!(fs::read_to_string(env.marker()).unwrap(), "original");
    symlink(&folder, env.root.join("link")).unwrap();
    assert_eq!(
        env.request("backup", &env.base)["error_code"],
        "backup_symlink"
    );
    fs::remove_file(env.root.join("link")).unwrap();
    File::create(env.root.join("oversized"))
        .unwrap()
        .set_len(64 * 1024 * 1024 + 1)
        .unwrap();
    assert_eq!(
        env.request("backup", &env.base)["error_code"],
        "backup_invalid"
    );
    assert!(!env.log().exists());
    assert_eq!(fs::read_dir(&env.base).unwrap().count(), 2);
}

#[test]
fn same_id_deduplicates_work_and_complete_receipts_expire_in_insertion_order() {
    let env = Workspace::new();
    let id = json!(Uuid::new_v4().to_string());
    let args = [json!(env.base), id.clone()];
    let backup = || env.runner.call(&env.root, "backup", &args);
    let query = || {
        env.runner
            .call(&env.root, "maintenanceResult", std::slice::from_ref(&id))
    };
    let result = std::thread::scope(|scope| {
        let one = scope.spawn(backup);
        let two = scope.spawn(backup);
        let result = one.join().unwrap();
        assert_eq!(result, two.join().unwrap());
        result
    });
    assert_eq!(result["outcome"], "success");
    assert_eq!(query(), result);
    assert_eq!(fs::read_dir(&env.base).unwrap().count(), 2);
    assert_eq!(
        env.runner.call(&env.root, "restoreBackup", &args)["outcome"],
        "conflict"
    );
    assert_eq!(env.runner.generation(), 1);
    assert_eq!(
        env.runner.call(&env.root, "backup", &[])["error_code"],
        "invalid_input"
    );
    assert_eq!(env.runner.generation(), 1);
    for _ in 0..99 {
        assert_eq!(env.request("backup", &env.root)["outcome"], "failed");
    }
    assert_eq!(query(), result);
    assert_eq!(env.request("backup", &env.root)["outcome"], "failed");
    assert_eq!(query()["outcome"], "unknown");
}

#[test]
fn cold_recovery_handles_interrupted_moves_installation_and_committed_cleanup() {
    for phase in ["moving", "installing", "committed"] {
        let env = Workspace::new();
        let stage = env
            .base
            .join(format!(".memory-restore-stage-{}", Uuid::new_v4()));
        let previous = env
            .base
            .join(format!(".memory-restore-previous-{}", Uuid::new_v4()));
        fs::create_dir(&stage).unwrap();
        fs::create_dir(&previous).unwrap();
        let lock = fs::metadata(env.root.join(OWNER)).unwrap().ino();
        fs::rename(env.root.join("global"), previous.join("global")).unwrap();
        fs::write(stage.join("global"), "incoming payload").unwrap();
        if phase != "moving" {
            fs::rename(stage.join("global"), env.root.join("global")).unwrap();
        }
        fs::write(env.log(),json!({"version":2,"phase":phase,"root":env.root,
            "stage":stage,"rollback":previous,"originalNames":["global"],"incomingNames":["global"]}).to_string()).unwrap();
        recover(&env.root).unwrap();
        recover(&env.root).unwrap();
        if phase == "committed" {
            assert_eq!(
                fs::read_to_string(env.root.join("global")).unwrap(),
                "incoming payload"
            );
        } else {
            assert_eq!(fs::read_to_string(env.marker()).unwrap(), "original");
        }
        assert!(!stage.exists() && !previous.exists() && !env.log().exists());
        assert_eq!(fs::metadata(env.root.join(OWNER)).unwrap().ino(), lock);
    }
}

#[test]
fn invalid_journal_never_redirects_cleanup_or_moves_the_lock() {
    let env = Workspace::new();
    let stage = env
        .base
        .join(format!(".memory-restore-stage-{}", Uuid::new_v4()));
    let previous = env
        .base
        .join(format!(".memory-restore-previous-{}", Uuid::new_v4()));
    fs::create_dir(&previous).unwrap();
    symlink(&env.root, &stage).unwrap();
    let mut log = json!({"version":2,"phase":"installing","root":env.root,"stage":stage,
        "rollback":previous,"originalNames":["global"],"incomingNames":["global"]});
    for name in [OWNER, ".FLYENV-OWNER.LOCK", "../illegal", "global"] {
        log["incomingNames"] = json!([name]);
        fs::write(env.log(), log.to_string()).unwrap();
        assert_eq!(recover(&env.root), Err(REQUIRED));
        assert!(env.log().is_file());
        assert_eq!(fs::read_to_string(env.marker()).unwrap(), "original");
        assert_eq!(
            fs::read_to_string(env.root.join(OWNER)).unwrap(),
            "host lease"
        );
    }
    assert_eq!(
        env.request("restoreBackup", &env.base.join("missing"))["outcome"],
        "failed"
    );
    assert!(env.runner.unavailable());
    assert_eq!(env.request("backup", &env.base)["error_code"], REQUIRED);
}

#[test]
fn supplementary_cleanup_failure_warns_without_losing_a_successful_restore() {
    let env = Workspace::new();
    let folder = env.backup();
    let existing = env.root.join("retained/readonly");
    fs::create_dir_all(&existing).unwrap();
    fs::write(existing.join("file"), "newer").unwrap();
    fs::set_permissions(&existing, Permissions::from_mode(0o500)).unwrap();
    let result = env.request("restoreBackup", &folder);
    for entry in fs::read_dir(&env.base).unwrap().flatten() {
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with(".memory-restore-previous-")
        {
            fs::set_permissions(
                entry.path().join("retained/readonly"),
                Permissions::from_mode(0o700),
            )
            .unwrap();
        }
    }
    assert_eq!(result["outcome"], "success", "{result}");
    assert_eq!(
        result["data"]["warnings"],
        json!(["restore_cleanup_warning"])
    );
    assert!(!env.runner.unavailable());
    recover(&env.root).unwrap();
}

#[test]
fn failed_top_level_move_rolls_back_and_preserves_the_safety_receipt() {
    let env = Workspace::new();
    let folder = env.backup();
    fs::write(env.marker(), "current data").unwrap();
    let frozen = env.root.join("retained");
    fs::create_dir(&frozen).unwrap();
    fs::write(frozen.join("file"), "held").unwrap();
    // macOS requires a writable directory to move its parent entry.
    fs::set_permissions(&frozen, Permissions::from_mode(0o500)).unwrap();
    let result = env.request("restoreBackup", &folder);
    fs::set_permissions(&frozen, Permissions::from_mode(0o700)).unwrap();
    assert_eq!(result["error_code"], "restore_failed", "{result}");
    let copy = PathBuf::from(result["data"]["safetyBackupPath"].as_str().unwrap());
    assert_eq!(
        fs::read_to_string(copy.join("data/retained/file")).unwrap(),
        "held"
    );
    assert_eq!(fs::read_to_string(env.marker()).unwrap(), "current data");
    assert_eq!(fs::read_to_string(frozen.join("file")).unwrap(), "held");
    assert!(!env.log().exists());
    assert!(!env.runner.unavailable());
}
