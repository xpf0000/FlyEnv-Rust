//! Node's list and version preference are usable without selecting its page.
#![cfg(unix)]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::Command,
};

fn program(path: &Path, version: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        path,
        format!(
            "#!/bin/sh\n[ \"$1\" = -v ] || exit 1\necho run >> \"$0.probes\"\necho {version}\n"
        ),
    )
    .unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn node_finds_both_managers_and_reopens_verified_preferences_without_reprobing() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let fnm = root.join("fnm/node-versions/v999.0.0/installation/bin/node");
    let nvm = root.join("nvm/versions/node/v999.1.0/bin/node");
    program(&fnm, "v72.4.1");
    let actual = root.join("other/bin/runtime");
    program(&actual, "v72.3.9");
    fs::create_dir_all(nvm.parent().unwrap()).unwrap();
    symlink(actual, nvm).unwrap();
    program(&root.join("custom/x/bin/node"), "wrong-banner");
    for _ in 0..2 {
        let status = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "read_fixture", "--ignored", "--nocapture"])
            .env("NODE_TEST_ROOT", &root)
            .env("HOME", &root)
            .env("FNM_DIR", root.join("fnm"))
            .env("NVM_DIR", root.join("nvm"))
            .env("PATH", root.join("empty"))
            .env("FLYENV_DATA_ROOT", root.join("legacy"))
            .status()
            .unwrap();
        assert!(status.success());
    }
    for file in [fnm, root.join("other/bin/runtime")] {
        assert_eq!(
            fs::read_to_string(format!("{}.probes", file.display())).unwrap(),
            "run\n"
        );
    }
}

#[test]
#[ignore = "child of node_finds_both_managers_and_reopens_verified_preferences_without_reprobing"]
fn read_fixture() {
    let Some(root) = std::env::var_os("NODE_TEST_ROOT").map(PathBuf::from) else {
        return;
    };
    let home = root.join("app-data");
    let reopened = home.join("node/preferences.json").exists();
    let app = AppContext::open(home.clone()).unwrap();
    let call = |route: &str, value: Value| -> Value {
        serde_json::from_str(&app.request(route, &value.to_string()).unwrap()).unwrap()
    };
    assert!(
        call("application.modules", json!({}))
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["typeFlag"] == "node")
    );
    assert_eq!(home.join("node").exists(), reopened);
    let bin = root.join("other/bin/runtime");
    let args = json!({"mode":"load","targets":[{"module":"node","dirs":[root.join("custom")]}]});
    let list = call("application.installed", args);
    let rows = list[0]["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| Path::new(row["bin"].as_str().unwrap()).starts_with(&root))
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 2, "{list}");
    assert_eq!(
        (rows[0]["source"].as_str(), rows[0]["version"].as_str()),
        (Some("fnm"), Some("72.4.1"))
    );
    assert_eq!(
        (rows[1]["source"].as_str(), rows[1]["version"].as_str()),
        (Some("nvm"), Some("72.3.9"))
    );
    assert!(
        list[0]["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|issue| issue["bin"] == json!(root.join("custom/x/bin/node")))
    );
    let saved = call("nodePreferences.get", json!({}));
    assert_eq!(
        saved["selected"],
        if reopened { json!(bin) } else { json!("") }
    );
    let mut profile = json!({"selected":bin,"dirs":[root.join("custom")],"notes":{}});
    assert_eq!(call("nodePreferences.save", profile.clone()), profile);
    profile["selected"] = json!(root.join("unknown"));
    assert_eq!(
        app.request("nodePreferences.save", &profile.to_string())
            .unwrap_err()
            .code,
        "selection"
    );
    assert!(!home.join("redis").exists() && !home.join("nginx").exists());
    // Explicitly flush the same persistent probe store as normal application shutdown.
    call("application.shutdown", json!({}));
}
