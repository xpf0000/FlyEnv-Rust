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
    let bin = dir.join("mailpit");
    fs::write(
        &bin,
        format!(
            r#"#!/bin/sh
test "$1" = version && test "$2" = --no-release-check || exit 13
echo 1 >> "$(dirname "$0")/count"
echo "mailpit v{version} compiled with fixture"
"#
        ),
    )
    .unwrap();
    fs::set_permissions(bin, fs::Permissions::from_mode(0o700)).unwrap();
}

#[test]
fn cold_warm_and_changed() {
    if let Some(path) = env::var_os("MAILPIT_CACHE_CHILD") {
        let base = PathBuf::from(path);
        assert_eq!(Some(base.clone()), env::var_os("HOME").map(PathBuf::from));
        let app = AppContext::open(base.join("app")).unwrap();
        let dirs = ["first", "other"].map(|d| base.join(d));
        let rows: Value = serde_json::from_str(
            &app.request("mailpit.scan", &json!({"dirs":dirs}).to_string())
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
            [env::var("MAILPIT_EXPECTED").unwrap(), "1.9.0".into()]
        );
        app.shutdown().unwrap();
        return;
    }
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let first = base.join("first");
    let other = base.join("other");
    fixture(&first, "1.10.0");
    fixture(&other, "1.9.0");
    for (step, version, expected) in [
        ("cold", "1.10.0", [1, 1]),
        ("warm", "1.10.0", [1, 1]),
        ("changed", "1.101.1", [2, 1]),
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
                .env("MAILPIT_CACHE_CHILD", &base)
                .env("MAILPIT_EXPECTED", version)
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
