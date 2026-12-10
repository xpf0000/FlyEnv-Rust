#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{env, path::PathBuf};

fn call(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}
fn bins() -> [PathBuf; 2] {
    ["FLYENV_TEST_MONGODB_7", "FLYENV_TEST_MONGODB_8"].map(|n| {
        PathBuf::from(env::var_os(n).unwrap())
            .canonicalize()
            .unwrap()
    })
}

#[test]
#[ignore = "requires two real MongoDB server installations"]
fn installed_query_detects_both_real_servers_and_restores_explicit_preference() {
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path().join("data");
    let bins = bins();
    let dirs = bins.iter().map(|b| b.parent().unwrap()).collect::<Vec<_>>();
    let a = AppContext::open(data.clone()).unwrap();
    assert!(!data.join("mongodb").exists());
    assert_eq!(
        call(&a, "mongodbPreferences.get", json!({}))["selected"],
        ""
    );
    let rows = call(
        &a,
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"mongodb","dirs":dirs}]}),
    );
    assert_eq!(rows[0]["state"], "ready");
    for b in &bins {
        assert!(
            rows[0]["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["bin"] == b.to_str().unwrap())
        );
    }
    call(
        &a,
        "mongodbPreferences.save",
        json!({"selected":bins[1],"dirs":dirs,"notes":{}}),
    );
    a.shutdown().unwrap();
    drop(a);
    let reopened = AppContext::open(data).unwrap();
    assert_eq!(
        call(&reopened, "mongodbPreferences.get", json!({}))["selected"],
        bins[1].to_str().unwrap()
    );
    reopened.shutdown().unwrap();
}

fn select(app: &AppContext, bins: &[PathBuf; 2], idx: usize) {
    let dirs = bins.iter().map(|b| b.parent().unwrap()).collect::<Vec<_>>();
    call(
        app,
        "mongodbPreferences.save",
        json!({"dirs":dirs,"notes":{},"selected":bins[idx]}),
    );
}
fn query(shell: &PathBuf, home: &std::path::Path, port: u16, value: &str, insert: bool) {
    let mut command = if let Some(node) = env::var_os("FLYENV_TEST_MONGOSH_NODE") {
        let mut c = std::process::Command::new(node);
        c.arg(shell);
        c
    } else {
        std::process::Command::new(shell)
    };
    let init = if insert {
        format!("db.records.insertOne({{_id:'owner',value:'{value}'}});")
    } else {
        String::new()
    };
    let js = format!(
        "{init}print(JSON.stringify([db.adminCommand({{ping:1}}).ok,db.records.findOne({{_id:'owner'}}).value]))"
    );
    let out = command
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home)
        .env("MONGOSH_DISABLE_TELEMETRY", "1")
        .args([
            "--quiet",
            "--norc",
            &format!("mongodb://127.0.0.1:{port}/fixture?serverSelectionTimeoutMS=3000"),
            "--eval",
            &js,
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "mongosh failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        format!("[1,\"{value}\"]")
    );
}

#[test]
#[ignore = "requires real mongod 7 and 8 plus mongosh"]
fn private_documents_service_protocol_and_persistence() {
    use std::{
        fs,
        net::{Ipv4Addr, TcpListener, TcpStream},
    };
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path().join("app data");
    let root = data.join("mongodb");
    let home = tmp.path().join("home");
    fs::create_dir(&home).unwrap();
    let bins = bins();
    let shell = PathBuf::from(env::var_os("FLYENV_TEST_MONGOSH").unwrap());
    let app = AppContext::open(data).unwrap();
    assert_eq!(
        app.request("mongodb.configRead", "{}").unwrap_err().code,
        "selection"
    );
    let dirs = bins.iter().map(|b| b.parent().unwrap()).collect::<Vec<_>>();
    call(&app, "mongodb.scan", json!({"dirs":dirs}));
    let free = || {
        TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    };
    let ports = [free(), free()];
    let mut kinds = vec![];
    let mut docs = vec![];
    for (idx, bin) in bins.iter().enumerate() {
        select(&app, &bins, idx);
        let target = call(&app, "mongodb.ext.documentTarget", json!({"bin":bin}));
        let series = target["series"].as_str().unwrap();
        assert_eq!(series, ["7.0", "8.2"][idx]);
        let args = json!({"target":target["kind"]});
        let file = call(&app, "mongodb.configRead", args.clone());
        assert_eq!(file["text"], call(&app, "mongodb.configDefault", args));
        let text = format!("{}  port: {}\n", file["text"].as_str().unwrap(), ports[idx]);
        assert!(app.request("mongodb.configSave",&json!({"text":text.replace("127.0.0.1, ::1", "0.0.0.0"),"revision":file["revision"]}).to_string()).is_err());
        let saved = call(
            &app,
            "mongodb.configSave",
            json!({"text":text,"revision":file["revision"]}),
        );
        let check = call(&app, "mongodb.check", json!({"bin":bin}));
        assert!(
            check["output"]
                .as_str()
                .unwrap()
                .contains(&ports[idx].to_string())
        );
        if idx == 0 {
            let foreign = std::process::id().to_string();
            fs::write(root.join("mongodb.pid"), &foreign).unwrap();
            assert_eq!(
                app.request("mongodb.start", &json!({"bin":bin}).to_string())
                    .unwrap_err()
                    .code,
                "inUse"
            );
            assert_eq!(
                fs::read_to_string(root.join("mongodb.pid")).unwrap(),
                foreign
            );
            fs::remove_file(root.join("mongodb.pid")).unwrap();
        }
        if idx == 0 {
            let occupied = TcpListener::bind((Ipv4Addr::LOCALHOST, ports[0])).unwrap();
            assert!(
                app.request("mongodb.start", &json!({"bin":bin}).to_string())
                    .is_err()
            );
            assert!(occupied.local_addr().is_ok());
            drop(occupied);
        }
        let running = call(&app, "mongodb.start", json!({"bin":bin}));
        assert_eq!(running["state"], "running");
        let actual = fs::read_to_string(root.join("mongodb.pid")).unwrap();
        assert_eq!(actual.trim(), running["pid"].as_u64().unwrap().to_string());
        query(&shell, &home, ports[idx], series, true);
        assert!(
            app.log_file_for_reveal("mongodb", target["kind"].as_str().unwrap())
                .unwrap()
                .is_file()
        );
        call(&app, "mongodb.stop", json!({}));
        assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, ports[idx])).is_err());
        assert!(!root.join("mongodb.pid").exists());
        assert!(
            root.join(format!("data-{series}"))
                .join("WiredTiger")
                .is_file()
        );
        let actual_log = call(&app, "mongodb.logs", json!({"kind":target["kind"]}));
        assert!(actual_log["text"].as_str().is_some_and(|s| !s.is_empty()));
        assert_eq!(
            call(&app, "mongodb.logClear", json!({"kind":target["kind"]}))["text"],
            ""
        );
        assert_eq!(
            fs::metadata(actual_log["path"].as_str().unwrap())
                .unwrap()
                .len(),
            0
        );
        kinds.push(target["kind"].clone());
        docs.push(saved);
    }
    assert!(
        app.request(
            "mongodb.configSave",
            &json!({"text":docs[0]["text"],"revision":docs[0]["revision"]}).to_string()
        )
        .is_err()
    );
    assert!(
        app.request("mongodb.logClear", &json!({"kind":kinds[0]}).to_string())
            .is_err()
    );
    for (idx, bin) in bins.iter().enumerate() {
        select(&app, &bins, idx);
        call(&app, "mongodb.start", json!({"bin":bin}));
        query(&shell, &home, ports[idx], ["7.0", "8.2"][idx], false);
        if idx == 0 {
            call(&app, "mongodb.restart", json!({"bin":bin}));
            query(&shell, &home, ports[idx], "7.0", false);
            call(&app, "mongodb.stop", json!({}));
        }
    }
    app.shutdown().unwrap();
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, ports[1])).is_err());
}

#[test]
#[ignore = "requires a real MongoDB server and a second verified installation"]
fn invalid_restart_preserves_running_owner_and_a_changed_selection_cancels_relaunch() {
    use std::{
        fs,
        net::{Ipv4Addr, TcpListener},
        process::Command,
        thread,
        time::{Duration, Instant},
    };
    let tmp = tempfile::tempdir().unwrap();
    let app = AppContext::open(tmp.path().join("data")).unwrap();
    let bins = bins();
    let dirs = bins.iter().map(|b| b.parent().unwrap()).collect::<Vec<_>>();
    call(&app, "mongodb.scan", json!({"dirs":dirs}));
    select(&app, &bins, 0);
    let doc = call(&app, "mongodb.configRead", json!({}));
    let file = PathBuf::from(doc["path"].as_str().unwrap());
    let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let valid = format!("{}  port: {port}\n", doc["text"].as_str().unwrap());
    call(
        &app,
        "mongodb.configSave",
        json!({"text":valid,"revision":doc["revision"]}),
    );
    let start = call(&app, "mongodb.start", json!({"bin":bins[0]}));
    fs::write(&file, "storage:\n  dbPath: /outside\n").unwrap();
    assert!(
        app.request("mongodb.restart", &json!({"bin":bins[0]}).to_string())
            .is_err()
    );
    assert_eq!(call(&app, "mongodb.status", json!({}))["pid"], start["pid"]);
    fs::write(&file, &valid).unwrap();
    let pid = start["pid"].as_u64().unwrap().to_string();
    let signal = |sig: &str| {
        assert!(
            Command::new("/bin/kill")
                .args([sig, &pid])
                .status()
                .unwrap()
                .success()
        )
    };
    signal("-STOP");
    thread::scope(|s| {
        let handle =
            s.spawn(|| app.request("mongodb.restart", &json!({"bin":bins[0]}).to_string()));
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut stopping = false;
        while Instant::now() < deadline {
            if call(&app, "mongodb.status", json!({}))["state"] == "stopping" {
                stopping = true;
                break;
            }
            thread::sleep(Duration::from_millis(15));
        }
        if stopping {
            select(&app, &bins, 1);
        }
        signal("-CONT");
        assert!(stopping);
        assert_eq!(handle.join().unwrap().unwrap_err().code, "superseded");
    });
    assert!(call(&app, "mongodb.status", json!({}))["pid"].is_null());
    app.shutdown().unwrap();
}
