//! Real PTY and AppContext, private package managers. Never change system packages.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

#[test]
fn registered_package_actions_confirm_recheck_refresh_and_keep_nonzero_exits() {
    const CHILD: &str = "FLYENV_PRIVATE_MONGO_MANAGER";
    if env::var_os(CHILD).is_none() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("isolated-test"), "").unwrap();
        // macOS resolves brew through a login shell, which may reorder inherited PATH.
        fs::create_dir(tmp.path().join("Cellar")).unwrap();
        fs::write(tmp.path().join(".zshrc"), "export PATH=\"$HOME:$PATH\"\n").unwrap();
        for name in ["brew", "port"] {
            let source = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/fixtures/mongodb-catalog")
                .join(name);
            let exe = tmp.path().join(name);
            fs::copy(source, &exe).unwrap();
            fs::set_permissions(exe, fs::Permissions::from_mode(0o700)).unwrap();
        }
        assert!(
            Command::new(env::current_exe().unwrap())
                .env(CHILD, tmp.path())
                .env("HOME", tmp.path())
                .env("ZDOTDIR", tmp.path())
                .env("FLYENV_DATA_ROOT", tmp.path().join("legacy"))
                .env("PATH", format!("{}:/usr/bin:/bin", tmp.path().display()))
                .args([
                    "--exact",
                    "registered_package_actions_confirm_recheck_refresh_and_keep_nonzero_exits"
                ])
                .status()
                .unwrap()
                .success()
        );
        return;
    }
    let state = env::var_os(CHILD).unwrap();
    let state = Path::new(&state);
    let app = AppContext::open(state.join("data")).unwrap();
    let call = |name: &str, v: Value| {
        app.request(name, &v.to_string())
            .map(|r| serde_json::from_str::<Value>(&r).unwrap())
    };
    let catalog = |source: &str| call("mongodb.packageCatalog", json!({"source":source}));
    assert_eq!(
        catalog("port").unwrap()["program"],
        json!({"path":state.join("port"), "elevated":false})
    );
    let open = |module: &str,
                source: &str,
                action: &str,
                name: &str,
                version: &str,
                confirmed,
                resume| {
        call(
            "terminal.catalogOpen",
            json!({
                "module":module,"target":{"source":source, "action":action, "name":name, "version":version, "managerPath":state.join(source)},
                "key":format!("{source}:{action}:{name}:{version}"),"confirmed":confirmed,"resumeOnly":resume,"cols":80,"rows":24
            }),
        )
    };
    let wrong_path = json!({"module":"mongodb","key":"wrong-program","target":{"source":"port","action":"install","name":"mongodb","version":"6.0.7","managerPath":"/opt/local/bin/port"},"confirmed":true,"resumeOnly":false,"cols":80,"rows":24});
    assert_eq!(
        call("terminal.catalogOpen", wrong_path).unwrap_err().code,
        "catalogChanged"
    );
    let finish = |opened: &Value| {
        let id = opened["id"].as_u64().unwrap();
        let deadline = Instant::now() + Duration::from_secs(6);
        loop {
            let state = call("terminal.read", json!({"id":id})).unwrap();
            if let Some(code) = state["code"].as_u64() {
                call("terminal.close", json!({"id":id})).unwrap();
                return code;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(12));
        }
    };
    // A previous client has no path receipt. The registered provider still checks the actual
    // current catalog, installation state and confirmation before committing a change.
    let legacy = |action: &str| json!({"module":"mongodb","key":"legacy","target":{"source":"port","action":action,"name":"mongodb","version":"6.0.7"},"confirmed":true,"resumeOnly":false,"cols":80,"rows":24});
    for action in ["install", "uninstall"] {
        assert_eq!(
            finish(&call("terminal.catalogOpen", legacy(action)).unwrap()),
            0
        );
    }
    let missing = catalog("brew").unwrap_err();
    assert_eq!(missing.code, "tapMissing", "{}", missing.message);
    assert_eq!(
        open("node", "brew", "tap", "mongodb/brew", "", true, false)
            .unwrap_err()
            .code,
        "unsupported_capability"
    );
    assert_eq!(
        open("mongodb", "brew", "tap", "mongodb/brew", "", false, false)
            .unwrap_err()
            .message,
        "terminal.confirmation_required"
    );
    assert_eq!(
        open("mongodb", "brew", "tap", "other/tap", "", true, false)
            .unwrap_err()
            .code,
        "argument"
    );
    let added = open("mongodb", "brew", "tap", "mongodb/brew", "", true, false).unwrap();
    assert_eq!(
        open("mongodb", "brew", "tap", "mongodb/brew", "", false, true).unwrap()["id"],
        added["id"]
    );
    assert_eq!(finish(&added), 0);
    assert_eq!(
        catalog("brew").unwrap()["rows"].as_array().unwrap().len(),
        2
    );
    fs::write(state.join("restricted"), "").unwrap();
    let restricted = "mongodb/brew/mongodb-community@7.0";
    let rows = catalog("brew").unwrap();
    assert_eq!(rows["rows"][0]["installationKnown"], false);
    assert_eq!(rows["rows"][1]["version"], "8.2.9");
    for action in ["install", "uninstall"] {
        assert_eq!(
            open("mongodb", "brew", action, restricted, "", true, false)
                .unwrap_err()
                .code,
            "catalogChanged"
        );
    }
    let trust = |name: &str| open("mongodb", "brew", "trust", name, "", true, false);
    assert_eq!(
        open("mongodb", "brew", "trust", restricted, "", false, false)
            .unwrap_err()
            .message,
        "terminal.confirmation_required"
    );
    for name in [
        "mongodb/brew",
        "other/tap/mongodb-community",
        "mongodb/brew/mongosh",
    ] {
        assert_eq!(trust(name).unwrap_err().code, "argument");
    }
    assert_eq!(
        open("mongodb", "port", "trust", restricted, "", true, false)
            .unwrap_err()
            .code,
        "argument"
    );
    assert_eq!(
        trust("mongodb/brew/mongodb-enterprise").unwrap_err().code,
        "catalogChanged"
    );
    assert!(
        !fs::read_to_string(state.join("calls"))
            .unwrap()
            .contains("brew trust")
    );
    fs::write(state.join("deny"), "").unwrap();
    assert_eq!(finish(&trust(restricted).unwrap()), 19);
    assert!(state.join("restricted").exists());
    fs::remove_file(state.join("deny")).unwrap();
    assert_eq!(finish(&trust(restricted).unwrap()), 0);
    assert_eq!(trust(restricted).unwrap_err().code, "catalogChanged");
    for (source, name, version) in [
        ("brew", "mongodb/brew/mongodb-community@7.0", "7.0.34"),
        ("port", "mongodb", "6.0.7"),
    ] {
        assert_eq!(
            open(
                "mongodb",
                source,
                "install",
                "other/tap/mongodb-community",
                version,
                true,
                false
            )
            .unwrap_err()
            .code,
            "catalogChanged"
        );
        assert_eq!(
            open("mongodb", source, "install", name, "bogus", true, false)
                .unwrap_err()
                .code,
            "catalogChanged"
        );
        fs::write(state.join("deny"), "").unwrap();
        assert_ne!(
            finish(&open("mongodb", source, "install", name, version, true, false).unwrap()),
            0
        );
        fs::remove_file(state.join("deny")).unwrap();
        assert_eq!(
            finish(&open("mongodb", source, "install", name, version, true, false).unwrap()),
            0
        );
        let data = catalog(source).unwrap();
        let row = data["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["name"] == name)
            .unwrap();
        assert!(!row["installed"].as_array().unwrap().is_empty());
        assert_eq!(
            open("mongodb", source, "install", name, version, true, false)
                .unwrap_err()
                .code,
            "catalogChanged"
        );
        assert_eq!(
            finish(&open("mongodb", source, "uninstall", name, version, true, false).unwrap()),
            0
        );
        assert!(
            catalog(source).unwrap()["rows"][0]["installed"]
                .as_array()
                .unwrap()
                .is_empty()
        );
    }
    let log = fs::read_to_string(state.join("calls")).unwrap();
    assert!(log.contains("port clean -v mongodb\nport uninstall --follow-dependents -v mongodb"));
    assert_eq!(
        log.lines()
            .filter(|call| call.starts_with("brew trust"))
            .collect::<Vec<_>>(),
        vec!["brew trust --formula mongodb/brew/mongodb-community@7.0"; 2]
    );
    app.shutdown().unwrap();
}
