//! Production routes and PTYs, with isolated package manager executables.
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
fn frankenphp_package_rows() {
    const CHILD: &str = "FLYENV_ISOLATED_FRANKENPHP_PACKAGES";
    let Some(prefix) = env::var_os(CHILD) else {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        fs::write(root.join("isolated-test"), "").unwrap();
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/server-catalog/manager.py");
        {
            let name = "brew";
            fs::copy(&fixture, root.join(name)).unwrap();
            fs::set_permissions(root.join(name), fs::Permissions::from_mode(0o700)).unwrap();
        }
        let status = Command::new(env::current_exe().unwrap())
            .args(["--exact", "frankenphp_package_rows"])
            .env(CHILD, &root)
            .env("HOME", &root)
            .env("FLYENV_DATA_ROOT", root.join("legacy"))
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .status()
            .unwrap();
        assert!(status.success());
        return;
    };
    let root = Path::new(&prefix);
    assert!(root.join("isolated-test").is_file());
    let app = AppContext::open(root.join("data")).unwrap();
    let call = |route: &str, args: Value| {
        app.request(route, &args.to_string())
            .map(|s| serde_json::from_str::<Value>(&s).unwrap())
    };
    let row = |source: &str| {
        let catalog = call("frankenphp.packageCatalog", json!({"source":source})).unwrap();
        assert_eq!(catalog["program"]["path"], json!(root.join(source)));
        assert_eq!(catalog["rows"].as_array().unwrap().len(), 1);
        catalog["rows"][0].clone()
    };
    let open = |source: &str, action: &str, item: &Value, resume: bool| {
        let name = item["name"].as_str().unwrap();
        call(
            "terminal.catalogOpen",
            json!({"module":"frankenphp","key":format!("{source}:{action}:{name}"),
            "target":{"source":source,"action":action,"name":name,"version":item["version"],"managerPath":root.join(source)},
            "confirmed":!resume,"resumeOnly":resume,"cols":80,"rows":24}),
        )
    };
    let wait = |test: &dyn Fn() -> bool| {
        let until = Instant::now() + Duration::from_secs(10);
        while !test() {
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(25));
        }
    };
    let finish = |session: Value| {
        let args = json!({"id":session["id"]});
        wait(&|| call("terminal.read", args.clone()).unwrap()["finished"] == true);
        call("terminal.close", args).unwrap()
    };

    let query = || call("frankenphp.packageCatalog", json!({"source":"brew"}));
    assert!(call("frankenphp.packageCatalog", json!({"source":"port"})).is_err());
    assert_eq!(query().unwrap_err().code, "tapMissing");
    let tap = json!({"name":"dunglas/frankenphp","version":""});
    assert!(
        open(
            "brew",
            "tap",
            &json!({"name":"other/tap","version":""}),
            false
        )
        .is_err()
    );
    assert_eq!(finish(open("brew", "tap", &tap, false).unwrap())["code"], 0);
    fs::write(root.join("untrusted"), "").unwrap();
    assert!(query().unwrap_err().message.contains("untrusted tap"));
    assert!(
        !fs::read_to_string(root.join("calls"))
            .unwrap()
            .contains("brew trust")
    );
    fs::remove_file(root.join("untrusted")).unwrap();
    fs::write(root.join("franken-restricted"), "").unwrap();
    let restricted = row("brew");
    assert_eq!(restricted["name"], "dunglas/frankenphp/frankenphp");
    assert_eq!(restricted["trustRequired"], true);
    assert_eq!(restricted["installationKnown"], false);
    assert_eq!(
        finish(open("brew", "trust", &restricted, false).unwrap())["code"],
        0
    );
    assert_eq!(
        finish(open("brew", "trust", &restricted, false).unwrap())["code"],
        0
    );
    let item = row("brew");
    assert_eq!(item["name"], "dunglas/frankenphp/frankenphp");
    assert!(item.get("trustRequired").is_none());
    let install = |resume| open("brew", "install", &item, resume);
    fs::write(root.join("cancel-test"), "").unwrap();
    let session = install(false).unwrap();
    wait(&|| root.join("cancel-ready").exists());
    assert_eq!(install(true).unwrap()["id"], session["id"]);
    call("terminal.write", json!({"id":session["id"],"data":"\x03"})).unwrap();
    wait(&|| root.join("canceling").exists());
    fs::remove_file(root.join("cancel-test")).unwrap();
    assert_eq!(finish(session)["canceled"], true);
    assert!(!root.join("brew-frankenphp").exists());
    assert_eq!(finish(install(false).unwrap())["code"], 0);
    assert_eq!(row("brew")["installed"], json!(["1.12.2"]));
    assert_eq!(install(false).unwrap_err().code, "catalogChanged");
    assert_eq!(
        finish(open("brew", "uninstall", &item, false).unwrap())["code"],
        0
    );
    assert_eq!(row("brew")["installed"], json!([]));
    let calls = fs::read_to_string(root.join("calls")).unwrap();

    assert!(calls.contains("brew uninstall --formula --verbose dunglas/frankenphp/frankenphp"));
    assert_eq!(
        calls
            .matches("brew trust --formula dunglas/frankenphp/frankenphp")
            .count(),
        2
    );
    assert_eq!(calls.matches("brew tap dunglas/frankenphp").count(), 1);
    assert!(!calls.contains("brew search"));
    app.shutdown().unwrap();
}

#[test]
fn localized_defaults_preserve_existing_files_and_stale_revisions() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let app = AppContext::open(root.clone()).unwrap();
    let call = |method: &str, body: Value| {
        let data = app.request(method, &body.to_string()).unwrap();
        serde_json::from_str::<Value>(&data).unwrap()
    };
    let mut original = call("settings.get", json!({}));
    assert_eq!(original["locale"], "en");
    original["locale"] = json!("zh-CN");
    call("settings.save", original.clone());
    let data = root.join("frankenphp");
    let file = call("frankenphp.configRead", json!({}));
    let text = file["text"].as_str().unwrap();
    assert!(text.contains("线程") && text.contains("vhost/frankenphp/*"));
    assert!(!text.contains("8181"));
    let backup = data.join("Caddyfile.default");
    assert_eq!(fs::read_to_string(&backup).unwrap(), text);
    let saved = call(
        "frankenphp.configSave",
        json!({"revision":file["revision"],"text":"# 手改"}),
    );
    assert_ne!(saved["revision"], file["revision"]);
    assert!(
        app.request(
            "frankenphp.configSave",
            &json!({"revision":file["revision"],"text":"stale"}).to_string()
        )
        .is_err()
    );
    fs::remove_file(&backup).unwrap();
    original["locale"] = json!("en");
    call("settings.save", original);
    assert_eq!(call("frankenphp.configRead", json!({}))["text"], "# 手改");
    assert!(!backup.exists());
    let main = data.join("Caddyfile");
    fs::remove_file(&main).unwrap();
    let target = root.join("unrelated");
    fs::write(&target, "safe").unwrap();
    std::os::unix::fs::symlink(&target, &backup).unwrap();
    assert!(app.request("frankenphp.configRead", "{}").is_err());
    assert_eq!(fs::read_to_string(target).unwrap(), "safe");
    assert!(!main.exists());
}

#[test]
fn discovery_retries_failed_probes_and_invalidates_on_replacement() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let dir = root.join("test tools");
    fs::create_dir(&dir).unwrap();
    let bin = dir.join("frankenphp");
    let counter = dir.join("calls");
    let write = |version: &str| {
        let staged = dir.join("next");
        fs::write(&staged,format!("#!/bin/sh\ntest \"$1\" = --version || exit 2\necho probe >> calls\necho 'FrankenPHP v{version} (Homebrew) PHP 8.5.5 Caddy v2.11.2' >&2\ntest ! -f broken\n")).unwrap();
        fs::set_permissions(&staged, fs::Permissions::from_mode(0o755)).unwrap();
        fs::rename(staged, &bin).unwrap();
    };
    let scan = |app: &AppContext| {
        let rows = app
            .request("frankenphp.scan", &json!({"dirs":[dir,dir]}).to_string())
            .unwrap();
        let data: Vec<Value> = serde_json::from_str(&rows).unwrap();
        data.into_iter()
            .filter(|v| v["bin"] == json!(bin))
            .collect::<Vec<_>>()
    };
    let count = || fs::read_to_string(&counter).unwrap().lines().count();
    let open = || AppContext::open(root.join("data")).unwrap();
    write("1.12.2");
    fs::write(dir.join("broken"), "").unwrap();
    let app = open();
    assert!(scan(&app).is_empty());
    fs::remove_file(dir.join("broken")).unwrap();
    let rows = scan(&app);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["version"], "1.12.2");
    assert_eq!(rows[0]["components"]["php"], "8.5.5");
    assert_eq!(count(), 2);
    app.shutdown().unwrap();
    drop(app);
    let fresh = open();
    assert_eq!(scan(&fresh), rows);
    assert_eq!(count(), 2);
    write("1.12.3");
    assert_eq!(scan(&fresh)[0]["version"], "1.12.3");
    assert_eq!(count(), 3);
}

#[test]
fn log_preparation_limits_legacy_writes_to_the_assigned_suffix() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let logs = root.join("vhost/logs");
    fs::create_dir_all(&logs).unwrap();
    let unrelated = logs.join("my.caddy.log");
    let target = logs.join("my.frankenphp.log");
    let backup = logs.join("my.previous-1.frankenphp.log");
    for path in [&target, &unrelated, &backup] {
        fs::write(path, "preserve").unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o400)).unwrap();
    }
    let app = AppContext::open(root.clone()).unwrap();
    assert!(app.request("frankenphp.configRead", "{}").is_err());
    assert!(!root.join("frankenphp/Caddyfile").exists());
    fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).unwrap();
    app.request("frankenphp.configRead", "{}").unwrap();
    for path in [&target, &unrelated, &backup] {
        assert_eq!(fs::read_to_string(path).unwrap(), "preserve");
    }
    assert_eq!(fs::read_dir(logs).unwrap().count(), 3);
}

#[test]
fn export_frankenphp_drafts_preserves_sources_and_cleans_failed_destinations() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let app = AppContext::open(base.join("app")).unwrap();
    app.request("frankenphp.configRead", "{}").unwrap();
    let main = base.join("app/frankenphp/Caddyfile");
    let backup = main.with_extension("default");
    let before = fs::read_to_string(&main).unwrap();
    let source = base.join("Input.conf");
    let draft = format!("# 站点\n{before}");
    fs::write(&source, &draft).unwrap();
    let imported = app.import_config_snapshot(&source).unwrap();
    assert_eq!(draft, imported);
    let separate = base.join("另存目录");
    fs::create_dir(&separate).unwrap();
    for dir in [&base, &separate] {
        let dest = dir.join("Caddyfile-custom.conf");
        app.export_config_snapshot(&dest, &imported).unwrap();
        assert_eq!(fs::read_to_string(&dest).unwrap(), draft);
        let changed = format!("# next\n{draft}");
        app.export_config_snapshot(&dest, &changed).unwrap();
        assert_eq!(fs::read_to_string(&dest).unwrap(), changed);
        let linked = dir.join("linked.conf");
        std::os::unix::fs::symlink(&source, &linked).unwrap();
        let entries = || fs::read_dir(dir).unwrap().count();
        let n = entries();
        assert!(app.export_config_snapshot(&linked, &changed).is_err());
        assert!(
            app.export_config_snapshot(&dir.join("x".repeat(260)), &changed)
                .is_err()
        );
        assert_eq!(entries(), n);
    }
    for path in [&main, &backup] {
        assert!(app.export_config_snapshot(path, &draft).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), before);
    }
    assert_eq!(fs::read_to_string(source).unwrap(), draft);
}

#[test]
fn default_reads_are_passive_and_only_a_missing_main_initializes_the_pair() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap().join("Native 数据");
    let app = AppContext::open(root.clone()).unwrap();
    let call =
        |method: &str| serde_json::from_str::<Value>(&app.request(method, "{}").unwrap()).unwrap();
    let dir = root.join("frankenphp");
    let main = dir.join("Caddyfile");
    let backup = dir.join("Caddyfile.default");
    assert!(call("frankenphp.configDefault").is_null());
    assert!(!main.exists() && !backup.exists());
    fs::create_dir_all(&dir).unwrap();
    fs::write(&backup, "# saved copy").unwrap();
    assert_eq!(call("frankenphp.configDefault"), "# saved copy");
    assert!(!main.exists());
    let expected = include_str!("../../modules/caddy/src/frankenphp.Caddyfile")
        .replace("##LOG_FILE##", dir.join("frankenphp.log").to_str().unwrap())
        .replace(
            "##VHOST-DIR##",
            root.join("vhost/frankenphp").to_str().unwrap(),
        );
    assert_eq!(call("frankenphp.configRead")["text"], expected);
    assert_eq!(fs::read_to_string(&main).unwrap(), expected);
    assert_eq!(fs::read_to_string(&backup).unwrap(), expected);
    assert!(
        !expected
            .lines()
            .any(|line| line.trim_start().starts_with("num_threads "))
    );
    fs::write(&main, "").unwrap();
    fs::remove_file(&backup).unwrap();
    assert_eq!(call("frankenphp.configRead")["text"], "");
    assert!(call("frankenphp.configDefault").is_null());
    assert!(!backup.exists());
    fs::write(&backup, "# replacement").unwrap();
    fs::remove_file(&main).unwrap();
    assert_eq!(call("frankenphp.configDefault"), "# replacement");
    assert!(!main.exists());
    assert_eq!(fs::read_to_string(backup).unwrap(), "# replacement");
}
