//! Exercise two real foreground Caddy installations through the production registry.
#![cfg(unix)]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env,
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    path::PathBuf,
    time::Duration,
};

fn call(app: &AppContext, route: &str, args: Value) -> Value {
    let response = app
        .request(route, &args.to_string())
        .unwrap_or_else(|error| panic!("{route}: {error}"));
    serde_json::from_str(&response).unwrap()
}

fn http(port: u16, path: &str) -> String {
    let mut connection = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    connection
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    write!(
        connection,
        "GET {path} HTTP/1.0\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut result = String::new();
    connection.read_to_string(&mut result).unwrap();
    result
}

#[test]
#[ignore = "requires two real Caddy binaries in FLYENV_TEST_CADDY_BINS"]
fn foreground_versions_keep_one_config_and_preserve_live_http_on_conflict() {
    let bins: Vec<PathBuf> = env::split_paths(&env::var_os("FLYENV_TEST_CADDY_BINS").unwrap())
        .map(|path| path.canonicalize().unwrap())
        .collect();
    assert_eq!(bins.len(), 2);
    let dirs: Vec<_> = bins.iter().map(|bin| bin.parent().unwrap()).collect();
    let directory = tempfile::tempdir().unwrap();
    let root = directory
        .path()
        .canonicalize()
        .unwrap()
        .join("data with spaces");
    let context = AppContext::open(root.clone()).unwrap();
    let select = |app: &AppContext, bin: &PathBuf| {
        call(
            app,
            "caddyPreferences.save",
            json!({"selected":bin,"dirs":dirs,"notes":{}}),
        );
    };
    let scan = |app: &AppContext| call(app, "caddy.scan", json!({"dirs":dirs}));
    let rows = scan(&context);
    for bin in &bins {
        assert!(
            rows.as_array()
                .unwrap()
                .iter()
                .any(|row| row["bin"] == json!(bin))
        );
    }
    let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let reserved = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let conflict_port = reserved.local_addr().unwrap().port();
    select(&context, &bins[0]);
    let original = call(&context, "caddy.configRead", json!({}));
    let factory = call(&context, "caddy.configDefault", json!({}));
    assert_eq!(original["text"], factory);
    let contents = original["text"]
        .as_str()
        .unwrap()
        .replace(":8180", &format!(":{port}"));
    let saved = call(
        &context,
        "caddy.configSave",
        json!({"text":contents,"revision":original["revision"]}),
    );
    assert!(
        context
            .request(
                "caddy.configSave",
                &json!({"text":contents,"revision":original["revision"]}).to_string()
            )
            .is_err()
    );
    assert!(
        context
            .request(
                "caddy.configSave",
                &json!({
                    "text":contents.replace("bind 127.0.0.1", "bind 0.0.0.0"),
                    "revision":saved["revision"]
                })
                .to_string()
            )
            .is_err()
    );
    assert_eq!(
        call(&context, "caddy.check", json!({"bin":bins[0]}))["output"],
        format!("127.0.0.1:{port}")
    );
    let running = call(&context, "caddy.start", json!({"bin":bins[0]}));
    assert_eq!(running["state"], "running");
    assert!(http(port, "/").ends_with("<h1>FlyEnv Caddy</h1>\n"));
    assert!(http(port, "/isolated-missing").contains(" 404 "));
    assert!(
        context
            .request("caddy.stopVersion", &json!({"bin":bins[1]}).to_string())
            .is_err()
    );
    let conflict = contents.replace(&format!(":{port}"), &format!(":{conflict_port}"));
    let staged = call(
        &context,
        "caddy.configSave",
        json!({"text":conflict,"revision":saved["revision"]}),
    );
    assert_eq!(
        context
            .request(
                "caddy.restartSaved",
                &json!({"bin":bins[0],"generation":running["generation"]}).to_string()
            )
            .unwrap_err()
            .code,
        "listen"
    );
    assert_eq!(call(&context, "caddy.status", json!({})), running);
    assert!(http(port, "/").contains("FlyEnv Caddy"));
    drop(reserved);

    let edited = contents.replace("\tfile_server", "\trespond \"Caddy saved configuration\"");
    call(
        &context,
        "caddy.configSave",
        json!({"text":edited,"revision":staged["revision"]}),
    );
    let restarted = call(
        &context,
        "caddy.restartSaved",
        json!({"bin":bins[0],"generation":running["generation"]}),
    );
    assert_ne!(restarted["pid"], running["pid"]);
    assert!(http(port, "/").ends_with("Caddy saved configuration"));
    select(&context, &bins[1]);
    let switched = call(&context, "caddy.start", json!({"bin":bins[1]}));
    assert_eq!(switched["bin"], json!(bins[1]));
    assert_ne!(switched["pid"], restarted["pid"]);
    assert!(http(port, "/").ends_with("Caddy saved configuration"));
    let log = call(&context, "caddy.logs", json!({"kind":"error"}));
    assert!(log["text"].as_str().unwrap().contains("/isolated-missing"));
    context.shutdown().unwrap();
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
    drop(context);

    let reopened = AppContext::open(root).unwrap();
    scan(&reopened);
    assert_eq!(
        call(&reopened, "caddyPreferences.get", json!({}))["selected"],
        json!(bins[1])
    );
    assert_eq!(
        call(&reopened, "caddy.configRead", json!({}))["text"],
        edited
    );
    assert_eq!(
        call(&reopened, "caddy.start", json!({"bin":bins[1]}))["state"],
        "running"
    );
    assert!(http(port, "/").ends_with("Caddy saved configuration"));
    reopened.shutdown().unwrap();
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
}
