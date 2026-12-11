#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    net::TcpListener,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::Duration,
};

fn call(app: &AppContext, op: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(op, &args.to_string())
            .unwrap_or_else(|e| panic!("{op} {e}")),
    )
    .unwrap()
}
fn api(port: u16, method: &str, path: &str, body: Option<Value>) -> Value {
    let mut cmd = Command::new("/usr/bin/curl");
    cmd.args([
        "-q",
        "--noproxy",
        "*",
        "--silent",
        "--show-error",
        "--fail",
        "--max-time",
        "5",
        "-u",
        "guest:guest",
        "-X",
        method,
    ]);
    if let Some(body) = body {
        cmd.args([
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            &body.to_string(),
        ]);
    }
    cmd.arg(format!("http://127.0.0.1:{port}/api/{path}"));
    let mut last = String::new();
    for _ in 0..20 {
        let r = cmd.output().unwrap();
        if r.status.success() {
            return if r.stdout.is_empty() {
                Value::Null
            } else {
                serde_json::from_slice(&r.stdout).unwrap()
            };
        }
        last = String::from_utf8_lossy(&r.stderr).into();
        thread::sleep(Duration::from_millis(150));
    }
    panic!("{method} {path} {last}")
}
fn external_epmd() -> Vec<u8> {
    Command::new("/usr/sbin/lsof")
        .args(["-nP", "-iTCP:4369", "-sTCP:LISTEN", "-Fp"])
        .output()
        .unwrap()
        .stdout
}
fn configure(app: &AppContext, text: &str) {
    let rev = call(app, "rabbitmq.configRead", json!({}))["revision"].clone();
    call(
        app,
        "rabbitmq.configSave",
        json!({"revision":rev,"text":text}),
    );
}
fn stop(app: &AppContext) {
    call(app, "rabbitmq.stop", json!({}));
}
#[test]
#[ignore = "requires a local installed RabbitMQ/Erlang distribution and macOS lsof"]
fn private_node_survives_conflicts_restart_and_app_reopen() {
    let server =
        PathBuf::from(env::var_os("FLYENV_RABBITMQ_SERVER").expect("FLYENV_RABBITMQ_SERVER"))
            .canonicalize()
            .unwrap();
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path().join("data");
    let broken = fixture.path().join("fail");
    let sbin = broken.join("sbin");
    fs::create_dir_all(&sbin).unwrap();
    std::os::unix::fs::symlink(
        server.parent().unwrap().parent().unwrap().join("plugins"),
        broken.join("plugins"),
    )
    .unwrap();
    let bad = sbin.join("rabbitmq-server");
    fs::write(
        &bad,
        "#!/bin/sh\necho 'controlled launcher failure' >&2\nexit 47\n",
    )
    .unwrap();
    let ctl = sbin.join("rabbitmqctl");
    fs::write(
        &ctl,
        format!(
            "#!/bin/sh\nexec \"{}\" \"$@\"\n",
            server.with_file_name("rabbitmqctl").display()
        ),
    )
    .unwrap();
    for f in [&bad, &ctl] {
        fs::set_permissions(f, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let dirs = json!([server.parent(), sbin]);
    let scan = |app: &AppContext| {
        let rows = call(app, "rabbitmq.scan", json!({"dirs":dirs}));
        for bin in [&server, &bad] {
            assert!(
                rows.as_array()
                    .unwrap()
                    .iter()
                    .any(|r| r["bin"] == json!(bin.canonicalize().unwrap())),
                "{rows}"
            )
        }
    };
    let mut app = AppContext::open(root.clone()).unwrap();
    scan(&app);
    call(
        &app,
        "rabbitmqPreferences.save",
        json!({"selected":server,"notes":{},"dirs":dirs}),
    );
    let guards: Vec<_> = (0..4)
        .map(|_| TcpListener::bind(("127.0.0.1", 0)).unwrap())
        .collect();
    let ports: Vec<_> = guards
        .iter()
        .map(|s| s.local_addr().unwrap().port())
        .collect();
    let [epmd, amqp, dist, web] = ports[..] else {
        unreachable!()
    };
    let before = external_epmd();
    let doc = call(&app, "rabbitmq.configRead", json!({}));
    let template = call(&app, "rabbitmq.configDefault", json!({}));
    assert_eq!(doc["text"], template);
    let text = template
        .as_str()
        .unwrap()
        .replace("=14369", &format!("={epmd}"))
        .replace("=5672", &format!("={amqp}"))
        .replace("=25672", &format!("={dist}"))
        .replace("=15672", &format!("={web}"));
    configure(&app, &text);
    drop(guards);
    let start = |app: &AppContext, bin: &Path| call(app, "rabbitmq.start", json!({"bin":bin}));
    let p1 = start(&app, &server)["pid"].clone();
    assert_eq!(
        call(&app, "rabbitmq.ext.webUrl", json!({})),
        format!("http://127.0.0.1:{web}/")
    );
    let queue = "queues/%2F/flyenv-proof";
    api(
        web,
        "PUT",
        queue,
        Some(json!({"durable":true,"arguments":{"x-queue-type":"classic"}})),
    );
    assert_eq!(
        api(
            web,
            "POST",
            "exchanges/%2F/amq.default/publish",
            Some(
                json!({"properties":{"delivery_mode":2},"routing_key":"flyenv-proof","payload":"stored fixture","payload_encoding":"string"})
            )
        )["routed"],
        true
    );
    for port in [amqp, web, epmd, dist] {
        let blocker = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        configure(
            &app,
            &text.replace(
                &format!("={port}\n"),
                &format!("={}\n", blocker.local_addr().unwrap().port()),
            ),
        );
        let e = app
            .request("rabbitmq.restart", &json!({"bin":server}).to_string())
            .unwrap_err();
        assert_eq!(e.code, "listen", "{e}");
        assert_eq!(call(&app, "rabbitmq.status", json!({}))["pid"], p1);
    }
    configure(&app, &text);
    let e = app
        .request(
            "rabbitmq.start",
            &json!({"bin":bad.canonicalize().unwrap()}).to_string(),
        )
        .unwrap_err();
    assert!(e.message.contains("Restored prior RabbitMQ"), "{e}");
    assert!(e.message.contains("controlled launcher failure"), "{e}");
    let p2 = call(&app, "rabbitmq.status", json!({}))["pid"].clone();
    assert_ne!(p2, p1);
    assert_eq!(api(web, "GET", queue, None)["durable"], true);
    let node = api(web, "GET", "overview", None);
    assert_eq!(node["node"], "rabbit@localhost");
    stop(&app);
    for p in &ports {
        assert!(TcpListener::bind(("127.0.0.1", *p)).is_ok(), "port {p}");
    }
    drop(app);
    app = AppContext::open(root).unwrap();
    scan(&app);
    let p3 = start(&app, &server)["pid"].clone();
    assert_ne!(p3, p2);
    let get = api(
        web,
        "POST",
        &format!("{queue}/get"),
        Some(json!({"count":1,"ackmode":"ack_requeue_false","encoding":"auto"})),
    );
    assert_eq!(get[0]["payload"], "stored fixture");
    app.shutdown().unwrap();
    for p in &ports {
        assert!(TcpListener::bind(("127.0.0.1", *p)).is_ok(), "port {p}");
    }
    assert_eq!(external_epmd(), before);
    eprintln!(
        "RabbitMQ {} node {} ports {ports:?} PID {p1} -> {p2} -> {p3}; external epmd {:?} preserved",
        node["rabbitmq_version"],
        node["node"],
        String::from_utf8_lossy(&before)
    );
}

#[test]
#[ignore = "requires a local installed RabbitMQ/Erlang distribution and macOS lsof"]
fn epmd_loss_preserves_first_failure_and_log_clear_checks_the_displayed_file() {
    let bin = PathBuf::from(env::var_os("FLYENV_RABBITMQ_SERVER").unwrap())
        .canonicalize()
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let app = AppContext::open(root.path().to_owned()).unwrap();
    let dirs = json!([bin.parent()]);
    call(&app, "rabbitmq.scan", json!({"dirs":dirs}));
    call(
        &app,
        "rabbitmqPreferences.save",
        json!({"selected":bin,"notes":{},"dirs":dirs}),
    );
    let reserved: Vec<_> = (0..4)
        .map(|_| TcpListener::bind(("127.0.0.1", 0)).unwrap())
        .collect();
    let ports: Vec<_> = reserved
        .iter()
        .map(|s| s.local_addr().unwrap().port())
        .collect();
    let original = call(&app, "rabbitmq.configRead", json!({}));
    let text = [14369, 5672, 25672, 15672].into_iter().zip(&ports).fold(
        original["text"].as_str().unwrap().to_owned(),
        |s, (old, new)| s.replace(&format!("={old}\n"), &format!("={new}\n")),
    );
    configure(&app, &text);
    drop(reserved);
    let foreign = external_epmd();
    let started = call(&app, "rabbitmq.start", json!({"bin":bin}));
    let broker = started["pid"].as_u64().unwrap() as u32;
    let home = root.path().join("rabbitmq/home");
    let cookie = home.join(".erlang.cookie");
    let original_cookie = fs::read(&cookie).unwrap();
    let mode = fs::metadata(&cookie).unwrap().permissions().mode() & 0o777;
    let home_mode = fs::metadata(&home).unwrap().permissions().mode() & 0o777;
    for (file, previous, invalid) in [(&cookie, mode, 0o644), (&home, home_mode, 0o777)] {
        fs::set_permissions(file, fs::Permissions::from_mode(invalid)).unwrap();
        for route in ["rabbitmq.check", "rabbitmq.restart"] {
            let bad = app
                .request(route, &json!({"bin":bin}).to_string())
                .unwrap_err();
            assert_eq!(bad.code, "cookie", "{route} {bad}");
        }
        assert_eq!(
            call(&app, "rabbitmq.status", json!({}))["pid"],
            started["pid"]
        );
        assert_eq!(
            api(ports[3], "GET", "overview", None)["node"],
            "rabbit@localhost"
        );
        assert!(
            fs::read(&cookie).unwrap() == original_cookie,
            "Existing cookie bytes changed"
        );
        assert_eq!(
            fs::metadata(file).unwrap().permissions().mode() & 0o777,
            invalid
        );
        fs::set_permissions(file, fs::Permissions::from_mode(previous)).unwrap();
    }
    for valid in [0o400, 0o600] {
        fs::set_permissions(&cookie, fs::Permissions::from_mode(valid)).unwrap();
        call(&app, "rabbitmq.check", json!({"bin":bin}));
    }
    fs::set_permissions(&cookie, fs::Permissions::from_mode(mode)).unwrap();
    let generation = call(&app, "rabbitmq.status", json!({}))["generation"].clone();
    let run = root.path().join("rabbitmq/runtime");
    let receipts: Vec<_> = fs::read_dir(run)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|p| {
            fs::read_to_string(p.join("broker.pid"))
                .ok()
                .is_some_and(|s| s.trim() == broker.to_string())
        })
        .collect();
    assert_eq!(receipts.len(), 1);
    let epmd = fs::read_to_string(receipts[0].join("epmd.pid"))
        .unwrap()
        .trim()
        .parse::<u32>()
        .unwrap();
    assert!(epmd > 1 && epmd != broker && ports[0] != 4369);
    // Tie the temporary EPMD receipt to its own connected socket before terminating it.
    let proof = flyenv_core::web_panel::owned_connection(epmd, ports[0]).unwrap();
    assert!(
        Command::new("/bin/kill")
            .args(["-KILL", &epmd.to_string()])
            .status()
            .unwrap()
            .success()
    );
    drop(proof);
    let until = std::time::Instant::now() + Duration::from_secs(25);
    loop {
        let state = call(&app, "rabbitmq.status", json!({}));
        assert_eq!(state["generation"], generation);
        if state["state"] == "error" {
            assert_eq!(state["error"], "Private RabbitMQ EPMD exited");
            assert!(state["pid"].is_null(), "{state}");
            assert_eq!(call(&app, "rabbitmq.status", json!({})), state);
            break;
        }
        assert!(std::time::Instant::now() < until, "{state}");
        thread::sleep(Duration::from_millis(35));
    }
    for port in &ports {
        assert!(TcpListener::bind(("127.0.0.1", *port)).is_ok(), "{port}");
    }
    assert_eq!(external_epmd(), foreign);
    let new = call(&app, "rabbitmq.start", json!({"bin":bin}));
    assert_ne!(new["generation"], generation);
    assert_ne!(new["pid"], started["pid"]);
    assert!(new["error"].is_null());
    api(ports[3], "GET", "overview", None);
    stop(&app);
    let target = call(&app, "rabbitmq.ext.documentTarget", json!({"bin":bin}));
    let kind = &target["logKind"];
    let old = call(&app, "rabbitmq.logs", json!({"kind":kind}));
    let log = Path::new(old["path"].as_str().unwrap());
    assert!(log.starts_with(root.path().canonicalize().unwrap()) && log.is_file());
    let saved = log.with_extension("previous");
    fs::rename(log, &saved).unwrap();
    let previous = fs::read(&saved).unwrap();
    assert!(!previous.is_empty());
    fs::write(log, "replacement").unwrap();
    let clear = |cursor: &Value| {
        app.request(
            "rabbitmq.logClear",
            &json!({"kind":kind,"expectedId":cursor["id"]}).to_string(),
        )
    };
    assert_eq!(clear(&old["cursor"]).unwrap_err().code, "conflict");
    assert_eq!(fs::read(log).unwrap(), b"replacement");
    let current = call(&app, "rabbitmq.logs", json!({"kind":kind}));
    assert_ne!(old["cursor"]["id"], current["cursor"]["id"]);
    clear(&current["cursor"]).unwrap();
    assert_eq!(fs::metadata(log).unwrap().len(), 0);
    assert_eq!(fs::read(saved).unwrap(), previous);
    assert_eq!(external_epmd(), foreign);
    app.shutdown().unwrap();
    eprintln!(
        "Private EPMD {epmd} loss: BEAM {broker} exited, generation {generation} kept its first failure; new PID {}, ports {ports:?}, foreign {foreign:?}. Stale clear rejected.",
        new["pid"]
    );
}
