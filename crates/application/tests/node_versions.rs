#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::Path,
    process::Command,
    time::{Duration, Instant},
};

fn isolated(name: &str, work: impl FnOnce(&Path, &AppContext)) {
    if env::var_os("NODE_RELEASE_TEST_CHILD").is_some() {
        let home = env::current_dir().unwrap();
        assert!(
            home.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("node-releases-")
        );
        assert_eq!(env::var_os("HOME").as_deref(), Some(home.as_os_str()));
        assert_eq!(fs::read(home.join("fixture")).unwrap(), b"test");
        let app = AppContext::open(home.join("data")).unwrap();
        work(&home, &app);
        app.shutdown().unwrap();
        fs::write(home.join("passed"), "ok").unwrap();
        return;
    }
    let temp = tempfile::Builder::new()
        .prefix("node-releases-")
        .tempdir()
        .unwrap();
    let home = temp.path().canonicalize().unwrap();
    fs::write(home.join("fixture"), "test").unwrap();
    let ok = Command::new(env::current_exe().unwrap())
        .args(["--exact", name, "--include-ignored", "--nocapture"])
        .current_dir(&home)
        .env("HOME", &home)
        .env("FLYENV_POC_HOME", home.join("data"))
        .env("FLYENV_DATA_ROOT", home.join("legacy"))
        .env("NODE_RELEASE_TEST_CHILD", "1")
        .env("PATH", "/usr/bin:/bin")
        .env_remove("FNM_DIR")
        .env_remove("NVM_DIR")
        .status()
        .unwrap();
    assert!(ok.success() && home.join("passed").is_file());
}

fn call(app: &AppContext, op: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(op, &args.to_string())
            .unwrap_or_else(|e| panic!("{op}: {e}")),
    )
    .unwrap()
}
fn error(app: &AppContext, op: &str, args: Value) -> String {
    app.request(op, &args.to_string()).unwrap_err().code.into()
}

#[test]
fn offline_inventory_and_preferences() {
    isolated("offline_inventory_and_preferences", |home, app| {
        let root = home.join("data/node");
        let legacy = home.join("legacy");
        let folder = legacy.join("app/nodejs/v14.0.0");
        let bin = folder.join("bin/node");
        fs::create_dir_all(bin.parent().unwrap()).unwrap();
        fs::write(&bin, "#!/bin/sh\necho v14.0.0\n").unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
        fs::create_dir_all(legacy.join("env")).unwrap();
        for target in [&folder, &folder.join("bin")] {
            symlink(target, legacy.join("env/node")).unwrap();
            let list = call(app, "node.ext.localVersions", json!({}));
            assert_eq!(
                list["versions"],
                json!([{"version":"14.0.0","bin":bin,"removalIdentity":null}])
            );
            assert_eq!(list["legacyCurrent"], json!(bin));
            assert_eq!(list["legacyBinding"], true);
            fs::remove_file(legacy.join("env/node")).unwrap();
        }
        assert_eq!(call(app, "node.ext.currentNodeTool", json!({})), "default");
        assert_eq!(
            call(app, "node.ext.currentNodeTool", json!({"tool":"fnm"})),
            "fnm"
        );
        assert_eq!(call(app, "node.ext.currentNodeTool", json!({})), "fnm");
        assert!(
            app.request("node.ext.currentNodeTool", r#"{"tool":"node"}"#)
                .is_err()
        );
        assert_eq!(
            error(app, "node.download", json!({"version":"24.14.0"})),
            "catalog"
        );
        let cache = root.join("cache");
        fs::create_dir_all(&cache).unwrap();
        let path = cache.join("allVersion.json");
        fs::write(&path, r#"["24.14.0","16.1.0","14.0.0"]"#).unwrap();
        let rows = call(app, "node.catalog", json!({}));
        assert_eq!(rows[2]["installed"], true);
        assert_eq!(rows[2]["managed"], false);
        fs::remove_file(&path).unwrap();
        assert_eq!(call(app, "node.catalog", json!({})), rows);
        assert_eq!(
            error(app, "node.download", json!({"version":"../24.14.0"})),
            "catalog"
        );
        assert_eq!(
            error(
                app,
                "node.uninstall",
                json!({"version":"14.0.0","confirmed":true})
            ),
            "ownership"
        );
        assert!(bin.is_file());
        let foreign = root.join("nodejs/v24.14.0");
        symlink(&folder, &foreign).unwrap();
        assert!(
            app.request("node.download", r#"{"version":"24.14.0"}"#)
                .is_err()
        );
        assert!(
            app.request(
                "node.uninstall",
                r#"{"version":"24.14.0","confirmed":true,"removalIdentity":"forged"}"#
            )
            .is_err()
        );
        assert!(bin.is_file());
        fs::rename(legacy.join("app/nodejs"), legacy.join("app/previous")).unwrap();
        fs::write(legacy.join("app/nodejs"), "foreign").unwrap();
        assert_eq!(
            call(app, "node.ext.localVersions", json!({}))["warnings"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            call(app, "node.catalog", json!({}))
                .as_array()
                .unwrap()
                .len(),
            3
        );
    });
}

fn wait(app: &AppContext, version: &str) -> Value {
    let start = Instant::now();
    loop {
        let p = call(
            app,
            "node.ext.versionProgress",
            json!({"version":version,"cancel":false}),
        );
        if !matches!(
            p["state"].as_str(),
            Some("downloading" | "verifying" | "installing")
        ) {
            eprintln!("{version} {p}");
            return p;
        }
        assert!(start.elapsed() < Duration::from_secs(660));
        std::thread::sleep(Duration::from_millis(120));
    }
}

#[test]
#[ignore = "official macOS Node prebuilt, requires nodejs.org"]
fn official_archive_and_receipt() {
    isolated("official_archive_and_receipt", |home, app| {
        let v = "24.14.0";
        let second = "22.14.0";
        let root = home.join("data/node");
        let cache = root.join("cache/node-24.14.0.tar.xz");
        let file = home.join("data/node/nodejs/v24.14.0/bin/node");
        let rows = call(app, "node.catalog", json!({}));
        assert!(rows.as_array().unwrap().iter().any(|r| r["version"] == v));
        eprintln!("{} versions", rows.as_array().unwrap().len());
        let scan = || {
            call(
                app,
                "application.installed",
                json!({"mode":"load","targets":[{"module":"node","dirs":[]}]}),
            )
        };
        let absent = || {
            !scan()[0]["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["bin"] == json!(file))
        };
        assert!(absent());
        if let Some(archive) = env::var_os("FLYENV_TEST_NODE_ARCHIVE") {
            fs::copy(archive, &cache).unwrap();
        } else {
            fs::write(&cache, b"corrupt").unwrap();
        }
        let install = || call(app, "node.download", json!({"version":v}));
        let remove = |id: &Value| json!({"version":v,"confirmed":true,"removalIdentity":id});
        install();
        assert_eq!(error(app, "node.download", json!({"version":v})), "busy");
        call(app, "node.download", json!({"version":second}));
        assert_eq!(error(app, "node.cancel", json!({})), "ambiguous");
        call(
            app,
            "node.ext.versionProgress",
            json!({"version":second,"cancel":true}),
        );
        assert_eq!(wait(app, second)["state"], "cancelled");
        assert_eq!(wait(app, v)["state"], "installed");
        let metadata = fs::metadata(&cache).unwrap();
        assert!(metadata.len() > 1_000_000);
        let bin = file.parent().unwrap();
        for name in ["node", "npm", "npx", "corepack"] {
            let out = Command::new(bin.join(name))
                .arg("--version")
                .env("PATH", bin)
                .env("COREPACK_ENABLE_NETWORK", "0")
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{name}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            eprintln!("{name} {}", String::from_utf8_lossy(&out.stdout).trim());
        }
        let local = || call(app, "node.ext.localVersions", json!({}))["versions"][0].clone();
        let id = local()["removalIdentity"].clone();
        assert!(id.is_string());
        let scanned = scan();
        assert!(
            scanned[0]["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["bin"] == json!(file) && r["version"] == v && r["source"] == "FlyEnv"),
            "{scanned}"
        );
        let update = |enabled: bool| {
            let env = call(app, "application.commandEnvironment", json!({}));
            assert_eq!(env["isolated"], true);
            call(
                app,
                "application.setCommandPath",
                json!({"module":"node","bin":file,"enabled":enabled,"revision":env["revision"],"confirmed":false}),
            )
        };
        assert_eq!(update(true)["managed"], json!([file]));
        assert_eq!(error(app, "node.uninstall", remove(&id)), "inUse");
        assert_eq!(update(false)["managed"], json!([]));
        call(app, "node.uninstall", remove(&id));
        assert!(!file.exists() && absent());
        install();
        assert_eq!(wait(app, v)["state"], "installed");
        assert_eq!(
            metadata.modified().unwrap(),
            cache.metadata().unwrap().modified().unwrap()
        );
        let new = local()["removalIdentity"].clone();
        assert_ne!(id, new);
        assert_eq!(error(app, "node.uninstall", remove(&id)), "ownership");
        assert!(file.exists());
        call(app, "node.uninstall", remove(&new));
        assert_eq!(fs::read_dir(root.join("nodejs")).unwrap().count(), 0);
    });
}
