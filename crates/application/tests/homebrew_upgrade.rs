//! Private controlled Homebrew, public app routes and real managed PTY.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    process::Command,
    thread,
    time::{Duration, Instant},
};

#[test]
#[ignore = "Reads an existing Homebrew installation, with no mutation"]
fn installed_nginx_metadata() {
    let root = tempfile::tempdir().unwrap();
    let app = AppContext::open(root.path().join("app")).unwrap();
    let catalog: Value = serde_json::from_str(
        &app.request("nginx.packageCatalog", r#"{"source":"brew"}"#)
            .unwrap(),
    )
    .unwrap();
    let path = &catalog["program"]["path"];
    let result: Value = serde_json::from_str(
        &app.request(
            "nginx.brewUpdates",
            &json!({"managerPath":path,"names":["nginx"]}).to_string(),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(result["failures"], json!([]));
    let row = &result["rows"][0];
    assert_eq!(row["formula"], "homebrew/core/nginx");
    assert_ne!(row["reason"], "identity");
    assert_eq!(row["installedVersions"], catalog["rows"][0]["installed"]);
    eprintln!(
        "Verified nginx versions {} target {} eligibility {} via {}",
        row["installedVersions"], row["availableVersion"], row["eligible"], path
    );
    if row["eligible"] == true {
        let preview: Value = serde_json::from_str(&app.request("nginx.brewPrepare",&json!({"managerPath":path,"name":"nginx","version":catalog["rows"][0]["version"],"fingerprint":row["fingerprint"]}).to_string()).unwrap()).unwrap();
        eprintln!(
            "Preview includes {} affected racks",
            preview["snapshot"]["affectedRacks"]
                .as_array()
                .unwrap()
                .len()
        );
        assert_eq!(preview["targets"], json!([]));
    }
}

#[test]
fn public_routes_verify_cleanup_and_upgrade_boundary() {
    const CHILD: &str = "FLYENV_UPGRADE_CHECK";
    let Some(root) = env::var_os(CHILD) else {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        fs::write(root.join("upgrade-test"), "success").unwrap();
        let script = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/server-catalog/upgrade.py");
        fs::copy(script, root.join("brew")).unwrap();
        fs::set_permissions(root.join("brew"), fs::Permissions::from_mode(0o700)).unwrap();
        let status = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "public_routes_verify_cleanup_and_upgrade_boundary",
                "--nocapture",
            ])
            .env(CHILD, &root)
            .env("HOME", &root)
            .env("TMPDIR", &root)
            .env("FLYENV_DATA_ROOT", root.join("legacy"))
            .env("HOMEBREW_NO_INSTALL_CLEANUP", "user-setting")
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .status()
            .unwrap();
        assert!(status.success());
        return;
    };
    let root = PathBuf::from(root);
    let brew = root.join("brew");
    assert!(root.join("upgrade-test").is_file());
    let rack = root.join("Cellar/composer");
    let receipt = |version: &str| rack.join(version).join("INSTALL_RECEIPT.json");
    for version in ["2.7.1", "2.7.9"] {
        fs::create_dir_all(rack.join(version)).unwrap();
        fs::write(receipt(version), r#"{"source":{"tap":"homebrew/core"}}"#).unwrap();
    }
    let app = AppContext::open(root.join("app")).unwrap();
    let call = |route: &str, args: Value| {
        app.request(route, &args.to_string())
            .map(|s| serde_json::from_str::<Value>(&s).unwrap())
    };
    let read = || {
        call(
            "composer.brewUpdates",
            json!({"managerPath":brew,"names":["composer"]}),
        )
        .unwrap()
    };
    let selection = || json!({"managerPath":brew,"name":"composer","version":"2.8.7","fingerprint":read()["rows"][0]["fingerprint"]});
    let session =
        |key: &str| json!({"key":key,"confirmed":true,"resumeOnly":false,"cols":80,"rows":24});
    let cleanup = |row: &Value| {
        call(
            "composer.brewCleanup",
            json!({"session":session("clean"),"selection":row}),
        )
    };
    let wait_code = |opened: Value, expected: i32| {
        let id = json!({"id":opened["id"]});
        let until = Instant::now() + Duration::from_secs(10);
        loop {
            let batch = call("terminal.read", id.clone()).unwrap();
            if batch["finished"] == true {
                assert_eq!(batch["code"], expected, "{batch}");
                call("terminal.close", id).unwrap();
                break;
            }
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(25));
        }
    };
    let wait = |opened| wait_code(opened, 0);
    for args in [
        json!({"managerPath":"/bin/echo","names":["composer"]}),
        json!({"managerPath":brew,"names":["nginx"]}),
        json!({"managerPath":brew,"names":["-v"]}),
        json!({"managerPath":brew,"names":["foo/composer"]}),
        json!({"managerPath":brew,"names":[],"extra":true}),
    ] {
        assert!(call("composer.brewUpdates", args).is_err());
    }
    assert_eq!(
        call(
            "composer.brewUpdates",
            json!({"managerPath":brew,"names":[]})
        )
        .unwrap(),
        json!({"rows":[],"failures":[]})
    );
    let mut row = selection();
    let valid = row["fingerprint"].take();
    row["fingerprint"] = json!("old");
    assert_eq!(cleanup(&row).unwrap_err().code, "catalogChanged");
    row["fingerprint"] = valid;
    fs::write(root.join("calls"), "").unwrap();
    fs::create_dir(root.join("changed")).unwrap();
    fs::remove_file(root.join("queried")).unwrap();
    fs::write(root.join("moved"), "").unwrap();
    assert_eq!(cleanup(&row).unwrap_err().code, "catalogChanged");
    fs::remove_file(root.join("moved")).unwrap();
    fs::remove_file(root.join("queried")).unwrap();
    fs::write(root.join("pause"), "").unwrap();
    thread::scope(|scope| {
        let worker = scope.spawn(|| cleanup(&row));
        let until = Instant::now() + Duration::from_secs(10);
        while !root.join("at-final-check").exists() {
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(
            call("composer.brewCancel", json!({"key":"clean"})).unwrap(),
            true
        );
        fs::remove_file(root.join("pause")).unwrap();
        assert_eq!(worker.join().unwrap().unwrap_err().code, "canceled");
    });
    assert!(!root.join("mutations").exists());
    let calls = fs::read_to_string(root.join("calls")).unwrap();
    assert!(
        !calls.contains("--installed")
            && !calls.contains("search")
            && !calls.contains("info --json ")
    );
    let keg = root.join("Cellar/mysql/9.6.0");
    let linked = root.join("var/homebrew/linked/mysql");
    fs::create_dir_all(&keg).unwrap();
    fs::copy(receipt("2.7.1"), keg.join("INSTALL_RECEIPT.json")).unwrap();
    for path in [&linked, &root.join("opt/mysql")] {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&keg, path).unwrap();
    }
    let prepare = |key: &str| {
        let preview = call("composer.brewPrepare", row.clone()).unwrap();
        assert_eq!(
            preview["snapshot"]["conflicts"],
            json!([{"formula":"homebrew/core/mysql","version":"9.6.0"}])
        );
        json!({"session":session(key),"previewId":preview["previewId"],"keepOldVersions":true})
    };
    assert_eq!(
        call("composer.brewUpgrade", prepare("legacy"))
            .unwrap_err()
            .code,
        "confirmation"
    );
    let mut changed = prepare("stale");
    changed["unlinkConflicts"] = json!(true);
    fs::remove_file(&linked).unwrap();
    assert_eq!(
        call("composer.brewUpgrade", changed).unwrap_err().code,
        "catalogChanged"
    );
    std::os::unix::fs::symlink(&keg, &linked).unwrap();
    let mut failure = prepare("fail");
    failure["unlinkConflicts"] = json!(true);
    fs::write(root.join("unlink-fail"), "").unwrap();
    wait_code(call("composer.brewUpgrade", failure).unwrap(), 9);
    assert!(linked.exists() && !root.join("mutations").exists());
    fs::remove_file(root.join("unlink-fail")).unwrap();
    fs::write(root.join("upgrade-test"), "fail").unwrap();
    let mut partial = prepare("partial");
    partial["unlinkConflicts"] = json!(true);
    wait_code(call("composer.brewUpgrade", partial).unwrap(), 7);
    assert!(!linked.exists() && keg.is_dir());
    fs::write(root.join("upgrade-test"), "success").unwrap();
    let preview = call("composer.brewPrepare", row.clone()).unwrap();
    let mut args = json!({"session":session("update"),"previewId":preview["previewId"],"keepOldVersions":false});
    args["session"]["confirmed"] = json!(false);
    assert_eq!(
        call("composer.brewUpgrade", args.clone())
            .unwrap_err()
            .message,
        "terminal.confirmation_required"
    );
    args["session"]["confirmed"] = json!(true);
    assert_eq!(
        call("nginx.brewUpgrade", args.clone()).unwrap_err().code,
        "catalogChanged"
    );
    let opened = call("composer.brewUpgrade", args.clone()).unwrap();
    let resumed = call("composer.brewUpgrade", args.clone()).unwrap();
    assert_eq!(resumed["id"], opened["id"]);
    assert_eq!(resumed["resumed"], true);
    wait(opened);
    assert_eq!(
        call("composer.brewUpgrade", args).unwrap_err().code,
        "catalogChanged"
    );
    assert_eq!(cleanup(&row).unwrap_err().code, "canceled");
    assert_eq!(
        call(
            "composer.brewCleanup",
            json!({"session":session("old-row"),"selection":row})
        )
        .unwrap_err()
        .code,
        "catalogChanged"
    );
    let last = selection();
    wait(
        call(
            "composer.brewCleanup",
            json!({"session":session("clean-new"),"selection":last}),
        )
        .unwrap(),
    );
    assert_eq!(
        fs::read_to_string(root.join("mutations"))
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        [
            "upgrade --formula --verbose homebrew/core/composer 1",
            "upgrade --formula --verbose homebrew/core/composer user-setting",
            "cleanup --verbose homebrew/core/composer 1"
        ]
    );
    assert_eq!(read()["rows"][0]["installedVersions"], json!(["2.8.7"]));
}

#[test]
#[ignore = "Read-only check for a local MariaDB and linked MySQL installation"]
fn mariadb_link_preview() {
    let root = tempfile::tempdir().unwrap();
    let app = AppContext::open(root.path().join("app")).unwrap();
    let call = |route: &str, args: Value| -> Value {
        serde_json::from_str(&app.request(route, &args.to_string()).unwrap()).unwrap()
    };
    let catalog = call("mariadb.packageCatalog", json!({"source":"brew"}));
    let path = &catalog["program"]["path"];
    let updates = call(
        "mariadb.brewUpdates",
        json!({"managerPath":path,"names":["mariadb","mariadb@12.3"]}),
    );
    let find = |name: &str| {
        updates["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["formula"] == format!("homebrew/core/{name}"))
            .unwrap()
    };
    let current = find("mariadb@12.3");
    assert_eq!(current["reason"], "latest");
    let main = find("mariadb");
    let selected = catalog["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == "mariadb")
        .unwrap();
    eprintln!(
        "Selected {selected}, full version {}",
        main["availableVersion"]
    );
    let preview = call(
        "mariadb.brewPrepare",
        json!({"managerPath":path,"name":"mariadb","version":selected["version"],"fingerprint":main["fingerprint"]}),
    );
    let conflicts = &preview["snapshot"]["conflicts"];
    eprintln!(
        "Current {}. Upgrade conflicts {conflicts}",
        current["availableVersion"]
    );
    assert!(
        conflicts
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["formula"] == "homebrew/core/mysql")
    );
}
