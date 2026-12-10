//! Exercise asynchronous startup, list invalidation and both real providers.
#![cfg(unix)]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

fn script(path: &Path, body: &str) {
    fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn startup_owns_environment_and_both_modules_reuse_it() {
    const CHILD: &str = "FLYENV_TEST_DISCOVERY_ENV_ROOT";
    let Some(root) = std::env::var_os(CHILD).map(PathBuf::from) else {
        let root = tempfile::tempdir().unwrap();
        let root = root.path().canonicalize().unwrap();
        let bin = root.join("bin");
        fs::create_dir(&bin).unwrap();
        script(
            &bin.join("brew"),
            r#"echo "$1" >> "$FLYENV_TEST_DISCOVERY_ENV_ROOT/calls"
case "$1" in --cellar) /bin/cat "$FLYENV_TEST_DISCOVERY_ENV_ROOT/manager-root" ;; --prefix) echo "$FLYENV_TEST_DISCOVERY_ENV_ROOT/prefix" ;; *) exit 1 ;; esac"#,
        );
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "startup_owns_environment_and_both_modules_reuse_it",
                "--nocapture",
            ])
            .env(CHILD, &root)
            .env("PATH", &bin)
            .env("HOME", &root)
            .env("FLYENV_ARCH_REDIS", "1")
            .env("FLYENV_DATA_ROOT", root.join("legacy"))
            .output()
            .unwrap();
        eprint!("{}", String::from_utf8_lossy(&output.stdout));
        eprint!("{}", String::from_utf8_lossy(&output.stderr));
        assert!(output.status.success());
        return;
    };
    let cellar = root.join("cellar1");
    let moved = root.join("cellar2");
    for (dir, version) in [(&cellar, "89.1"), (&moved, "89.2")] {
        for (formula, binary, banner) in [
            ("nginx", "nginx", "nginx version: nginx/"),
            ("redis", "redis-server", "Redis server v="),
        ] {
            let bin = dir.join(formula).join(version).join("bin");
            fs::create_dir_all(&bin).unwrap();
            script(&bin.join(binary), &format!("echo '{banner}{version}'"));
        }
    }
    fs::write(root.join("manager-root"), cellar.to_str().unwrap()).unwrap();
    let app = AppContext::open(root.join("data")).unwrap();
    let calls = || {
        fs::read_to_string(root.join("calls"))
            .unwrap_or_default()
            .lines()
            .count()
    };
    let until = Instant::now() + Duration::from_secs(4);
    while calls() < 2 {
        assert!(
            Instant::now() < until,
            "startup never discovered the test manager"
        );
        std::thread::sleep(Duration::from_millis(15));
    }
    let query = |mode: &str, version: &str| {
        let targets = ["nginx", "redis"].map(|module| json!({"module":module,"dirs":[]}));
        let result = app
            .request(
                "application.installed",
                &json!({"mode":mode,"targets":targets}).to_string(),
            )
            .unwrap();
        let lists: Vec<Value> = serde_json::from_str(&result).unwrap();
        for row in lists {
            assert_eq!(row["state"], "ready", "{row}");
            assert!(
                row["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|i| i["version"] == version),
                "{row}"
            );
        }
    };
    query("load", "89.1");
    query("refresh", "89.1");
    app.request("application.invalidateInstallations", "{}")
        .unwrap();
    query("load", "89.1");
    let check_catalogs = || {
        for id in ["redis", "nginx", "redis", "nginx"] {
            let route = format!("{id}.packageManagers");
            let managers: Value =
                serde_json::from_str(&app.request(&route, "{}").unwrap()).unwrap();
            assert_eq!(managers["brew"], true);
        }
    };
    check_catalogs();
    assert_eq!(calls(), 2);
    fs::write(root.join("manager-root"), moved.to_str().unwrap()).unwrap();
    app.request("application.redetectEnvironment", "{}")
        .unwrap();
    query("load", "89.2");
    check_catalogs();
    assert_eq!(calls(), 4);
    // Replacing the manager at the same PATH entry must invalidate a ready L1 list.
    fs::write(root.join("manager-root"), cellar.to_str().unwrap()).unwrap();
    let bin = root.join("bin/brew");
    let replacement = bin.with_extension("new");
    fs::copy(&bin, &replacement).unwrap();
    fs::rename(replacement, &bin).unwrap();
    query("load", "89.1");
    check_catalogs();
    assert_eq!(calls(), 6);
    println!(
        "test manager commands: startup=2, two-module load/refresh/list invalidation=0, explicit redetect=2, replaced manager=2"
    );
    app.shutdown().unwrap();
}
