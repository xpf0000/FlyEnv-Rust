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
