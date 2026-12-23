//! Exercise two real embedded PHP engines through the production registry.
#![cfg(unix)]

#[path = "support/caddy.rs"]
mod caddy_fixture;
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
        .set_read_timeout(Some(Duration::from_secs(8)))
        .unwrap();
    write!(
        connection,
        "GET {path} HTTP/1.0\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut result = String::new();
    connection
        .read_to_string(&mut result)
        .unwrap_or_else(|e| panic!("HTTP {path}: {e}; got {result}"));
    result
}

#[test]
#[ignore = "requires installed FrankenPHP binaries supplied by FLYENV_TEST_FRANKENPHP_BINS"]
fn embedded_php_versions_share_no_service_state_or_journal_with_caddy() {
    let bins: Vec<_> = env::split_paths(&env::var_os("FLYENV_TEST_FRANKENPHP_BINS").unwrap())
        .map(|bin| bin.canonicalize().unwrap())
        .collect();
    assert_eq!(bins.len(), 2);
    let dirs: Vec<_> = bins.iter().map(|bin| bin.parent().unwrap()).collect();
    let home = tempfile::tempdir().unwrap();
    let root = home.path().canonicalize().unwrap();
    let app = AppContext::open(root.clone()).unwrap();
    let rows = call(&app, "frankenphp.scan", json!({"dirs":dirs}));
    let row = |bin: &PathBuf| {
        rows.as_array()
            .unwrap()
            .iter()
            .find(|r| r["bin"] == json!(bin))
            .unwrap()
    };
    let save_selection = |bin: &PathBuf| {
        call(
            &app,
            "frankenphpPreferences.save",
            json!({"dirs":dirs,"selected":bin,"notes":{}}),
        )
    };
    save_selection(&bins[0]);
    let config = call(&app, "frankenphp.configRead", json!({}));
    let caddy = call(&app, "caddy.configRead", json!({}));
    assert_ne!(config["path"], caddy["path"]);
    let caddy_bin = PathBuf::from(
        env::var_os("FLYENV_TEST_CADDY_BIN").expect("supply a real Caddy for the coexistence test"),
    )
    .canonicalize()
    .unwrap();
    let caddy_dirs = json!([caddy_bin.parent().unwrap()]);
    call(&app, "caddy.scan", json!({"dirs":caddy_dirs}));
    call(
        &app,
        "caddyPreferences.save",
        json!({"dirs":caddy_dirs,"selected":caddy_bin,"notes":{}}),
    );
    let caddy_port = TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let caddy = call(
        &app,
        "caddy.configSave",
        json!({"text":caddy_fixture::http_site(&caddy,caddy_port),"revision":caddy["revision"]}),
    );
    let other_owner = call(&app, "caddy.start", json!({"bin":caddy_bin}));
    assert!(http(caddy_port, "/").contains("FlyEnv Caddy"));
    let port = TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let text = config["text"]
        .as_str()
        .unwrap()
        .replace(":8181", &format!(":{port}"));
    let saved = call(
        &app,
        "frankenphp.configSave",
        json!({"text":text,"revision":config["revision"]}),
    );
    assert_eq!(
        call(&app, "frankenphp.check", json!({"bin":bins[0]}))["output"],
        format!("127.0.0.1:{port}")
    );
    let mut first_pid = None;
    for (index, bin) in bins.iter().enumerate() {
        let running = call(&app, "frankenphp.start", json!({"bin":bin}));
        assert_eq!(running["state"], "running");
        if index == 0 {
            first_pid = running["pid"].as_u64();
            assert_eq!(
                app.request(
                    "frankenphp.startVersion",
                    &json!({"bin":bins[1]}).to_string()
                )
                .unwrap_err()
                .code,
                "inUse"
            );
            let running = call(&app, "frankenphp.status", json!({}));
            assert_eq!(running["pid"].as_u64(), first_pid);
            let occupied = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            let changed = text.replace(
                &format!(":{port}"),
                &format!(":{}", occupied.local_addr().unwrap().port()),
            );
            let draft = call(
                &app,
                "frankenphp.configSave",
                json!({"text":changed,"revision":saved["revision"]}),
            );
            assert_eq!(
                app.request(
                    "frankenphp.restartSaved",
                    &json!({"bin":bin,"generation":running["generation"]}).to_string()
                )
                .unwrap_err()
                .code,
                "listen"
            );
            assert_eq!(call(&app, "frankenphp.status", json!({})), running);
            call(
                &app,
                "frankenphp.configSave",
                json!({"text":text,"revision":draft["revision"]}),
            );
        } else {
            save_selection(bin);
            assert_ne!(first_pid, running["pid"].as_u64());
        }
        let item = row(bin);
        let release = item["version"].as_str().unwrap();
        let php = item["components"]["php"].as_str().unwrap();
        let caddy_version = item["components"]["caddy"].as_str().unwrap();
        let content = http(port, "/index.php");
        assert!(
            content.contains(" 200 ") && content.ends_with(&format!("PHP {php} · frankenphp\n")),
            "{content}"
        );
        let test = root.join("frankenphp/www/streams.php");
        std::fs::write(test, "<?php file_put_contents('php://stdout', 'verified stdout\\n'); file_put_contents('php://stderr', 'verified stderr\\n'); echo PHP_SAPI;").unwrap();
        assert!(http(port, "/streams.php").ends_with("frankenphp"));
        for (stream, needle) in [("out", "verified stdout"), ("error", "verified stderr")] {
            let kind = format!("{stream}:{release}");
            let log = call(&app, "frankenphp.logs", json!({"kind":kind}));
            assert!(
                log["path"]
                    .as_str()
                    .unwrap()
                    .ends_with(&format!("frankenphp-{release}-start-{stream}.log"))
            );
            assert!(log["text"].as_str().unwrap().contains(needle), "{log}");
            call(&app, "frankenphp.logClear", json!({"kind":kind}));
            assert!(
                call(&app, "frankenphp.logs", json!({"kind":kind}))["text"]
                    .as_str()
                    .unwrap()
                    .is_empty()
            );
        }
        eprintln!(
            "FrankenPHP {release}, PHP {php}, Caddy {caddy_version}, SAPI frankenphp, pid {}, HTTP {port}",
            running["pid"]
        );
        assert_eq!(call(&app, "caddy.status", json!({})), other_owner);
        assert!(http(caddy_port, "/").contains("FlyEnv Caddy"));
    }
    assert!(root.join("frankenphp/frankenphp.log").is_file());
    assert_eq!(call(&app, "caddy.configRead", json!({})), caddy);
    app.shutdown().unwrap();
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, caddy_port)).is_err());
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
}
