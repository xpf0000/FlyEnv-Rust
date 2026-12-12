//! Real supervised service, private Homebrew fixture and actual terminal sessions.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    net::TcpListener,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    process::Command,
    thread,
    time::{Duration, Instant},
};

#[test]
#[ignore = "Needs a real etcd server in FLYENV_BREW_TEST_ETCD"]
fn package_changes_and_service_starts_guard_the_same_cellar() {
    const CHILD: &str = "FLYENV_ISOLATED_BREW_GUARD";
    let Some(root) = env::var_os(CHILD) else {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        fs::write(root.join("isolated-test"), "").unwrap();
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/server-catalog/manager.py");
        fs::copy(fixture, root.join("brew")).unwrap();
        fs::set_permissions(root.join("brew"), fs::Permissions::from_mode(0o700)).unwrap();
        let status = Command::new(env::current_exe().unwrap())
            .args([
                "--ignored",
                "--nocapture",
                "--exact",
                "package_changes_and_service_starts_guard_the_same_cellar",
            ])
            .env(CHILD, &root)
            .env("HOME", &root)
            .env("FLYENV_DATA_ROOT", root.join("legacy"))
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .status()
            .unwrap();
        assert!(status.success());
        return;
    };
    let root = PathBuf::from(root);
    assert!(root.join("isolated-test").is_file());
    let bin = root.join("Cellar/etcd/3.6/bin/etcd");
    let other = root.join("Cellar-copy/bin/etcd");
    for dest in [&bin, &other] {
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::copy(env::var_os("FLYENV_BREW_TEST_ETCD").unwrap(), dest).unwrap();
    }
    let app = AppContext::open(root.join("data")).unwrap();
    let call = |route: &str, args: Value| {
        app.request(route, &args.to_string())
            .map(|s| serde_json::from_str::<Value>(&s).unwrap())
    };
    let catalog = call("nginx.packageCatalog", json!({"source":"brew"})).unwrap();
    assert_eq!(catalog["program"]["path"], json!(root.join("brew")));
    let install = || {
        call(
            "terminal.catalogOpen",
            json!({"module":"nginx","key":"brew:install:nginx",
        "target":{"source":"brew","action":"install","name":"nginx","version":"1.28.0","managerPath":root.join("brew")},
        "confirmed":true,"resumeOnly":false,"cols":80,"rows":24}),
        )
    };
    let api = TcpListener::bind("127.0.0.1:0").unwrap();
    let peer = TcpListener::bind("127.0.0.1:0").unwrap();
    let doc = call("etcd.configRead", json!({})).unwrap();
    let yaml = doc["text"]
        .as_str()
        .unwrap()
        .replace("2379", &api.local_addr().unwrap().port().to_string())
        .replace("2380", &peer.local_addr().unwrap().port().to_string());
    call(
        "etcd.configSave",
        json!({"revision":doc["revision"],"text":yaml}),
    )
    .unwrap();
    call("etcd.scan", json!({"dirs":[bin.parent(),other.parent()]})).unwrap();
    drop((api, peer));
    let running = call("etcd.startVersion", json!({"bin":bin})).unwrap();
    assert_eq!(running["state"], "running");
    eprintln!("owned member PID {} under private Cellar", running["pid"]);
    let result = install();
    if let Ok(session) = &result {
        call("terminal.close", json!({"id":session["id"]})).unwrap();
    }
    assert_eq!(result.unwrap_err().code, "serviceInUse");
    for module in [Value::Null, json!("nginx")] {
        let err = call(
            "terminal.open",
            json!({"module":module,"action":"uninstall","key":"legacy-check","confirmed":true}),
        )
        .unwrap_err();
        assert_eq!(err.code, "serviceInUse");
        assert!(err.message.contains("Stop running services"), "{err}");
    }
    assert!(
        !fs::read_to_string(root.join("calls"))
            .unwrap()
            .contains("brew uninstall ")
    );
    assert!(
        !fs::read_to_string(root.join("calls"))
            .unwrap()
            .contains("brew install ")
    );
    assert_eq!(
        call("etcd.status", json!({})).unwrap()["pid"],
        running["pid"]
    );
    call("etcd.stopVersion", json!({"bin":bin})).unwrap();
    // A zero exit after Ctrl+C is still a cancellation. Until the handler
    // actually exits, both Cellar users and other mutations must stay out.
    let wait_for = |marker: &str| {
        let until = Instant::now() + Duration::from_secs(15);
        while !root.join(marker).exists() {
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(25));
        }
    };
    fs::write(root.join("cancel-test"), "").unwrap();
    let canceled = install().unwrap();
    let id = &canceled["id"];
    wait_for("cancel-ready");
    call("terminal.write", json!({"id":id,"data":"\x03"})).unwrap();
    wait_for("canceling");
    let pending = call("terminal.read", json!({"id":id})).unwrap();
    assert_eq!(pending["canceled"], true);
    assert_eq!(pending["finished"], false);
    assert!(pending["code"].is_null());
    assert_eq!(
        call("etcd.startVersion", json!({"bin":bin}))
            .unwrap_err()
            .code,
        "packageInUse"
    );
    assert_eq!(
        call(
            "terminal.open",
            json!({"action":"uninstall","key":"legacy-check","confirmed":true})
        )
        .unwrap_err()
        .message,
        "terminal.brew_busy"
    );
    fs::remove_file(root.join("cancel-test")).unwrap();
    let outcome = call("terminal.close", json!({"id":id})).unwrap();
    assert_eq!(outcome["code"], 0);
    assert_eq!(outcome["canceled"], true);
    assert!(!root.join("brew-nginx").exists());
    // Language project commands have no registered service bin, even when
    // a shell or a runtime path appears in the saved project.
    let project = root.join("project");
    fs::create_dir(&project).unwrap();
    let list = call("node.ext.projects", json!({})).unwrap();
    let saved = call("node.ext.saveProject", json!({
        "revision":list["revision"], "project":{
            "id":"","comment":"private project","path":project,"binBin":"","binVersion":"","binPath":"",
            "isService":true,"commandType":"command","runCommand":"exec /bin/sleep 60","runFile":"",
            "projectPort":3000,"additionalProjectPorts":[],"configPath":[],"logPath":[],"pidPath":"",
            "isSudo":false,"envVarType":"none","envVar":"","envFile":"","runInTerminal":false
        }
    })).unwrap();
    let id = json!({"id":saved["items"][0]["id"]});
    let child = call("node.ext.projectStart", id.clone()).unwrap();
    assert_eq!(child["state"], "running");
    let rejected = install();
    if let Ok(session) = &rejected {
        call("terminal.close", json!({"id":session["id"]})).unwrap();
    }
    assert_eq!(rejected.unwrap_err().code, "serviceInUse");
    assert_eq!(
        call("node.ext.projectStatuses", json!({})).unwrap()[0]["pid"],
        child["pid"]
    );
    call("node.ext.projectStop", id.clone()).unwrap();
    fs::write(root.join("pause"), "").unwrap();
    let session = install().unwrap();
    wait_for("waiting");
    assert_eq!(install().unwrap()["id"], session["id"]);
    for language in ["node", "java", "golang", "python", "bun", "deno"] {
        let path = format!("{language}.ext.projectStart");
        assert_eq!(call(&path, id.clone()).unwrap_err().code, "packageInUse");
        // Keep this request undispatchable even if the package admission check regresses.
        let terminal = format!("{language}.ext.projectTerminal");
        let stale = json!({"id":id["id"],"revision":"stale"});
        assert_eq!(call(&terminal, stale).unwrap_err().code, "packageInUse");
    }
    for op in ["start", "startVersion", "restart", "restartSaved"] {
        let err = call(&format!("etcd.{op}"), json!({"bin":bin,"generation":0})).unwrap_err();
        assert_eq!(err.code, "packageInUse", "{op}: {err}");
    }
    assert_eq!(
        call("etcd.startVersion", json!({"bin":other})).unwrap()["state"],
        "running"
    );
    call("etcd.stopVersion", json!({"bin":other})).unwrap();
    fs::remove_file(root.join("pause")).unwrap();
    let until = Instant::now() + Duration::from_secs(15);
    loop {
        let status = call("terminal.read", json!({"id":session["id"]})).unwrap();
        if status["finished"] == true {
            assert_eq!(status["code"], 0);
            assert_eq!(status["canceled"], false);
            break;
        }
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(25));
    }
    call("terminal.close", json!({"id":session["id"]})).unwrap();
    assert_eq!(
        call("etcd.startVersion", json!({"bin":bin})).unwrap()["state"],
        "running"
    );
    app.shutdown().unwrap();
}
