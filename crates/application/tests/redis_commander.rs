#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::Duration,
};

fn call(app: &AppContext, op: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(op, &args.to_string())
            .unwrap_or_else(|e| panic!("{op}: {e}")),
    )
    .unwrap()
}
fn select(app: &AppContext, id: &str, bin: &Path) {
    let dirs = [bin.parent().unwrap()];
    call(app, &format!("{id}.scan"), json!({"dirs":dirs}));
    call(
        app,
        &format!("{id}Preferences.save"),
        json!({"dirs":dirs,"selected":bin,"notes":{}}),
    );
}
fn sso(url: &str) -> u16 {
    let value = url.strip_prefix("http://127.0.0.1:").unwrap();
    let (port, path) = value.split_once('/').unwrap();
    assert!(path.starts_with("sso?access_token="));
    let mut stream =
        TcpStream::connect((Ipv4Addr::LOCALHOST, port.parse::<u16>().unwrap())).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    write!(
        stream,
        "GET /{path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut first = String::new();
    BufReader::new(stream).read_line(&mut first).unwrap();
    first.split_whitespace().nth(1).unwrap().parse().unwrap()
}

#[test]
#[ignore = "requires a real Node + its npm and Redis. Installs only under a temporary application root"]
fn private_install_sso_reuse_logs_and_independent_stop() {
    let node = PathBuf::from(std::env::var_os("FLYENV_TEST_NODE").unwrap())
        .canonicalize()
        .unwrap();
    let redis = PathBuf::from(std::env::var_os("FLYENV_TEST_REDIS_8").unwrap())
        .canonicalize()
        .unwrap();
    let root = tempfile::Builder::new()
        .prefix("commander integration ")
        .tempdir()
        .unwrap();
    let data = root.path().join("app data");
    let owner = flyenv_shared::managed::ManagedDirectory::open(&data, "redis-commander").unwrap();
    owner.mark_initialized().unwrap();
    if let Some(source) = std::env::var_os("FLYENV_TEST_NPM_CACHE") {
        assert!(
            Command::new("/bin/cp")
                .args(["-R"])
                .arg(source)
                .arg(owner.path.join("npm-cache"))
                .status()
                .unwrap()
                .success()
        );
    }
    let pkg = owner.path.clone();
    fs::write(
        pkg.join("package.json"),
        br#"{"name":"existing","private":false,"dependencies":{}}"#,
    )
    .unwrap();
    drop(owner);
    let app = AppContext::open(data).unwrap();
    assert_eq!(
        app.request("redis.ext.commanderOpen", "{}")
            .unwrap_err()
            .code,
        "redisStopped"
    );
    call(&app, "redis.ext.commanderStop", json!({}));
    select(&app, "redis", &redis);
    let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let doc = call(&app, "redis.configRead", json!({}));
    let password = "test local panel password";
    let text = format!(
        "{}\nrequirepass \"{password}\"\n",
        doc["text"]
            .as_str()
            .unwrap()
            .replace("port 6379", &format!("port {port}"))
    );
    call(
        &app,
        "redis.configSave",
        json!({"text":text,"revision":doc["revision"]}),
    );
    let running = call(&app, "redis.start", json!({"bin":redis}));
    assert_eq!(running["state"], "running");
    assert_eq!(
        app.request("redis.ext.commanderOpen", "{}")
            .unwrap_err()
            .code,
        "nodeSelection"
    );
    select(&app, "node", &node);
    let pid = std::process::id().to_string();
    fs::write(pkg.join("redis-commander.pid"), &pid).unwrap();
    assert_eq!(
        app.request("redis.ext.commanderOpen", "{}")
            .unwrap_err()
            .code,
        "ownership"
    );
    assert_eq!(
        fs::read_to_string(pkg.join("redis-commander.pid")).unwrap(),
        pid
    );
    fs::remove_file(pkg.join("redis-commander.pid")).unwrap();
    let (first, second, installing) = thread::scope(|s| {
        let a = s.spawn(|| call(&app, "redis.ext.commanderOpen", json!({})));
        let b = s.spawn(|| call(&app, "redis.ext.commanderOpen", json!({})));
        let mut installing = false;
        while !a.is_finished() && !b.is_finished() {
            installing |=
                call(&app, "redis.ext.commanderStatus", json!({}))["phase"] == "installing";
            thread::sleep(Duration::from_millis(40));
        }
        (a.join().unwrap(), b.join().unwrap(), installing)
    });
    assert!(installing);
    let manifest: Value =
        serde_json::from_slice(&fs::read(pkg.join("package.json")).unwrap()).unwrap();
    assert_eq!(manifest["name"], "existing");
    assert_eq!(manifest["private"], true);
    assert!(first != second);
    for result in [&first, &second] {
        assert_eq!(sso(result["url"].as_str().unwrap()), 303);
    }
    let panel = call(&app, "redis.ext.commanderStatus", json!({}));
    assert_eq!(panel["phase"], "running");
    use std::os::unix::fs::PermissionsExt;
    let credentials = pkg.join("redis-commander.credentials.json");
    assert_eq!(
        credentials.metadata().unwrap().permissions().mode() & 0o777,
        0o600
    );
    let creds: Value = serde_json::from_slice(&fs::read(credentials).unwrap()).unwrap();
    let mut inspect = Command::new("/bin/ps");
    let argv = inspect
        .args(["-p", &panel["pid"].to_string(), "-o", "command="])
        .output()
        .unwrap()
        .stdout;
    let mut cli = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    write!(
        cli,
        "*2\r\n$4\r\nAUTH\r\n${}\r\n{password}\r\n",
        password.len()
    )
    .unwrap();
    let mut cli = BufReader::new(cli);
    let mut ok = String::new();
    cli.read_line(&mut ok).unwrap();
    assert_eq!(ok, "+OK\r\n");
    write!(cli.get_mut(), "CLIENT LIST\r\n").unwrap();
    ok.clear();
    cli.read_line(&mut ok).unwrap();
    let n: usize = ok[1..].trim().parse().unwrap();
    let mut info = vec![0; n];
    std::io::Read::read_exact(&mut cli, &mut info).unwrap();
    assert!(String::from_utf8_lossy(&info).contains("name=redis-commander"));
    for kind in ["redis-commander-start-out", "redis-commander-start-error"] {
        let chunk = call(&app, "redis.logs", json!({"kind":kind}));
        assert_eq!(chunk["exists"], true);
        let contents = chunk["text"].as_str().unwrap();
        for value in [
            password,
            creds["password"].as_str().unwrap(),
            creds["ssoSecret"].as_str().unwrap(),
            first["url"].as_str().unwrap().rsplit('=').next().unwrap(),
        ] {
            assert!(!contents.contains(value));
            assert!(!String::from_utf8_lossy(&argv).contains(value));
        }
        assert!(app.log_file_for_reveal("redis", kind).unwrap().is_file());
        assert_eq!(
            call(&app, "redis.logClear", json!({"kind":kind}))["text"],
            ""
        );
    }
    assert_eq!(
        call(&app, "redis.ext.commanderStop", json!({}))["phase"],
        "stopped"
    );
    assert_eq!(call(&app, "redis.status", json!({}))["pid"], running["pid"]);
    assert!(!pkg.join("redis-commander.pid").exists());
    let third = call(&app, "redis.ext.commanderOpen", json!({}));
    assert_eq!(sso(third["url"].as_str().unwrap()), 303);
    let new = call(&app, "redis.ext.commanderStatus", json!({}));
    assert_ne!(new["pid"], panel["pid"]);
    call(&app, "redis.stop", json!({}));
    assert_eq!(
        call(&app, "redis.ext.commanderStatus", json!({}))["phase"],
        "stopped"
    );
    assert!(
        TcpStream::connect((Ipv4Addr::LOCALHOST, new["port"].as_u64().unwrap() as u16)).is_err()
    );
    let running = call(&app, "redis.start", json!({"bin":redis}));
    call(&app, "redis.ext.commanderOpen", json!({}));
    let old = call(&app, "redis.ext.commanderStatus", json!({}));
    fs::write(pkg.join("redis-commander.credentials.json"), b"partial").unwrap();
    let renewed = call(&app, "redis.ext.commanderOpen", json!({}));
    assert_eq!(sso(renewed["url"].as_str().unwrap()), 303);
    let new = call(&app, "redis.ext.commanderStatus", json!({}));
    assert_ne!(old["pid"], new["pid"]);
    assert!(
        Command::new("/bin/kill")
            .args(["-TERM", &running["pid"].to_string()])
            .status()
            .unwrap()
            .success()
    );
    let deadline = std::time::Instant::now() + Duration::from_secs(4);
    while TcpStream::connect((Ipv4Addr::LOCALHOST, new["port"].as_u64().unwrap() as u16)).is_ok() {
        assert!(
            std::time::Instant::now() < deadline,
            "Commander survived termination of its Redis"
        );
        thread::sleep(Duration::from_millis(25));
    }
    assert_eq!(
        app.request("redis.ext.commanderOpen", "{}")
            .unwrap_err()
            .code,
        "redisStopped"
    );
    call(&app, "redis.stop", json!({}));
    call(&app, "redis.start", json!({"bin":redis}));
    call(&app, "redis.ext.commanderOpen", json!({}));
    let final_status = call(&app, "redis.ext.commanderStatus", json!({}));
    app.shutdown().unwrap();
    assert!(
        TcpStream::connect((
            Ipv4Addr::LOCALHOST,
            final_status["port"].as_u64().unwrap() as u16
        ))
        .is_err()
    );
    assert!(!pkg.join("redis-commander.pid").exists());
}

#[test]
#[ignore = "requires a real Redis; npm is deliberately stalled inside the private command group"]
fn joining_node_discovery_and_cancelling_private_npm() {
    use std::os::unix::fs::PermissionsExt;
    let redis = PathBuf::from(std::env::var_os("FLYENV_TEST_REDIS_8").unwrap())
        .canonicalize()
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("app");
    let app = AppContext::open(data.clone()).unwrap();
    select(&app, "redis", &redis);
    let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let doc = call(&app, "redis.configRead", json!({}));
    call(
        &app,
        "redis.configSave",
        json!({"text":doc["text"].as_str().unwrap().replace("port 6379",&format!("port {port}")),"revision":doc["revision"]}),
    );
    call(&app, "redis.start", json!({"bin":redis}));
    let bin = root.path().join("custom/bin");
    fs::create_dir_all(&bin).unwrap();
    let node = bin.join("node");
    let script = r#"#!/bin/sh
base=${0%/*}
echo version >> "$base/count"
while test -f "$base/block" && test ! -f "$base/release"; do /bin/sleep .04; done
echo v22.14.0
"#;
    fs::write(&node, script).unwrap();
    fs::set_permissions(&node, fs::Permissions::from_mode(0o700)).unwrap();
    select(&app, "node", &node.canonicalize().unwrap());
    assert_eq!(
        app.request("redis.ext.commanderOpen", "{}")
            .unwrap_err()
            .code,
        "npmMissing"
    );
    let npm = bin.join("npm");
    fs::write(
        &npm,
        r#"#!/bin/sh
base=${0%/*}
echo "$$" > "$base/npm.pid"
/bin/sleep 90 &
echo "$!" > "$base/worker.pid"
wait
"#,
    )
    .unwrap();
    fs::set_permissions(&npm, fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(bin.join("block"), "").unwrap();
    fs::write(bin.join("count"), "").unwrap();
    // Change the executable identity so L2 must run the version process again.
    fs::write(&node, format!("{script}\n# revised\n")).unwrap();
    let query = json!({"targets":[{"module":"node","dirs":[bin.canonicalize().unwrap()]}],"mode":"refresh"});
    let wait = |p: &Path| {
        let end = std::time::Instant::now() + Duration::from_secs(8);
        while fs::metadata(p).map_or(0, |m| m.len()) == 0 {
            assert!(std::time::Instant::now() < end, "missing fixture event");
            thread::sleep(Duration::from_millis(12));
        }
    };
    thread::scope(|scope| {
        let scan = scope.spawn(|| call(&app, "application.installed", query));
        wait(&bin.join("count"));
        let open = scope.spawn(|| app.request("redis.ext.commanderOpen", "{}"));
        let joined = scope.spawn(|| app.request("redis.ext.commanderOpen", "{}"));
        while call(&app, "redis.ext.commanderStatus", json!({}))["phase"] != "resolving" {
            thread::sleep(Duration::from_millis(8));
        }
        fs::write(bin.join("release"), "ok").unwrap();
        assert_eq!(scan.join().unwrap()[0]["state"], "ready");
        wait(&bin.join("worker.pid"));
        assert_eq!(
            call(&app, "redis.ext.commanderStop", json!({}))["phase"],
            "stopped"
        );
        assert!(open.join().unwrap().is_err());
        assert!(joined.join().unwrap().is_err());
    });
    assert_eq!(
        fs::read_to_string(bin.join("count"))
            .unwrap()
            .lines()
            .count(),
        1
    );
    for key in ["npm.pid", "worker.pid"] {
        let pid = fs::read_to_string(bin.join(key)).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(4);
        while Command::new("/bin/ps")
            .args(["-p", pid.trim(), "-o", "pid="])
            .output()
            .unwrap()
            .status
            .success()
        {
            assert!(
                std::time::Instant::now() < deadline,
                "private child survived stop"
            );
            thread::sleep(Duration::from_millis(25));
        }
    }
    assert!(!data.join("redis-commander/node_modules").exists());
    assert_eq!(call(&app, "redis.status", json!({}))["state"], "running");
    app.shutdown().unwrap();
}
