#![cfg(unix)]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{fs, os::unix::fs::PermissionsExt};

fn api(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}

#[test]
fn maven_scan_preserves_prerelease_identity_and_ordinary_version_order() {
    let provided = tempfile::tempdir().unwrap();
    let root = provided.path().canonicalize().unwrap();
    let installs = root.join("versions");
    for (path, output) in [
        ("a", "Apache Maven 4.0.0-rc-5 (actual-style hash)"),
        ("b", "Apache Maven 4.0.0-rc-10 (actual-style hash)"),
        ("c", "Apache Maven 4.0.0 (actual-style hash)"),
        ("not a valid release", "unrelated system release"),
    ] {
        let bin = installs.join(path).join("bin/mvn");
        fs::create_dir_all(bin.parent().unwrap()).unwrap();
        fs::write(
            &bin,
            format!("#!/bin/sh\ntest \"$1\" = --version || exit 2\nprintf '%s\\n' '{output}'\n"),
        )
        .unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let app = AppContext::open(root.join("app")).unwrap();
    let report = api(
        &app,
        "application.installed",
        json!({"mode":"load","targets":[{"module":"maven","dirs":[installs]}]}),
    );
    assert_eq!(report[0]["state"], "ready");
    let versions = report[0]["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["source"] == "Custom")
        .map(|row| row["version"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(versions, ["4.0.0", "4.0.0-rc-10", "4.0.0-rc-5"]);
    assert!(
        report[0]["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["bin"] == json!(installs.join("not a valid release/bin/mvn")))
    );
}
