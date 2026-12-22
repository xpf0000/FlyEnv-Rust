//! Count actual executions separately from enumeration across process boundaries.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

fn fixture(dir: &Path, version: &str) {
    fs::create_dir_all(dir).unwrap();
    let bin = dir.join("rustfs");
    fs::write(
        &bin,
        format!(
            r#"#!/bin/sh
test "$1" = --version && test "$#" = 1 || exit 13
echo 1 >> "$(/usr/bin/dirname "$0")/count"
echo "rustfs {version}"
"#
        ),
    )
    .unwrap();
    fs::set_permissions(bin, fs::Permissions::from_mode(0o700)).unwrap();
}

#[test]
fn cold_warm_and_changed() {
    if let Some(path) = env::var_os("RUSTFS_CACHE_CHILD") {
        let base = PathBuf::from(path);
        assert_eq!(Some(base.clone()), env::var_os("HOME").map(PathBuf::from));
        let app = AppContext::open(base.join("app")).unwrap();
        let dirs = ["first", "other"].map(|d| base.join(d));
        let rows: Value = serde_json::from_str(
            &app.request("rustfs.scan", &json!({"dirs":dirs}).to_string())
                .unwrap(),
        )
        .unwrap();
        let versions: Vec<_> = rows
            .as_array()
            .unwrap()
            .iter()
            .filter(|i| Path::new(i["bin"].as_str().unwrap()).starts_with(&base))
            .map(|i| i["version"].as_str().unwrap())
            .collect();
        assert_eq!(
            versions,
            [env::var("RUSTFS_EXPECTED").unwrap(), "1.0.7".into()]
        );
        app.shutdown().unwrap();
        return;
    }
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let first = base.join("first");
    let other = base.join("other");
    fixture(&first, "1.1.0-preview.1");
    fixture(&other, "1.0.7");
    for (step, version, expected) in [
        ("cold", "1.1.0-preview.1", [1, 1]),
        ("warm", "1.1.0-preview.1", [1, 1]),
        ("changed", "1.1.0-preview.2", [2, 1]),
    ] {
        if step == "changed" {
            fixture(&first, version);
        }
        assert!(
            Command::new(env::current_exe().unwrap())
                .args(["--exact", "cold_warm_and_changed"])
                .env_clear()
                .env("HOME", &base)
                .env("CFFIXED_USER_HOME", &base)
                .env("PATH", "/usr/bin:/bin")
                .env("RUSTFS_CACHE_CHILD", &base)
                .env("RUSTFS_EXPECTED", version)
                .status()
                .unwrap()
                .success()
        );
        let counts =
            [&first, &other].map(|d| fs::read_to_string(d.join("count")).unwrap().lines().count());
        assert_eq!(counts, expected);
        println!("{step}: two installations, cumulative probes {counts:?}");
    }
}
