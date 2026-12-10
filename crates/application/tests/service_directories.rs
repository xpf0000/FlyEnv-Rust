#![cfg(unix)]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{fs, os::unix::fs::PermissionsExt, path::Path};

#[test]
fn opened_installation_directories_belong_to_live_module_discovery() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path().canonicalize().unwrap();
    let app = AppContext::open(root.join("app")).unwrap();
    let custom = root.join("custom");
    let scan = |dirs: &[&Path]| -> Value {
        let body = json!({"mode":"refresh","targets":[{"module":"nginx","dirs":dirs}]});
        serde_json::from_str(
            &app.request("application.installed", &body.to_string())
                .unwrap(),
        )
        .unwrap()
    };
    for (directory, banner) in [
        ("one", "nginx/1.21.3"),
        ("two", "nginx/1.21.3"),
        ("unknown", "unrecognized application"),
    ] {
        let bin_dir = custom.join(directory).join("bin");
        fs::create_dir_all(&bin_dir).unwrap();
        let bin = bin_dir.join("nginx");
        fs::write(&bin, format!("#!/bin/sh\necho '{banner}'\n")).unwrap();
        fs::set_permissions(bin, fs::Permissions::from_mode(0o755)).unwrap();
    }
    assert_eq!(
        app.selected_scan_directory("nginx", &custom).unwrap(),
        custom
    );
    assert!(
        app.selected_scan_directory("nginx", Path::new("relative"))
            .is_err()
    );
    assert!(app.selected_scan_directory("missing", &custom).is_err());
    let report = scan(&[&custom]);
    let good = custom.join("one/bin/nginx");
    let bad = custom.join("unknown/bin/nginx");
    assert!(app.selected_scan_directory("nginx", &good).is_err());
    assert!(
        report[0]["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|issue| issue["bin"] == json!(bad) && issue["error"]["code"] == "version")
    );
    assert!(
        !report[0]["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["bin"] == json!(bad))
    );
    for dir in ["one", "two", "unknown"] {
        assert_eq!(
            app.installation_directory("nginx", &custom.join(dir).join("bin/nginx"))
                .unwrap(),
            custom.join(dir)
        );
    }
    assert!(app.installation_directory("redis", &good).is_err());
    assert!(app.installation_directory("nginx", &custom).is_err());
    assert!(
        app.request("nginx.check", &json!({"bin":bad}).to_string())
            .is_err()
    );
    fs::remove_file(&good).unwrap();
    assert!(app.installation_directory("nginx", &good).is_err());
    scan(&[]);
    assert!(app.installation_directory("nginx", &bad).is_err());
    assert!(bad.is_file());
}
