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
fn java_discovery_keeps_same_release_vendors_and_rejects_unrecognized_output() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().canonicalize().unwrap();
    let dirs = home.join("jdks");
    let fixtures = [
        (
            "Vendor A.jdk/Contents/Home",
            "OpenJDK version \"25.0.4.1\" 2026-12-02",
        ),
        ("Vendor B", "java version \"25.0.4.1\" 2026-12-02"),
        ("not Java", "unrelated utility version \"25.0.4.1\""),
    ];
    let mut paths = Vec::new();
    for (folder, output) in fixtures {
        let root = dirs.join(folder);
        let exe = root.join("bin/java");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::write(
            &exe,
            format!("#!/bin/sh\n[ \"$1\" = -version ] || exit 2\nprintf '%s\\n' '{output}' >&2\n"),
        )
        .unwrap();
        fs::set_permissions(&exe, fs::Permissions::from_mode(0o755)).unwrap();
        paths.push((root, exe));
    }
    let app = AppContext::open(home.join("app")).unwrap();
    let report = api(
        &app,
        "application.installed",
        json!({"mode":"load","targets":[{"module":"java","dirs":[dirs]}]}),
    );
    assert_eq!(report[0]["state"], "ready");
    for (root, bin) in &paths[..2] {
        let item = report[0]["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["bin"] == json!(bin))
            .unwrap();
        assert_eq!(item["version"], "25.0.4.1");
        assert_eq!(item["installDir"], json!(root));
    }
    assert!(
        report[0]["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|issue| issue["bin"] == json!(paths[2].1))
    );
}
