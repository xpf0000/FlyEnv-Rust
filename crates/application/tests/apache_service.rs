//! Reader/operator proof for independently installed Apache engines. Every write uses the temporary app root.
#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    time::Duration,
};

fn call(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}
fn get(port: u16, resource: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    write!(
        stream,
        "GET /{resource} HTTP/1.0\r\nHost: localhost\r\n\r\n"
    )
    .unwrap();
    let mut result = String::new();
    stream.read_to_string(&mut result).unwrap();
    result
}
#[test]
#[ignore = "FLYENV_TEST_APACHE_BINS must list two already installed real Apache server executables"]
fn two_servers_have_private_configs_real_http_logs_and_owned_shutdown() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().canonicalize().unwrap().join("app");
    let bins: Vec<PathBuf> = env::split_paths(&env::var_os("FLYENV_TEST_APACHE_BINS").unwrap())
        .map(|p| p.canonicalize().unwrap())
        .collect();
    assert_eq!(bins.len(), 2);
    assert_ne!(bins[0], bins[1]);
    let dirs: Vec<_> = bins
        .iter()
        .map(|p| p.parent().unwrap().to_owned())
        .collect();
    let app = AppContext::open(home.clone()).unwrap();
    let scan = call(
        &app,
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"apache","dirs":dirs}]}),
    );
    let rows = scan[0]["items"].as_array().unwrap();
    let mut last = None;
    let mut ports = vec![];
    for (index, bin) in bins.iter().enumerate() {
        let row = rows.iter().find(|r| r["bin"] == json!(bin)).unwrap();
        call(
            &app,
            "apachePreferences.save",
            json!({"selected":bin,"dirs":dirs,"notes":{}}),
        );
        assert_eq!(
            app.request("apache.configRead", "{}").unwrap_err().code,
            "missing"
        );
        assert!(call(&app, "apache.configDefault", json!({})).is_null());
        {
            // The original writes both files before attempting to bind.
            let _occupied = TcpListener::bind(("127.0.0.1", 18089)).unwrap();
            assert_eq!(
                app.request("apache.start", &json!({"bin":bin}).to_string())
                    .unwrap_err()
                    .code,
                "listen"
            );
        }
        let cfg = call(&app, "apache.configRead", json!({}));
        assert!(
            !cfg["text"]
                .as_str()
                .unwrap()
                .contains("FlyEnv managed server settings")
        );
        assert!(cfg["text"].as_str().unwrap().contains("Timeout 120"));
        let main = PathBuf::from(cfg["path"].as_str().unwrap());
        let backup = main.with_extension("default.conf");
        let original = fs::read_to_string(&backup).unwrap();
        assert_eq!(cfg["text"], original);
        assert!(original.contains("DocumentRoot") && original.contains("ErrorLog"));
        assert_eq!(call(&app, "apache.configDefault", json!({})), original);
        call(&app, "apache.check", json!({"bin":bin}));
        assert!(original.contains("IncludeOptional") && original.contains("LoadModule"));
        assert!(
            original.starts_with("Mutex posixsem default\nTimeout 120")
                || original.starts_with("Timeout 120")
        );
        if let Some((target, revision)) = last.take() {
            assert!(
                app.request("apache.configRead", &json!({"target":target}).to_string())
                    .is_err()
            );
            assert!(
                app.request(
                    "apache.configSave",
                    &json!({"revision":revision,"text":cfg["text"]}).to_string()
                )
                .is_err()
            );
        }
        let reserved = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = reserved.local_addr().unwrap().port();
        let updated = call(
            &app,
            "apache.configSave",
            json!({"revision":cfg["revision"],"text":format!("Listen 127.0.0.1:{port}\nLogLevel info\nTimeout 7\nKeepAlive Off\nKeepAliveTimeout 3\nMaxKeepAliveRequests 22\nLimitRequestBody 9\n")}),
        );
        let bad = app
            .request(
                "apache.configSave",
                &json!({"revision":updated["revision"],"text":"Listen 0.0.0.0:80"}).to_string(),
            )
            .unwrap_err();
        assert_eq!(bad.code, "config");
        assert_eq!(fs::read_to_string(&backup).unwrap(), original);
        let saved = fs::read(&main).unwrap();
        fs::write(&backup, original.replace("Timeout 120", "Timeout 123")).unwrap();
        assert_eq!(
            call(&app, "apache.configDefault", json!({})),
            original.replace("Timeout 120", "Timeout 123")
        );
        assert_eq!(fs::read(&main).unwrap(), saved);
        fs::remove_file(&backup).unwrap();
        std::os::unix::fs::symlink(&main, &backup).unwrap();
        assert!(app.request("apache.configDefault", "{}").is_err());
        fs::remove_file(&backup).unwrap();
        assert!(call(&app, "apache.configDefault", json!({})).is_null());
        assert!(!backup.exists());
        assert_eq!(
            call(&app, "apache.configRead", json!({}))["text"],
            updated["text"]
        );
        assert_eq!(fs::read(&main).unwrap(), saved);
        assert!(
            call(&app, "apache.check", json!({"bin":bin}))["output"]
                .as_str()
                .unwrap()
                .contains("Syntax OK")
        );
        assert!(
            app.request("apache.start", &json!({"bin":bin}).to_string())
                .is_err()
        );
        assert!(call(&app, "apache.status", json!({}))["pid"].is_null());
        drop(reserved);
        let running = call(&app, "apache.start", json!({"bin":bin}));
        assert!(!backup.exists());
        assert_eq!(running["bin"], json!(bin));
        assert_eq!(running["state"], "running");
        assert!(get(port, "").contains("<h1>FlyEnv Apache</h1>"));
        let run = fs::read_dir(home.join("apache/runtime"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let effective = fs::read_to_string(run.join("httpd.conf")).unwrap();
        for line in updated["text"].as_str().unwrap().lines() {
            assert!(effective.lines().any(|current| current == line), "{line}");
        }
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        stream
            .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: keep-alive\r\n\r\n")
            .unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        assert!(response.contains("Connection: close"), "{response}");
        assert!(get(port, "missing-apache-proof").contains("404"));
        assert!(
            call(&app, "apache.logs", json!({"kind":"access"}))["text"]
                .as_str()
                .unwrap()
                .contains("missing-apache-proof")
        );
        assert!(
            call(&app, "apache.logs", json!({"kind":"error"}))["text"]
                .as_str()
                .unwrap()
                .contains(row["version"].as_str().unwrap())
        );
        assert!(
            app.request(
                "apache.stopVersion",
                &json!({"bin":bins[1-index]}).to_string()
            )
            .is_err()
        );
        assert_eq!(
            call(&app, "apache.status", json!({}))["pid"],
            running["pid"]
        );
        // Syntax succeeds on a busy candidate, while the saved-config restart must
        // keep the prior listener, PID and generation usable.
        let intruder = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let occupied = intruder.local_addr().unwrap().port();
        let edited = call(
            &app,
            "apache.configSave",
            json!({"text":format!("Listen 127.0.0.1:{occupied}\n"),"revision":updated["revision"]}),
        );
        let blocked = app
            .request(
                "apache.restartSaved",
                &json!({"bin":bin,"generation":running["generation"]}).to_string(),
            )
            .unwrap_err();
        assert_eq!(blocked.code, "listen");
        let retained = call(&app, "apache.status", json!({}));
        assert_eq!(retained["pid"], running["pid"]);
        assert_eq!(retained["generation"], running["generation"]);
        assert!(get(port, "").contains("FlyEnv Apache"));
        call(
            &app,
            "apache.configSave",
            json!({"text":updated["text"],"revision":edited["revision"]}),
        );
        drop(intruder);
        let restarted = call(&app, "apache.restart", json!({"bin":bin}));
        assert_ne!(restarted["pid"], running["pid"]);
        assert!(get(port, "").contains("FlyEnv Apache"));
        eprintln!(
            "Apache {} HTTP {port}, parent {} restarted as {}",
            row["version"], running["pid"], restarted["pid"]
        );
        if index == 0 {
            call(&app, "apache.stop", json!({}));
            assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
        }
        assert!(PathBuf::from(updated["path"].as_str().unwrap()).starts_with(&home));
        last = Some((
            format!("apache:{}", bin.display()),
            updated["revision"].clone(),
        ));
        ports.push(port);
    }
    app.shutdown().unwrap();
    assert!(
        ports
            .iter()
            .all(|p| TcpStream::connect(("127.0.0.1", *p)).is_err())
    );
    assert_eq!(
        fs::read_dir(home.join("apache/runtime")).unwrap().count(),
        0
    );
}

#[test]
fn unchanged_version_probe_is_cached_and_replaced_binary_needs_a_fresh_scan() {
    use std::os::unix::fs::PermissionsExt;
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let dir = root.join("version-in-folder-is-99");
    fs::create_dir(&dir).unwrap();
    let bin = dir.join("httpd");
    let counter = dir.join("count");
    let write_probe = |version: &str| {
        let fresh = dir.join("new");
        let script = format!(
            "#!/bin/sh\ntest \"$1\" = -v || exit 1\nprintf x >> \"${{0%/*}}/count\"\nprintf '%s\\n' 'Server version: Apache/{version} (Unix)'\n"
        );
        fs::write(&fresh, script).unwrap();
        fs::set_permissions(&fresh, fs::Permissions::from_mode(0o700)).unwrap();
        fs::rename(&fresh, &bin).unwrap();
    };
    write_probe("2.4.55");
    let state = root.join("state");
    let scan = |app: &AppContext| {
        call(
            app,
            "application.installed",
            json!({"mode":"refresh","targets":[{"module":"apache","dirs":[dir]}]}),
        )
    };
    let row = |result: Value| {
        result[0]["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["bin"] == json!(bin))
            .unwrap()["version"]
            .clone()
    };
    let app = AppContext::open(state.clone()).unwrap();
    assert_eq!(row(scan(&app)), "2.4.55");
    assert_eq!(row(scan(&app)), "2.4.55");
    call(
        &app,
        "apachePreferences.save",
        json!({"selected":bin,"dirs":[dir],"notes":{}}),
    );
    assert_eq!(fs::read(&counter).unwrap(), b"x");
    app.shutdown().unwrap();
    drop(app);
    let reopened = AppContext::open(state).unwrap();
    assert_eq!(row(scan(&reopened)), "2.4.55");
    assert_eq!(fs::read(&counter).unwrap(), b"x");
    write_probe("2.4.66");
    let e = reopened
        .request("apache.check", &json!({"bin":bin}).to_string())
        .unwrap_err();
    assert_eq!(e.code, "installation");
    assert_eq!(row(scan(&reopened)), "2.4.66");
    assert_eq!(fs::read(counter).unwrap(), b"xx");
    reopened.shutdown().unwrap();
}

#[test]
#[ignore = "FLYENV_TEST_APACHE_BINS must list two independently installed Apache servers"]
fn ordinary_row_can_switch_the_running_binary_after_preflight_without_changing_preferences() {
    let tmp = tempfile::tempdir().unwrap();
    let app = AppContext::open(tmp.path().canonicalize().unwrap().join("state")).unwrap();
    let bins: Vec<_> = env::split_paths(&env::var_os("FLYENV_TEST_APACHE_BINS").unwrap())
        .map(|b| b.canonicalize().unwrap())
        .collect();
    assert_eq!(bins.len(), 2);
    // This temporary probe passes syntax through to Apache, then deliberately
    // exits at foreground launch to exercise recovery after the old PID stops.
    use std::os::unix::fs::{PermissionsExt, symlink};
    let real = &bins[0];
    let prefix = real.parent().unwrap().parent().unwrap();
    let modules = [
        "lib/httpd/modules",
        "modules",
        "lib/apache2/modules",
        "libexec/apache2",
    ]
    .into_iter()
    .map(|entry| prefix.join(entry))
    .find(|path| path.is_dir())
    .unwrap();
    let fixture = tmp.path().canonicalize().unwrap().join("launch-failure");
    fs::create_dir_all(fixture.join("bin")).unwrap();
    symlink(modules, fixture.join("modules")).unwrap();
    symlink(real, fixture.join("real-apache")).unwrap();
    let failing = fixture.join("bin/httpd");
    fs::write(
        &failing,
        r#"#!/bin/sh
for arg in "$@"; do
    if [ "$arg" = FOREGROUND ]; then
        if [ -f "${0%/bin/httpd}/silent" ]; then exit 73; fi
        if [ -f "${0%/bin/httpd}/signal" ]; then kill -TERM $$; fi
        echo "本次启动失败" >&2
        exit 72
    fi
done
exec "${0%/bin/httpd}/real-apache" "$@"
"#,
    )
    .unwrap();
    fs::set_permissions(&failing, fs::Permissions::from_mode(0o700)).unwrap();
    let mut dirs: Vec<_> = bins.iter().map(|b| b.parent().unwrap()).collect();
    dirs.push(failing.parent().unwrap());
    call(
        &app,
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"apache","dirs":dirs}]}),
    );
    let select = |i: usize| {
        call(
            &app,
            "apachePreferences.save",
            json!({"selected":bins[i],"dirs":dirs,"notes":{}}),
        )
    };
    let busy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port_b = busy.local_addr().unwrap().port();
    let port_a = TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    for (bin, port) in [(&failing, port_b), (&bins[1], port_b), (&bins[0], port_a)] {
        call(
            &app,
            "apachePreferences.save",
            json!({"selected":bin,"dirs":dirs,"notes":{}}),
        );
        assert_eq!(
            app.request("apache.configRead", "{}").unwrap_err().code,
            "missing"
        );
        assert!(call(&app, "apache.configDefault", json!({})).is_null());
        {
            // The original writes both files before attempting to bind.
            let _occupied = TcpListener::bind(("127.0.0.1", 18089)).unwrap();
            assert_eq!(
                app.request("apache.start", &json!({"bin":bin}).to_string())
                    .unwrap_err()
                    .code,
                "listen"
            );
        }
        let cfg = call(&app, "apache.configRead", json!({}));
        call(
            &app,
            "apache.configSave",
            json!({"revision":cfg["revision"],"text":format!("Listen 127.0.0.1:{port}\nLogLevel info\nTimeout 7\nKeepAlive Off\nKeepAliveTimeout 3\nMaxKeepAliveRequests 22\nLimitRequestBody 9\n")}),
        );
    }
    let a = call(&app, "apache.start", json!({"bin":bins[0]}));
    assert_eq!(a["bin"], json!(bins[0]));
    for route in [
        "apache.startVersion",
        "apache.stopVersion",
        "apache.restart",
    ] {
        assert!(
            app.request(route, &json!({"bin":bins[1]}).to_string())
                .is_err()
        );
        assert_eq!(call(&app, "apache.status", json!({}))["pid"], a["pid"]);
    }
    assert_eq!(
        app.request("apache.start", &json!({"bin":bins[1]}).to_string())
            .unwrap_err()
            .code,
        "listen"
    );
    assert_eq!(
        call(&app, "apachePreferences.get", json!({}))["selected"],
        json!(bins[0])
    );
    assert_eq!(call(&app, "apache.status", json!({}))["pid"], a["pid"]);
    assert!(get(port_a, "").contains("FlyEnv Apache"));
    drop(busy);
    let log = tmp.path().join("state/apache/common/logs/error_log");
    fs::OpenOptions::new()
        .append(true)
        .open(log)
        .unwrap()
        .write_all("旧日志\n".as_bytes())
        .unwrap();
    let failure = app
        .request("apache.start", &json!({"bin":failing}).to_string())
        .unwrap_err();
    assert_eq!(failure.code, "start");
    assert!(failure.message.contains("72"), "{}", failure.message);
    assert_eq!(
        failure.message.matches("本次启动失败").count(),
        1,
        "{}",
        failure.message
    );
    assert!(!failure.message.contains("旧日志"));
    let restored = call(&app, "apache.status", json!({}));
    assert_eq!(restored["state"], "running");
    assert_eq!(restored["bin"], json!(bins[0]));
    assert_ne!(restored["pid"], a["pid"]);
    assert!(get(port_a, "").contains("FlyEnv Apache"));
    assert_eq!(
        call(&app, "apachePreferences.get", json!({}))["selected"],
        json!(bins[0])
    );
    // OwnedProcess::start_group forwards the shell wait status (128 + SIGTERM).
    for (marker, expected) in [("silent", "73"), ("signal", "exit status: 143")] {
        let path = fixture.join(marker);
        fs::write(&path, "").unwrap();
        let error = app
            .request("apache.start", &json!({"bin":failing}).to_string())
            .unwrap_err();
        assert!(error.message.contains(expected), "{}", error.message);
        assert!(!error.message.contains("本次启动失败") && !error.message.contains("旧日志"));
        assert_eq!(
            call(&app, "apache.status", json!({}))["bin"],
            json!(bins[0])
        );
        assert!(get(port_a, "").contains("FlyEnv Apache"));
        fs::remove_file(path).unwrap();
    }
    let b = call(&app, "apache.start", json!({"bin":bins[1]}));
    assert_eq!(b["bin"], json!(bins[1]));
    assert_ne!(b["pid"], a["pid"]);
    assert!(TcpStream::connect(("127.0.0.1", port_a)).is_err());
    assert!(get(port_b, "").contains("FlyEnv Apache"));
    assert_eq!(
        call(&app, "apachePreferences.get", json!({}))["selected"],
        json!(bins[0])
    );
    select(1);
    assert_eq!(
        call(&app, "apachePreferences.get", json!({}))["selected"],
        json!(bins[1])
    );
    eprintln!(
        "Verified Apache row A {port_a}/{} to B {port_b}/{}; rejected candidates preserved the previous process",
        a["pid"], b["pid"]
    );
    app.shutdown().unwrap();
}

#[test]
#[ignore = "FLYENV_TEST_APACHE_BINS must list installed Apache servers"]
fn apache_site_proxy_forwards_subpaths_and_rewrites_redirects() {
    for bin in env::split_paths(&env::var_os("FLYENV_TEST_APACHE_BINS").unwrap()) {
        let bin = bin.canonicalize().unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let root = base.join("web");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("index.html"), "local-only").unwrap();
        let app = AppContext::open(base.join("app")).unwrap();
        call(
            &app,
            "application.installed",
            json!({"mode":"refresh","targets":[{"module":"apache","dirs":[bin.parent()]}]}),
        );
        call(
            &app,
            "apachePreferences.save",
            json!({"selected":bin,"dirs":[],"notes":{}}),
        );
        assert_eq!(
            app.request("apache.configRead", "{}").unwrap_err().code,
            "missing"
        );
        assert!(call(&app, "apache.configDefault", json!({})).is_null());
        {
            // The original writes both files before attempting to bind.
            let _occupied = TcpListener::bind(("127.0.0.1", 18089)).unwrap();
            assert_eq!(
                app.request("apache.start", &json!({"bin":bin}).to_string())
                    .unwrap_err()
                    .code,
                "listen"
            );
        }
        let cfg = call(&app, "apache.configRead", json!({}));
        let bind = || TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let [home, front, upstream, nginx] = [bind(), bind(), bind(), bind()];
        let port = front.local_addr().unwrap().port();
        let remote = upstream.local_addr().unwrap();
        call(
            &app,
            "apache.configSave",
            json!({"revision":cfg["revision"], "text":format!("Listen {}\n",home.local_addr().unwrap())}),
        );
        let list = call(&app, "hosts.ext.sites", json!({}));
        let mut site = json!({"name":"localhost","alias":"","root":root,"httpPort":nginx.local_addr().unwrap().port(),"httpsPort":0,"apachePort":port,"useSsl":false,"cert":"","key":"","reverseProxy":[{"path":"/api/","url":format!("http://{remote}/backend")}]});
        drop((nginx, home, front));
        let saved = call(
            &app,
            "hosts.ext.saveSite",
            json!({"revision":list["revision"],"site":site}),
        );
        assert!(saved["applyError"].is_null(), "{saved}");
        call(&app, "apache.start", json!({"bin":bin}));
        let worker = std::thread::spawn(move || {
            upstream.set_nonblocking(true).unwrap();
            let start = std::time::Instant::now();
            let mut conn = loop {
                if let Ok((conn, _)) = upstream.accept() {
                    break conn;
                }
                assert!(start.elapsed() < Duration::from_secs(4));
                std::thread::sleep(Duration::from_millis(10));
            };
            conn.set_nonblocking(false).unwrap();
            conn.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            let mut buf = vec![];
            while !buf.ends_with(b"\r\n\r\n") {
                let mut byte = [0];
                conn.read_exact(&mut byte).unwrap();
                buf.push(byte[0]);
            }
            write!(conn,"HTTP/1.1 302 Found\r\nLocation: http://{remote}/backend/next\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
            String::from_utf8(buf).unwrap()
        });
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        stream.write_all(b"GET /api/test?q=1 HTTP/1.0\r\nHost: localhost\r\nX-Real-IP: 192.0.2.1\r\nX-Forwarded-For: 192.0.2.2\r\n\r\n").unwrap();
        let mut result = String::new();
        stream.read_to_string(&mut result).unwrap();
        let request = worker.join().unwrap().to_lowercase();
        assert!(!request.contains("192.0.2."), "{request}");
        assert!(request.starts_with("get /backend/test?q=1 "), "{request}");
        for header in [
            "host: localhost",
            "x-real-ip: 127.0.0.1",
            "x-forwarded-for: 127.0.0.1",
        ] {
            assert_eq!(
                request.lines().filter(|line| *line == header).count(),
                1,
                "{request}"
            );
        }
        assert!(
            result.contains("302 Found")
                && result.contains("/api/next")
                && !result.contains("/backend/"),
            "{result}"
        );
        site["reverseProxy"] = json!([]);
        let cleared = call(
            &app,
            "hosts.ext.saveSite",
            json!({"id":saved["items"][0]["id"],"revision":saved["revision"],"site":site}),
        );
        assert!(cleared["applyError"].is_null(), "{cleared}");
        assert!(get(port, "api/test").contains("404"));
        assert!(get(port, "").contains("local-only"));
        eprintln!(
            "{} site port {port}, upstream {remote}, forwarded and removed",
            bin.display()
        );
        app.shutdown().unwrap();
    }
}

#[test]
fn apache_log_rotation_rejects_stale_clear_and_preserves_sibling() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().canonicalize().unwrap().join("app");
    let app = AppContext::open(home.clone()).unwrap();
    for kind in ["error", "access"] {
        let read = |cursor: &Value| call(&app, "apache.logs", json!({"kind":kind,"cursor":cursor}));
        let missing = read(&Value::Null);
        assert_eq!(missing["exists"], false);
        let path = home.join("apache/common/logs").join(format!("{kind}_log"));
        fs::write(&path, "测".repeat(400000)).unwrap();
        let long = read(&Value::Null);
        let tail = long["text"].as_str().unwrap();
        assert!(!tail.is_empty() && tail.len() < 1200000 && tail.chars().all(|c| c == '测'));
        fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap()
            .write_all("追加".as_bytes())
            .unwrap();
        let append = read(&long["cursor"]);
        assert_eq!(append["text"], "追加");
        fs::write(&path, "短").unwrap();
        let short = read(&append["cursor"]);
        assert_eq!(short["reset"], true);
        assert_eq!(short["text"], "短");
        let archive = path.with_extension("old");
        fs::rename(&path, &archive).unwrap();
        fs::write(&path, "新文件").unwrap();
        let clear = |cursor: &Value| {
            app.request(
                "apache.logClear",
                &json!({"kind":kind,"expectedId":cursor["id"]}).to_string(),
            )
        };
        assert_eq!(clear(&short["cursor"]).unwrap_err().code, "conflict");
        let current = read(&short["cursor"]);
        assert_eq!(current["text"], "新文件");
        assert_eq!(current["reset"], true);
        clear(&current["cursor"]).unwrap();
        assert_eq!(fs::metadata(&path).unwrap().len(), 0);
        assert_eq!(fs::read_to_string(&archive).unwrap(), "短");
        fs::write(&path, "legacy").unwrap();
        call(&app, "apache.logClear", json!({"kind":kind}));
        assert_eq!(fs::metadata(&path).unwrap().len(), 0);
        fs::write(&path, kind).unwrap();
    }
    assert_eq!(
        fs::read_to_string(home.join("apache/common/logs/error_log")).unwrap(),
        "error"
    );
}

#[test]
fn apache_disk_cache_reuses_unchanged_peers_across_processes() {
    use std::os::unix::fs::PermissionsExt;
    if let Some(root) = env::var_os("FLYENV_APACHE_CACHE_CHILD") {
        let root = PathBuf::from(root);
        let app = AppContext::open(root.join("state")).unwrap();
        let dirs = [root.join("a"), root.join("b")];
        let result = call(
            &app,
            "application.installed",
            json!({"mode":"refresh","targets":[{"module":"apache","dirs":dirs}]}),
        );
        for dir in dirs {
            let expected = fs::read_to_string(dir.join("expected")).unwrap();
            assert!(result[0]["items"].as_array().unwrap().iter().any(|row|row["bin"]==json!(dir.join("httpd")) && row["version"]==expected));
        }
        app.shutdown().unwrap();
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().canonicalize().unwrap();
    let seed = |name: &str, version: &str| {
        let dir = base.join(name);
        fs::create_dir_all(&dir).unwrap();
        let fresh = dir.join("new");
        fs::write(&fresh,format!("#!/bin/sh\ntest \"$1\" = -v || exit 1\nprintf x >> \"${{0%/*}}/count\"\necho 'Server version: Apache/{version} (Unix)'\n")).unwrap();
        fs::set_permissions(&fresh, fs::Permissions::from_mode(0o700)).unwrap();
        fs::rename(fresh, dir.join("httpd")).unwrap();
        fs::write(dir.join("expected"), version).unwrap();
    };
    let scan = |a: &str, b: &str| {
        assert!(
            std::process::Command::new(env::current_exe().unwrap())
                .args([
                    "--exact",
                    "apache_disk_cache_reuses_unchanged_peers_across_processes"
                ])
                .env("FLYENV_APACHE_CACHE_CHILD", &base)
                .status()
                .unwrap()
                .success()
        );
        assert_eq!(fs::read_to_string(base.join("a/count")).unwrap(), a);
        assert_eq!(fs::read_to_string(base.join("b/count")).unwrap(), b);
    };
    seed("a", "2.4.61");
    seed("b", "2.4.62");
    scan("x", "x");
    scan("x", "x");
    seed("a", "2.4.63");
    scan("xx", "x");
}
