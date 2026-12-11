#![cfg(unix)]

use flyenv_module_api::module::InstallationProvider;
use flyenv_redis::RedisModule;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::Command,
};

fn executable(path: &Path, text: &str) -> PathBuf {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    path.canonicalize().unwrap()
}

#[test]
fn redis_discovers_sources_and_refreshes_live_files() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    let custom = root.join("custom");
    let legacy = root.join("legacy");
    let cellar = root.join("kegs");
    let first = root.join("first");
    let second = root.join("second");
    fs::create_dir_all(&first).unwrap();
    fs::create_dir_all(legacy.join("alias")).unwrap();
    let redis = |path: PathBuf, version: &str| {
        executable(
            &path,
            &format!("#!/bin/sh\necho 'Redis server v={version}'\n"),
        )
    };
    let bin = redis(custom.join("package/sbin/redis-server"), "70.10.1");
    let brew = redis(
        cellar.join("redis@8/8.6/libexec/bin/redis-server"),
        "70.9.1",
    );
    let managed = redis(
        legacy.join("app/arbitrary/build/bin/redis-server"),
        "70.8.1",
    );
    let other = redis(second.join("redis-server"), "70.7.1");
    redis(custom.join("invalid/bin/redis-server"), "garbage");
    symlink(&bin, first.join("redis-server")).unwrap();
    symlink(root.join("missing"), custom.join("broken")).unwrap();
    fs::write(
        legacy.join("alias/redis-dev"),
        format!("#!/bin/sh\n\"{}\" $@\n", bin.display()),
    )
    .unwrap();

    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "check_redis_fixture", "--ignored", "--nocapture"])
        .env("A8_DISCOVERY_ROOT", root)
        .env("PATH", std::env::join_paths([first, second]).unwrap())
        .env("HOMEBREW_CELLAR", cellar)
        .env("FLYENV_DATA_ROOT", legacy)
        .env("HOME", root)
        .status()
        .unwrap();
    assert!(
        status.success(),
        "discovery fixture failed for {bin:?}, {brew:?}, {managed:?}, {other:?}"
    );
}

#[test]
#[ignore = "subprocess of redis_discovers_sources_and_refreshes_live_files"]
fn check_redis_fixture() {
    let Some(root) = std::env::var_os("A8_DISCOVERY_ROOT") else {
        return;
    };
    let root = PathBuf::from(root);
    let module = RedisModule::open(&root.join("data")).unwrap();
    let custom = root.join("custom");
    let query = || module.scan(std::slice::from_ref(&custom)).unwrap();
    let list = query();
    let rows: Vec<_> = list
        .iter()
        .filter(|row| row.bin.starts_with(root.canonicalize().unwrap()))
        .collect();
    assert_eq!(
        rows.iter()
            .map(|row| row.version.as_str())
            .collect::<Vec<_>>(),
        ["70.10.1", "70.9.1", "70.8.1", "70.7.1"]
    );
    assert_eq!(
        rows.iter()
            .map(|row| row.source.as_str())
            .collect::<Vec<_>>(),
        ["PATH", "Homebrew", "FlyEnv", "PATH"]
    );
    assert!(rows[0].in_path);
    // The first command is a file shim, while the second version's directory is on PATH.
    assert!(!rows[0].in_environment);
    assert!(rows[3].in_environment);
    assert!(rows[1..].iter().all(|row| !row.in_path));
    assert_eq!(rows[0].aliases, ["redis-dev"]);
    assert_eq!(
        rows[0].install_dir,
        custom.join("package").canonicalize().unwrap()
    );
    fs::remove_file(&rows[0].bin).unwrap();
    let list = query();
    assert!(!list.iter().any(|row| row.bin == rows[0].bin));
    assert!(list.iter().any(|row| row.bin == rows[3].bin && row.in_path));
}
