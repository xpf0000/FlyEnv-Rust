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
    let switched = call(&context, "caddy.start", json!({"bin":bins[1]}));
    assert_eq!(switched["bin"], json!(bins[1]));
    assert_ne!(switched["pid"], restarted["pid"]);
    assert!(http(port, "/").ends_with("Caddy saved configuration"));
    assert_eq!(
        call(&context, "caddyPreferences.get", json!({}))["selected"],
        json!(bins[0])
    );
    select(&context, &bins[1]);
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

#[test]
#[ignore = "requires two real Caddy binaries in FLYENV_TEST_CADDY_BINS"]
fn late_bind_failure_restores_the_previous_snapshot_and_reports_when_recovery_is_blocked() {
    use std::{
        fs,
        os::unix::fs::{PermissionsExt, symlink},
        path::Path,
        thread,
        time::Instant,
    };
    let bins: Vec<_> = env::split_paths(&env::var_os("FLYENV_TEST_CADDY_BINS").unwrap())
        .map(|bin| bin.canonicalize().unwrap())
        .collect();
    assert_eq!(bins.len(), 2);
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let candidate = base.join("candidate");
    fs::create_dir(&candidate).unwrap();
    symlink(&bins[1], candidate.join("engine")).unwrap();
    let gate = candidate.join("launching");
    let release = candidate.join("release");
    let gated = candidate.join("caddy");
    fs::write(
        &gated,
        r#"#!/bin/sh
dir=${0%/caddy}
if [ "$1" = run ] && [ -f "$dir/armed" ]; then
    : > "$dir/launching"
    while [ ! -f "$dir/release" ]; do sleep 0.01; done
fi
exec "$dir/engine" "$@"
"#,
    )
    .unwrap();
    fs::set_permissions(&gated, fs::Permissions::from_mode(0o700)).unwrap();
    let dirs = [
        bins[0].parent().unwrap(),
        bins[1].parent().unwrap(),
        candidate.as_path(),
    ];
    let app = AppContext::open(base.join("data")).unwrap();
    let records = call(&app, "caddy.scan", json!({"dirs":dirs}));
    assert!(
        records
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["bin"] == json!(gated))
    );
    call(
        &app,
        "caddyPreferences.save",
        json!({"selected":bins[0],"dirs":dirs,"notes":{}}),
    );
    let original = call(&app, "caddy.configRead", json!({}));
    let unused = || {
        TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    };
    let before = unused();
    let target = unused();
    assert_ne!(before, target);
    let contents = original["text"]
        .as_str()
        .unwrap()
        .replace(":8180", &format!(":{before}"));
    let saved = call(
        &app,
        "caddy.configSave",
        json!({"text":contents,"revision":original["revision"]}),
    );
    let first = call(&app, "caddy.start", json!({"bin":bins[0]}));
    let staged = contents
        .replace(&format!(":{before}"), &format!(":{target}"))
        .replace("file_server", "respond new-engine");
    call(
        &app,
        "caddy.configSave",
        json!({"text":staged,"revision":saved["revision"]}),
    );

    assert_eq!(
        app.request("caddy.startVersion", &json!({"bin":bins[1]}).to_string())
            .unwrap_err()
            .code,
        "inUse"
    );
    assert_eq!(call(&app, "caddy.status", json!({}))["pid"], first["pid"]);
    assert!(http(before, "/").contains("FlyEnv Caddy"));
    let wait_for_gate = |path: &Path| {
        let deadline = Instant::now() + Duration::from_secs(7);
        while !path.exists() {
            assert!(
                Instant::now() < deadline,
                "Candidate never reached foreground launch"
            );
            thread::sleep(Duration::from_millis(10));
        }
    };
    fs::write(candidate.join("armed"), b"").unwrap();
    for prevent_recovery in [false, true] {
        let old = call(&app, "caddy.status", json!({}));
        let error = thread::scope(|scope| {
            let launched =
                scope.spawn(|| app.request("caddy.start", &json!({"bin":gated}).to_string()));
            wait_for_gate(&gate);
            let _competitor = TcpListener::bind((Ipv4Addr::LOCALHOST, target)).unwrap();
            let _other =
                prevent_recovery.then(|| TcpListener::bind((Ipv4Addr::LOCALHOST, before)).unwrap());
            fs::write(&release, b"").unwrap();
            launched.join().unwrap().unwrap_err()
        });
        fs::remove_file(&gate).unwrap();
        fs::remove_file(&release).unwrap();
        let state = call(&app, "caddy.status", json!({}));
        if prevent_recovery {
            assert_eq!(error.code, "recovery");
            assert_eq!(state["state"], "error");
            assert!(state["pid"].is_null());
            assert!(error.message.contains("Restoring"));
            assert!(error.message.contains(gated.to_str().unwrap()));
            assert!(error.message.contains(bins[0].to_str().unwrap()));
        } else {
            assert_eq!(state["state"], "running", "{error}");
            assert_eq!(state["bin"], json!(bins[0]));
            assert_ne!(state["pid"], old["pid"]);
            assert!(error.message.contains(&state["pid"].to_string()));
            assert!(http(before, "/").contains("FlyEnv Caddy"));
            assert_eq!(call(&app, "caddy.configRead", json!({}))["text"], staged);
            assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, target)).is_err());
        }
        assert_eq!(
            call(&app, "caddyPreferences.get", json!({}))["selected"],
            json!(bins[0])
        );
    }
    call(&app, "caddy.startVersion", json!({"bin":bins[1]}));
    assert!(http(target, "/").ends_with("new-engine"));
    // While an automatic restart is waiting for its candidate, a later explicit
    // stop wins. It must not be superseded by launching the recovery snapshot.
    fs::remove_file(candidate.join("armed")).unwrap();
    let live = call(&app, "caddy.start", json!({"bin":gated}));
    call(
        &app,
        "caddyPreferences.save",
        json!({"selected":gated,"dirs":dirs,"notes":{}}),
    );
    fs::write(candidate.join("armed"), b"").unwrap();
    thread::scope(|scope| {
        let restart = scope.spawn(|| {
            app.request(
                "caddy.restartSaved",
                &json!({"bin":gated,"generation":live["generation"]}).to_string(),
            )
        });
        wait_for_gate(&gate);
        let stop =
            scope.spawn(|| app.request("caddy.stopVersion", &json!({"bin":gated}).to_string()));
        let stopped = stop.join().unwrap().unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&stopped).unwrap()["state"],
            "stopped"
        );
        assert_eq!(restart.join().unwrap().unwrap_err().code, "superseded");
    });
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, target)).is_err());
    app.shutdown().unwrap();
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, target)).is_err());
}
