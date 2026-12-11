//! Opt-in real native service. The TCP ports, data root and logs are owned by this test.
#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    time::Duration,
};
fn call(app: &AppContext, op: &str, value: Value) -> Value {
    serde_json::from_str(
        &app.request(&format!("memcached.{op}"), &value.to_string())
            .unwrap_or_else(|e| panic!("{op}: {e}")),
    )
    .unwrap()
}
fn request(port: u16, bytes: &[u8]) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    stream.write_all(bytes).unwrap();
    stream.write_all(b"quit\r\n").unwrap();
    let mut out = String::new();
    stream.read_to_string(&mut out).unwrap();
    out
}
fn free_port() -> u16 {
    TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}
fn scan(app: &AppContext, bin: &Path) -> Value {
    let rows:Value=serde_json::from_str(&app.request("application.installed",&json!({"mode":"refresh","targets":[{"module":"memcached","dirs":[bin.parent().unwrap()]}]}).to_string()).unwrap()).unwrap();
    rows[0]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["bin"] == json!(bin))
        .unwrap()
        .clone()
}
#[test]
#[ignore = "FLYENV_MEMCACHED_BIN must name an existing native server"]
fn foreground_owner_checks_pid_command_protocol_and_restart_conflicts() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("private data");
    let bin = PathBuf::from(env::var_os("FLYENV_MEMCACHED_BIN").unwrap())
        .canonicalize()
        .unwrap();
    let app = AppContext::open(root.clone()).unwrap();
    let row = scan(&app, &bin);
    let cfgroot = root.join("memcached");
    let prefs = app.request("memcachedPreferences.get", "{}").unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&prefs).unwrap()["selected"],
        ""
    );
    let info = call(&app, "ext.documentTarget", json!({"bin":bin}));
    assert_eq!(info["version"], row["version"]);
    assert_eq!(info["port"], 11211);
    assert!(
        app.request(
            "memcached.configRead",
            &json!({"target":info["kind"]}).to_string()
        )
        .is_err()
    );
    app.request(
        "memcachedPreferences.save",
        &json!({"selected":bin,"dirs":[bin.parent()],"notes":{}}).to_string(),
    )
    .unwrap();
    let cfg = call(&app, "configRead", json!({"target":info["kind"]}));
    assert_eq!(
        call(&app, "configDefault", json!({"target":info["kind"]})),
        cfg["text"]
    );
    for kind in ["stdoutKind", "stderrKind"] {
        assert_eq!(
            call(&app, "logs", json!({"kind":info[kind]}))["exists"],
            false
        );
    }
    let text = cfg["text"].as_str().unwrap();
    let port = free_port();
    let options = text.replace("-p 11211", &format!("-p {port}"));
    let save = |cfg: &Value, text: &str| {
        call(
            &app,
            "configSave",
            json!({"text":text,"revision":cfg["revision"]}),
        )
    };
    let saved = save(&cfg, &options);
    assert!(
        app.request(
            "memcached.configSave",
            &json!({"text":text,"revision":cfg["revision"]}).to_string()
        )
        .is_err()
    );
    assert!(
        app.request(
            "memcached.configSave",
            &json!({"text":"-d","revision":saved["revision"]}).to_string()
        )
        .is_err()
    );
    let status = call(&app, "start", json!({"bin":bin}));
    assert_eq!(status["state"], "running");
    assert_eq!(
        call(&app, "ext.documentTarget", json!({}))["runningPort"],
        port
    );
    assert!(request(port, b"stats\r\n").contains(&format!("STAT pid {}\r\n", status["pid"])));
    assert_eq!(
        request(port, b"set probe 0 0 3\r\n123\r\nget probe\r\n"),
        "STORED\r\nVALUE probe 0 3\r\n123\r\nEND\r\n"
    );
    let foreign = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let occupied = foreign.local_addr().unwrap().port();
    let rejected = save(&saved, &text.replace("-p 11211", &format!("-p {occupied}")));
    assert!(
        app.request(
            "memcached.restartSaved",
            &json!({"bin":bin,"generation":status["generation"]}).to_string()
        )
        .is_err()
    );
    assert_eq!(call(&app, "status", json!({})), status);
    assert!(request(port, b"get probe\r\n").contains("123"));
    let journal = call(&app, "logs", json!({"kind":info["stderrKind"]}));
    assert!(journal["text"].as_str().unwrap().contains("get probe"));
    assert!(
        Path::new(journal["path"].as_str().unwrap()).starts_with(cfgroot.canonicalize().unwrap())
    );
    call(&app, "logClear", json!({"kind":info["stderrKind"]}));
    request(port, b"delete probe\r\n");
    assert!(
        call(&app, "logs", json!({"kind":info["stderrKind"]}))["text"]
            .as_str()
            .unwrap()
            .contains("delete probe")
    );
    save(&rejected, &options);
    call(
        &app,
        "restartSaved",
        json!({"bin":bin,"generation":status["generation"]}),
    );
    assert_eq!(request(port, b"get probe\r\n"), "END\r\n");
    app.shutdown().unwrap();
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
    drop(app);
    let app = AppContext::open(root).unwrap();
    scan(&app, &bin);
    assert_eq!(
        call(&app, "configRead", json!({"target":info["kind"]}))["text"],
        options
    );
    call(&app, "startVersion", json!({"bin":bin}));
    assert_eq!(
        request(port, b"version\r\n"),
        format!("VERSION {}\r\n", row["version"].as_str().unwrap())
    );
    let outside = tmp.path().join("unrelated");
    fs::write(&outside, "other process").unwrap();
    assert!(
        app.request("memcached.stopVersion", &json!({"bin":outside}).to_string())
            .is_err()
    );
    assert_eq!(request(port, b"get missing\r\n"), "END\r\n");
    call(&app, "stopVersion", json!({"bin":bin}));
    assert_eq!(fs::read_to_string(outside).unwrap(), "other process");
}
