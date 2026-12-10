//! Run two independent registered modules through the production request and
//! shutdown routes. The executable fixtures record actual argv on disk.
#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

#[test]
fn scan_in_child_process() {
    let Some(path) = std::env::var_os("FLYENV_TEST_DISCOVERY_RESULTS") else {
        return;
    };
    let root = PathBuf::from(std::env::var_os("FLYENV_POC_HOME").unwrap());
    let app = AppContext::open(root).unwrap();
    let args = json!({"mode":"refresh", "targets":[{"module":"nginx","dirs":[]},{"module":"redis","dirs":[]}]});
    let lists = app
        .request("application.installed", &args.to_string())
        .unwrap();
    if let Some(dir) = std::env::var_os("FLYENV_TEST_UNAVAILABLE_BANNER") {
        let bin = PathBuf::from(dir);
        for (module, name) in [("nginx", "nginx"), ("redis", "redis-server")] {
            let check = app.request(
                &format!("{module}.check"),
                &json!({"bin": bin.join(name)}).to_string(),
            );
            assert_eq!(check.unwrap_err().code, "version");
        }
    }
    app.request("application.shutdown", "{}").unwrap();
    fs::write(path, lists).unwrap();
}

fn fixture(dir: &Path, bin: &str, banner: &str) {
    let path = dir.join(bin);
    fs::write(
        &path,
        format!("#!/bin/sh\necho \"$1\" >> \"$0.count\"\n[ ! -f \"$0.disabled\" ] || exit 1\nprintf '%s\\n' '{banner}'\n"),
    )
    .unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn restart_reuses_both_module_probes_and_rediscovers_changed_path() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let bin = root.join("bin");
    fs::create_dir(&bin).unwrap();
    fixture(&bin, "nginx", "nginx version: nginx/66.1.0");
    fixture(&bin, "redis-server", "Redis server v=66.2.0");
    let session = |path: &Path, verify_selection| {
        let out = root.join("results");
        let mut child = Command::new(std::env::current_exe().unwrap());
        if verify_selection {
            child.env("FLYENV_TEST_UNAVAILABLE_BANNER", &bin);
        } else {
            child.env_remove("FLYENV_TEST_UNAVAILABLE_BANNER");
        }
        let status = child
            .args(["--exact", "scan_in_child_process"])
            .env("PATH", path)
            .env("HOME", &root)
            .env("FLYENV_DATA_ROOT", root.join("legacy"))
            .env("FLYENV_ARCH_REDIS", "1")
            .env("FLYENV_POC_HOME", root.join("app"))
            .env("FLYENV_TEST_DISCOVERY_RESULTS", &out)
            .output()
            .unwrap();
        assert!(
            status.status.success(),
            "{}",
            String::from_utf8_lossy(&status.stdout)
        );
        let lists: Vec<Value> = serde_json::from_slice(&fs::read(out).unwrap()).unwrap();
        assert_eq!(lists.len(), 2);
        lists
            .into_iter()
            .filter_map(|list| {
                assert_eq!(list["state"], "ready");
                list["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|item| Path::new(item["bin"].as_str().unwrap()).parent() == Some(&bin))
                    .map(|item| item["version"].as_str().unwrap().to_owned())
            })
            .collect::<Vec<_>>()
    };
    let counts = || {
        ["nginx.count", "redis-server.count"].map(|name| {
            fs::read_to_string(bin.join(name))
                .unwrap()
                .lines()
                .filter(|v| *v == "-v")
                .count()
        })
    };
    for _ in 0..2 {
        assert_eq!(session(&bin, false), ["66.1.0", "66.2.0"]);
        assert_eq!(counts(), [1, 1]);
    }
    fixture(&bin, "nginx", "nginx version: nginx/66.1.1");
    assert_eq!(session(&bin, false), ["66.1.1", "66.2.0"]);
    assert_eq!(counts(), [2, 1]);
    assert!(session(&root.join("absent"), false).is_empty());
    assert_eq!(counts(), [2, 1]);
    // Same fingerprints: the cached display rows still load, but the selected
    // programs can no longer identify themselves before a real operation.
    for name in ["nginx.disabled", "redis-server.disabled"] {
        fs::write(bin.join(name), "").unwrap();
    }
    assert_eq!(session(&bin, true), ["66.1.1", "66.2.0"]);
    assert_eq!(counts(), [3, 2]);
}
