//! Count executions separately from directory enumeration across cold launches.
#![cfg(target_os = "macos")]
use flyenv_clickhouse::ClickHouseModule;
use flyenv_module_api::module::InstallationProvider;
use flyenv_platform::version_cache::VersionCache;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::PathBuf,
    process::Command,
    sync::Arc,
};

#[test]
fn cache_child() {
    let Some(dir) = std::env::var_os("FLYENV_CH_CACHE_CHILD") else {
        return;
    };
    let root = PathBuf::from(dir);
    let cache = Arc::new(VersionCache::new(root.clone()));
    let db = ClickHouseModule::new(&root, cache.clone(), Default::default()).unwrap();
    let dirs = ["one", "two", "link", "failed"].map(|d| root.join(d));
    let report = db.scan_report_in_batch(&dirs, &Default::default()).unwrap();
    let rows: Vec<_> = report
        .items
        .iter()
        .filter(|row| row.bin.starts_with(&root))
        .collect();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].version, "26.10.1");
    assert_eq!(rows[1].version, "26.9");
    assert!(
        report
            .issues
            .iter()
            .any(|row| row.bin == root.join("failed/clickhouse"))
    );
    cache.flush().unwrap();
}

#[test]
fn cold_warm_and_replaced_binary() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    for (dir, version, code) in [
        ("one", "26.9", 0),
        ("two", "26.10.1", 0),
        ("failed", "27.1", 1),
    ] {
        let folder = root.join(dir);
        fs::create_dir(&folder).unwrap();
        let bin = folder.join("clickhouse");
        fs::write(&bin,format!("#!/bin/sh\necho probe >> '{}'\necho 'ClickHouse local version {version}'\nexit {code}\n",folder.join("count").display())).unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    }
    fs::create_dir(root.join("link")).unwrap();
    symlink(root.join("one/clickhouse"), root.join("link/clickhouse")).unwrap();
    let launch = |expected| {
        let status = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "cache_child"])
            .env_clear()
            .env("HOME", &root)
            .env("PATH", "/usr/bin:/bin")
            .env("FLYENV_CH_CACHE_CHILD", &root)
            .status()
            .unwrap();
        assert!(status.success());
        let counts = ["one", "two", "failed"].map(|d| {
            fs::read_to_string(root.join(d).join("count"))
                .unwrap()
                .lines()
                .count()
        });
        println!("probe counts {counts:?}");
        assert_eq!(counts, expected);
    };
    launch([1, 1, 1]);
    launch([1, 1, 2]);
    fs::copy(root.join("one/clickhouse"), root.join("replacement")).unwrap();
    fs::rename(root.join("replacement"), root.join("one/clickhouse")).unwrap();
    launch([2, 1, 3]);
}
