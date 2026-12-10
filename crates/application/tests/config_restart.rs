//! Real service controls use an isolated prefix and a free loopback port.
#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::Arc,
    time::{Duration, Instant},
};

fn call(app: &AppContext, op: &str, args: Value) -> Value {
    serde_json::from_str(&app.request(op, &args.to_string()).unwrap()).unwrap()
}

fn until(mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !ready() {
        assert!(Instant::now() < deadline, "service state did not change");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn request(port: u16, path: &str) -> TcpStream {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    write!(stream, "GET {path} HTTP/1.0\r\nHost: localhost\r\n\r\n").unwrap();
    stream
}

#[test]
#[ignore = "requires an installed nginx executable"]
fn saved_restarts_preserve_the_owned_master_boundary_on_stop_failure_and_shutdown() {
    let root = tempfile::tempdir().unwrap();
    let app = Arc::new(AppContext::open(root.path().into()).unwrap());
    let bin = call(&app, "nginx.scan", json!({}))[0]["bin"].clone();
    assert!(bin.is_string());
    let port = TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let upstream = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    upstream.set_nonblocking(true).unwrap();
    let original = call(&app, "nginx.configRead", json!({}));
    let text = original["text"]
        .as_str()
        .unwrap()
        .replace(":18088", &format!(":{port}"))
        .replace(
            "location / {",
            &format!(
                "location = /hold {{ proxy_pass http://{}; }}\n        location / {{",
                upstream.local_addr().unwrap()
            ),
        );
    let save = |text: &str, file: &Value| {
        call(
            &app,
            "nginx.configSave",
            json!({"text":text,"revision":file["revision"]}),
        )
    };
    let first_file = save(&text, &original);
    let first = call(&app, "nginx.start", json!({"bin": bin}));
    let guarded = |state: &Value| json!({"bin":bin,"generation":state["generation"]}).to_string();
    let read_body = || {
        let mut response = String::new();
        request(port, "/").read_to_string(&mut response).unwrap();
        response
    };
    assert!(read_body().ends_with("FlyEnv Native PoC\n"));
    let invalid = save("unknown_directive;\n", &first_file);
    assert_eq!(
        app.request("nginx.restartSaved", &guarded(&first))
            .unwrap_err()
            .code,
        "nginx"
    );
    assert_eq!(call(&app, "nginx.status", json!({}))["pid"], first["pid"]);
    assert_eq!(
        call(&app, "nginx.configRead", json!({}))["text"],
        invalid["text"]
    );
    let updated = text.replace("FlyEnv Native PoC", "Updated");
    let written = save(&updated, &invalid);
    let next: Value =
        serde_json::from_str(&app.request("nginx.restartSaved", &guarded(&first)).unwrap())
            .unwrap();
    assert_ne!(next["pid"], first["pid"]);
    assert_ne!(next["generation"], first["generation"]);
    assert_eq!(
        call(&app, "nginx.configRead", json!({}))["revision"],
        written["revision"]
    );
    assert!(read_body().ends_with("Updated\n"));
    assert_eq!(
        app.request("nginx.restartSaved", &guarded(&first))
            .unwrap_err()
            .code,
        "superseded"
    );
    assert_eq!(
        app.request("nginx.restartSaved", &json!({"bin":bin}).to_string())
            .unwrap_err()
            .code,
        "argument"
    );

    let begin_drain = |service: &Value| {
        let downstream = request(port, "/hold");
        let mut held = None;
        until(|| {
            held = upstream.accept().ok();
            held.is_some()
        });
        let args = guarded(service);
        let owner = app.clone();
        let restart = std::thread::spawn(move || owner.request("nginx.restartSaved", &args));
        until(|| call(&app, "nginx.status", json!({}))["state"] == "stopping");
        (downstream, held.unwrap().0, restart)
    };
    let (downstream, held, restart) = begin_drain(&next);
    let stop = {
        let app = app.clone();
        std::thread::spawn(move || call(&app, "nginx.stop", json!({})))
    };
    until(|| call(&app, "nginx.status", json!({}))["generation"] != next["generation"]);
    drop(held);
    drop(downstream);
    assert_eq!(restart.join().unwrap().unwrap_err().code, "superseded");
    assert_eq!(stop.join().unwrap()["state"], "stopped");
    assert_eq!(
        app.request("nginx.restartSaved", &guarded(&next))
            .unwrap_err()
            .code,
        "superseded"
    );
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
    let active = call(&app, "nginx.start", json!({"bin":bin}));
    let occupied = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let bad_port = updated.replace(
        &format!(":{port};"),
        &format!(":{};", occupied.local_addr().unwrap().port()),
    );
    let persisted = save(&bad_port, &written);
    let failure = app
        .request("nginx.restartSaved", &guarded(&active))
        .unwrap_err();
    assert_eq!(failure.code, "portInUse");
    assert_eq!(call(&app, "nginx.status", json!({}))["state"], "error");
    assert_eq!(
        call(&app, "nginx.configRead", json!({}))["text"],
        persisted["text"]
    );
    assert!(TcpStream::connect(occupied.local_addr().unwrap()).is_ok());
    save(&updated, &persisted);
    let running = call(&app, "nginx.start", json!({"bin":bin}));
    let (downstream, held, restart) = begin_drain(&running);
    let shutdown = {
        let owner = app.clone();
        std::thread::spawn(move || owner.shutdown())
    };
    until(|| {
        app.request("nginx.status", "{}")
            .is_err_and(|error| error.code == "closing")
    });
    drop(held);
    drop(downstream);
    assert_eq!(restart.join().unwrap().unwrap_err().code, "closing");
    shutdown.join().unwrap().unwrap();
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
    assert!(TcpStream::connect(occupied.local_addr().unwrap()).is_ok());
}
