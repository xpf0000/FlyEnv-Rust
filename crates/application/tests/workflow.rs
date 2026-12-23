use flyenv_application::AppContext;
use flyenv_shared::{Error, Result};
use serde_json::{Value, json};
use std::{
    fs,
    io::{Read, Seek, SeekFrom, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};
use tempfile::tempdir;

/// Observe the same JSON responses and errors as a Native Shell client.
struct TestClient(AppContext);
impl TestClient {
    fn open(root: PathBuf) -> Result<Self> {
        let client = Self(AppContext::open(root)?);
        client.dispatch("status", Value::Null)?;
        Ok(client)
    }
    fn dispatch(&self, method: &str, args: Value) -> Result<Value> {
        self.route(&format!("nginx.{method}"), args)
    }
    fn route(&self, method: &str, args: Value) -> Result<Value> {
        let body = self.0.request(method, &args.to_string())?;
        serde_json::from_str(&body).map_err(|e| Error::new("response", e))
    }
}
fn call(b: &TestClient, method: &str, args: Value) -> Value {
    b.dispatch(method, args)
        .unwrap_or_else(|e| panic!("{method}: {e}"))
}
fn available() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}
fn with_port(b: &TestClient, port: u16) -> Value {
    let c = call(b, "configRead", json!({}));
    call(
        b,
        "configSave",
        json!({"text":include_str!("../../modules/nginx/src/nginx.conf").replace("127.0.0.1:18088",&format!("127.0.0.1:{port}")),"revision":c["revision"]}),
    )
}
fn request(port: u16) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    s.write_all(b"GET /flyenv-evidence HTTP/1.0\r\nHost: localhost\r\n\r\n")
        .unwrap();
    let mut reply = String::new();
    s.read_to_string(&mut reply).unwrap();
    reply
}

#[cfg(unix)]
#[test]
#[ignore = "requires FLYENV_TEST_NGINX and FLYENV_TEST_REDIS_8 pointing to real installed binaries"]
fn services_and_terminal_sessions_stay_independent_and_close_on_shutdown() {
    let binary = |variable| {
        PathBuf::from(std::env::var_os(variable).expect(variable))
            .canonicalize()
            .unwrap()
    };
    let nginx = binary("FLYENV_TEST_NGINX");
    let redis = binary("FLYENV_TEST_REDIS_8");
    let root = tempdir().unwrap();
    let client = TestClient::open(root.path().join("app")).unwrap();
    let route = |method, args| {
        client
            .route(method, args)
            .unwrap_or_else(|error| panic!("{method}: {error}"))
    };
    let nginx_socket = TcpListener::bind("127.0.0.1:0").unwrap();
    let redis_socket = TcpListener::bind("127.0.0.1:0").unwrap();
    let nginx_port = nginx_socket.local_addr().unwrap().port();
    let redis_port = redis_socket.local_addr().unwrap().port();

    route("nginx.scan", json!({"dirs":[nginx.parent().unwrap()]}));
    with_port(&client, nginx_port);
    let redis_dirs = [redis.parent().unwrap()];
    route("redis.scan", json!({"dirs":redis_dirs}));
    route(
        "redisPreferences.save",
        json!({"dirs":redis_dirs,"selected":redis,"notes":{}}),
    );
    let conf = route("redis.configRead", json!({}));
    route(
        "redis.configSave",
        json!({"revision":conf["revision"],"text":format!("bind 127.0.0.1\nport {redis_port}\n")}),
    );
    drop(nginx_socket);
    let web = route("nginx.start", json!({"bin":nginx}));
    drop(redis_socket);
    let database = route("redis.start", json!({"bin":redis}));
    assert_eq!(web["state"], "running");
    assert_eq!(database["state"], "running");

    let check_services = || {
        assert!(request(nginx_port).contains("200 OK"));
        let mut connection = TcpStream::connect(("127.0.0.1", redis_port)).unwrap();
        connection
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        connection.write_all(b"*1\r\n$4\r\nPING\r\n").unwrap();
        let mut reply = [0; 7];
        connection.read_exact(&mut reply).unwrap();
        assert_eq!(&reply, b"+PONG\r\n");
    };
    let open = |module| {
        route(
            "terminal.open",
            json!({"module":module,"key":"interactive","cwd":root.path(),"env":{"HOME":root.path()}}),
        )
    };
    let first = open("nginx");
    let second = open("redis");
    assert_ne!(first["id"], second["id"]);
    assert_ne!(first["pid"], second["pid"]);
    let expect_output = |session: &Value, prefix, suffix: &str| {
        let tag = format!("{prefix}{suffix}");
        route(
            "terminal.write",
            json!({"id":session["id"],"data":format!("printf '%s%s\\n' '{prefix}' '{suffix}'\r")}),
        );
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let batch = route("terminal.read", json!({"id":session["id"],"after":0}));
            let data = batch["data"].as_str().unwrap();
            if data.contains(&tag) {
                break;
            }
            assert!(Instant::now() < deadline, "{tag} missing from {data:?}");
            thread::sleep(Duration::from_millis(20));
        }
    };
    let running = |reply: &Value| {
        std::process::Command::new("/bin/ps")
            .args(["-p", &reply["pid"].as_u64().unwrap().to_string()])
            .output()
            .unwrap()
            .status
            .success()
    };
    check_services();
    expect_output(&first, "first-", "pty-ready");
    expect_output(&second, "second-", "pty-ready");
    assert!(running(&first) && running(&second));
    if let Some(seconds) = std::env::var_os("FLYENV_TEST_SOAK_SECONDS") {
        let duration = Duration::from_secs(
            seconds
                .to_str()
                .and_then(|seconds| seconds.parse().ok())
                .expect("FLYENV_TEST_SOAK_SECONDS must be a number of seconds"),
        );
        let start = Instant::now();
        let mut probes = 0;
        while start.elapsed() < duration {
            thread::sleep(Duration::from_secs(5).min(duration.saturating_sub(start.elapsed())));
            check_services();
            assert!(running(&web) && running(&database) && running(&first) && running(&second));
            probes += 1;
            let marker = format!("soak-{probes}");
            expect_output(&first, "nginx-", &marker);
            expect_output(&second, "redis-", &marker);
        }
        eprintln!(
            "Live service and PTY checks: {probes} in {:?}",
            start.elapsed()
        );
    }
    route("terminal.close", json!({"id":first["id"]}));
    assert!(!running(&first));
    let resumed = route(
        "terminal.open",
        json!({"module":"redis","key":"interactive","resumeOnly":true}),
    );
    assert_eq!(resumed["id"], second["id"]);
    assert_eq!(resumed["pid"], second["pid"]);
    expect_output(&resumed, "retained-", "pty-ready");
    check_services();
    client.0.shutdown().unwrap();
    assert!(!running(&web) && !running(&database) && !running(&second));
    for port in [nginx_port, redis_port] {
        assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
    }
}

#[test]
fn config_preserves_encoding_permissions_and_detects_external_edits() {
    let temp = tempdir().unwrap();
    let b = TestClient::open(temp.path().into()).unwrap();
    assert!(TestClient::open(temp.path().into()).is_err());
    let c = call(&b, "configRead", Value::Null);
    let path = Path::new(c["path"].as_str().unwrap());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let original = fs::metadata(path).unwrap().permissions();
        fs::set_permissions(path, fs::Permissions::from_mode(0o400)).unwrap();
        let denied = b
            .dispatch(
                "configSave",
                json!({"text":"should fail","revision":c["revision"]}),
            )
            .unwrap_err();
        assert_eq!(denied.code, "permission");
        fs::set_permissions(path, original).unwrap();
    }
    let text = "中文\r\n";
    let bytes: Vec<_> = [0xff, 0xfe]
        .into_iter()
        .chain(text.encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    fs::write(path, &bytes).unwrap();
    assert_eq!(
        b.dispatch(
            "configSave",
            json!({"text":"discarded","revision":c["revision"]})
        )
        .unwrap_err()
        .code,
        "conflict"
    );
    let c = call(&b, "configRead", Value::Null);
    assert_eq!(c["text"], text);
    let saved = call(
        &b,
        "configSave",
        json!({"text":"中文!\n","revision":c["revision"]}),
    );
    assert_eq!(saved["text"], "中文!\r\n");
    assert!(fs::read(path).unwrap().starts_with(&[255, 254]));
    #[cfg(unix)]
    {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let target = path.with_file_name("local.conf");
        fs::rename(path, &target).unwrap();
        fs::set_permissions(&target, fs::Permissions::from_mode(0o640)).unwrap();
        symlink(&target, path).unwrap();
        call(
            &b,
            "configSave",
            json!({"text":"ok\n","revision":saved["revision"]}),
        );
        assert!(path.is_symlink());
        assert_eq!(
            fs::metadata(&target).unwrap().permissions().mode() & 0o777,
            0o640
        );
        let outside = temp.path().join("external");
        fs::write(&outside, "preserve").unwrap();
        fs::remove_file(path).unwrap();
        symlink(&outside, path).unwrap();
        assert_eq!(
            b.dispatch("configRead", Value::Null).unwrap_err().code,
            "outsideRoot"
        );
        assert_eq!(fs::read_to_string(outside).unwrap(), "preserve");
    }
    fs::remove_file(path).unwrap();
    assert_eq!(
        b.dispatch("configRead", Value::Null).unwrap_err().code,
        "missing"
    );
    drop(b);
    let reopened = TestClient::open(temp.path().into()).unwrap();
    #[cfg(target_os = "macos")]
    {
        let restored = call(&reopened, "configRead", Value::Null);
        assert_eq!(
            restored["text"],
            call(&reopened, "configDefault", json!({}))
        );
        assert!(!path.is_symlink());
        assert!(path.with_file_name("local.conf").exists());
    }
    #[cfg(not(target_os = "macos"))]
    assert_eq!(
        reopened
            .dispatch("configRead", Value::Null)
            .unwrap_err()
            .code,
        "missing"
    );
}

#[test]
fn log_cursor_tracks_rotation_truncation_utf8_and_large_files() {
    let temp = tempdir().unwrap();
    let b = TestClient::open(temp.path().into()).unwrap();
    let q = json!({"kind":"access"});
    let empty = call(&b, "logs", q.clone());
    assert_eq!(empty["exists"], false);
    let path = Path::new(empty["path"].as_str().unwrap());
    assert_eq!(
        b.0.log_file_for_reveal("nginx", "access").unwrap_err().code,
        "missing"
    );
    assert!(b.0.log_file_for_reveal("nginx", "../outside").is_err());
    assert!(b.0.log_file_for_reveal("unknown", "access").is_err());
    let mut file = fs::File::create(path).unwrap();
    assert_eq!(b.0.log_file_for_reveal("nginx", "access").unwrap(), path);
    file.seek(SeekFrom::Start(100 * 1024 * 1024)).unwrap();
    file.write_all("tail\n".as_bytes()).unwrap();
    let t = Instant::now();
    let a = call(&b, "logs", q.clone());
    println!(
        "100 MiB sparse-log initial read: {} µs",
        t.elapsed().as_micros()
    );
    assert_eq!(a["text"].as_str().unwrap().len(), 65536);
    file.write_all(&[0xe4, 0xb8]).unwrap();
    let part = call(&b, "logs", json!({"kind":"access","cursor":a["cursor"]}));
    assert_eq!(part["text"], "");
    file.write_all(&[0xad]).unwrap();
    let b1 = call(&b, "logs", json!({"kind":"access","cursor":part["cursor"]}));
    assert_eq!(b1["text"], "中");
    fs::rename(path, path.with_extension("old")).unwrap();
    fs::write(path, "rotated").unwrap();
    let rotated = call(&b, "logs", json!({"kind":"access","cursor":b1["cursor"]}));
    assert_eq!(rotated["reset"], true);
    fs::write(path, "new file after truncation").unwrap();
    let trunc = call(
        &b,
        "logs",
        json!({"kind":"access","cursor":rotated["cursor"]}),
    );
    assert_eq!(trunc["text"], "new file after truncation");
    assert_eq!(trunc["reset"], true);
    let clear = call(&b, "logClear", q);
    assert_eq!(clear["text"], "");
    assert_eq!(fs::metadata(path).unwrap().len(), 0);
    #[cfg(unix)]
    {
        let outside = temp.path().join("untouched.log");
        fs::write(&outside, "untouched").unwrap();
        fs::remove_file(path).unwrap();
        fs::hard_link(&outside, path).unwrap();
        assert_eq!(
            b.dispatch("logClear", json!({"kind":"access"}))
                .unwrap_err()
                .code,
            "ownership"
        );
        assert_eq!(
            b.0.log_file_for_reveal("nginx", "access").unwrap_err().code,
            "ownership"
        );
        assert_eq!(fs::read_to_string(outside).unwrap(), "untouched");
    }
}

#[test]
#[ignore = "requires a locally installed nginx"]
fn service_uses_its_own_process_http_logs_and_conflict_errors() {
    let temp = tempdir().unwrap();
    let b = TestClient::open(temp.path().into()).unwrap();
    let versions = call(&b, "scan", Value::Null);
    println!("scan: {versions}");
    let bin = &versions[0]["bin"];
    assert!(bin.is_string());
    let port = available();
    let c = with_port(&b, port);
    let args = json!({"bin":bin});
    let check = call(&b, "check", args.clone());
    assert!(check["output"].as_str().unwrap().contains("successful"));
    let started = call(&b, "start", args.clone());
    println!("start {started}");
    assert_eq!(started["state"], "running");
    assert!(request(port).contains("FlyEnv Native PoC"));
    assert!(
        call(&b, "logs", json!({"kind":"access"}))["text"]
            .as_str()
            .unwrap()
            .contains("GET /flyenv-evidence")
    );
    let restart = call(&b, "restart", args.clone());
    assert_ne!(restart["pid"], started["pid"]);
    assert!(request(port).contains("200 OK"));
    #[cfg(unix)]
    {
        let pid = restart["pid"].as_u64().unwrap().to_string();
        let result = std::process::Command::new("/bin/kill")
            .args(["-TERM", &pid])
            .status()
            .unwrap();
        assert!(result.success());
        let until = Instant::now() + Duration::from_secs(5);
        while call(&b, "status", Value::Null)["state"] == "running" {
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(25));
        }
        assert_eq!(call(&b, "status", Value::Null)["state"], "error");
    }
    call(&b, "stop", Value::Null);
    let occupied = TcpListener::bind(("127.0.0.1", port)).unwrap();
    let err = b.dispatch("start", args.clone()).unwrap_err();
    println!("port conflict: {err}");
    assert_eq!(err.code, "portInUse");
    drop(occupied);
    call(&b, "start", args.clone());
    assert_eq!(call(&b, "stop", Value::Null)["state"], "stopped");
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
    call(
        &b,
        "configSave",
        json!({"text":"not_a_real_directive;","revision":c["revision"]}),
    );
    assert!(
        b.dispatch("start", args)
            .unwrap_err()
            .message
            .contains("unknown directive")
    );
}

#[test]
#[ignore = "queries live catalog and downloads a real upstream package"]
fn live_install_cancel_retry_serve_uninstall() {
    let temp = tempdir().unwrap();
    let b = TestClient::open(temp.path().into()).unwrap();
    let managed_versions = || {
        let body =
            b.0.request(
                "application.installed",
                r#"{"mode":"load","targets":[{"module":"nginx","dirs":[]}]}"#,
            )
            .unwrap();
        let lists: Vec<Value> = serde_json::from_str(&body).unwrap();
        assert_eq!(lists[0]["state"], "ready");
        lists[0]["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["source"] == "PoC")
            .cloned()
            .collect::<Vec<_>>()
    };
    assert!(managed_versions().is_empty());
    let port = available();
    with_port(&b, port);
    let all = call(&b, "catalog", Value::Null);
    let first = &all[0];
    println!("release: {first}");
    assert_eq!(first["installed"], false);
    let args = json!({"version":first["version"]});
    call(&b, "download", args.clone());
    let limit = Instant::now() + Duration::from_secs(40);
    loop {
        let p = call(&b, "downloadStatus", Value::Null);
        if p["bytes"].as_u64().unwrap() > 0 && p["state"] == "downloading" {
            println!("cancel after {} actual bytes", p["bytes"]);
            break;
        }
        assert_eq!(p["state"], "downloading", "transfer {p}");
        assert!(Instant::now() < limit);
        thread::sleep(Duration::from_millis(2));
    }
    call(&b, "cancel", Value::Null);
    fn finished(b: &TestClient) -> Value {
        let until = Instant::now() + Duration::from_secs(100);
        let mut prev = Value::Null;
        loop {
            let p = call(b, "downloadStatus", Value::Null);
            if p["bytes"] != prev["bytes"] || p["state"] != prev["state"] {
                println!("transfer {p}");
                prev = p.clone();
            }
            if ["error", "cancelled", "installed"].contains(&p["state"].as_str().unwrap()) {
                return p;
            }
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(45));
        }
    }
    assert_eq!(finished(&b)["state"], "cancelled");
    assert_eq!(
        fs::read_dir(temp.path().join("nginx/packages"))
            .unwrap()
            .count(),
        0
    );
    #[cfg(unix)]
    fn cpu_times() -> (i64, i64) {
        use nix::sys::{
            resource::{UsageWho, getrusage},
            time::TimeValLike,
        };
        let usage = getrusage(UsageWho::RUSAGE_SELF).unwrap();
        (
            usage.user_time().num_microseconds(),
            usage.system_time().num_microseconds(),
        )
    }
    #[cfg(unix)]
    let before = cpu_times();
    let started = Instant::now();
    call(&b, "download", args.clone());
    let installed = finished(&b);
    let elapsed = started.elapsed().as_secs_f64();
    #[cfg(unix)]
    {
        let after = cpu_times();
        let user = after.0 - before.0;
        let system = after.1 - before.1;
        println!(
            "Download through install: bytes={} wall_s={elapsed:.6} cpu_user_us={user} cpu_system_us={system} cpu_one_core_pct={:.3}",
            installed["bytes"],
            (user + system) as f64 / (elapsed * 10_000.0)
        );
    }
    #[cfg(not(unix))]
    println!(
        "Download through install: bytes={} wall_s={elapsed:.6}",
        installed["bytes"]
    );
    assert_eq!(installed["state"], "installed");
    assert!(installed["bytes"].as_u64().unwrap() > 0);
    let installed_rows = managed_versions();
    assert_eq!(installed_rows.len(), 1);
    let row = &installed_rows[0];
    assert_eq!(row["version"], args["version"]);
    let selected = json!({"bin":row["bin"]});
    call(&b, "check", selected.clone());
    let active = call(&b, "start", selected);
    println!("serving {active}");
    assert!(request(port).contains("FlyEnv Native PoC"));
    assert!(
        call(&b, "logs", json!({"kind":"access"}))["text"]
            .as_str()
            .unwrap()
            .contains("flyenv-evidence")
    );
    assert!(
        call(&b, "logs", json!({"kind":"error"}))["exists"]
            .as_bool()
            .unwrap()
    );
    assert_eq!(
        b.dispatch("uninstall", args.clone()).unwrap_err().code,
        "confirmation"
    );
    let confirmed = || {
        let all = call(&b, "catalog", Value::Null);
        let item = all
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["version"] == first["version"])
            .unwrap();
        assert!(item["removalIdentity"].is_string());
        json!({"version":first["version"],"confirmed":true,"confirmation":"Force Delete","removalIdentity":item["removalIdentity"]})
    };
    let legacy = json!({"version":first["version"],"confirmed":true});
    assert_eq!(
        b.dispatch("uninstall", legacy).unwrap_err().code,
        "confirmation"
    );
    let snapshot = confirmed();
    let dir = PathBuf::from(row["installDir"].as_str().unwrap());
    let saved = temp.path().join("held");
    fs::rename(&dir, &saved).unwrap();
    fs::create_dir(&dir).unwrap();
    fs::copy(
        saved.join(".flyenv-install.json"),
        dir.join(".flyenv-install.json"),
    )
    .unwrap();
    fs::write(dir.join("keep"), "untouched").unwrap();
    assert_eq!(
        b.dispatch("uninstall", snapshot.clone()).unwrap_err().code,
        "ownership"
    );
    assert_eq!(fs::read_to_string(dir.join("keep")).unwrap(), "untouched");
    assert_eq!(call(&b, "status", Value::Null)["pid"], active["pid"]);
    fs::rename(&dir, temp.path().join("replacement")).unwrap();
    fs::rename(&saved, &dir).unwrap();
    call(&b, "uninstall", snapshot.clone());
    assert!(!dir.exists());
    assert_ne!(call(&b, "status", Value::Null)["state"], "running");
    assert!(managed_versions().is_empty());
    #[cfg(target_os = "macos")]
    {
        let file = temp.path().join("nginx/cache").join(format!(
            "static-nginx-{}.tar.xz",
            first["version"].as_str().unwrap()
        ));
        let bytes = fs::read(&file).unwrap();
        assert_eq!(bytes.len() as u64, installed["bytes"].as_u64().unwrap());
        call(&b, "download", args.clone());
        let hit = finished(&b);
        assert_eq!(hit["state"], "installed");
        assert_eq!(hit["bytes"], 0);
        assert_eq!(hit["percent"], 100.0);
        assert_eq!(managed_versions().len(), 1);
        assert_eq!(
            b.dispatch("uninstall", snapshot).unwrap_err().code,
            "ownership"
        );
        call(&b, "uninstall", confirmed());
        assert_eq!(fs::read(&file).unwrap(), bytes);
        fs::write(&file, &bytes[..bytes.len() / 2]).unwrap();
        call(&b, "download", args.clone());
        let retry = finished(&b);
        assert_eq!(retry["state"], "installed");
        assert_eq!(retry["bytes"], installed["bytes"]);
        assert_eq!(fs::read(&file).unwrap(), bytes);
        call(&b, "uninstall", confirmed());
        fs::remove_file(&file).unwrap();
        let outside = temp.path().join("external");
        fs::write(&outside, "keep").unwrap();
        std::os::unix::fs::symlink(&outside, &file).unwrap();
        call(&b, "download", args);
        let rejected = finished(&b);
        assert_eq!(rejected["state"], "error");
        assert_eq!(rejected["bytes"], 0);
        assert_eq!(fs::read_to_string(outside).unwrap(), "keep");
        assert!(file.is_symlink());
    }
    println!("real download/install/uninstall: load observed managed row count 0 -> 1 -> 0");
    assert_eq!(
        fs::read_dir(temp.path().join("nginx/packages"))
            .unwrap()
            .count(),
        0
    );
}

#[cfg(unix)]
#[test]
#[ignore = "starts a real temporary nginx and kills only the child test host"]
fn abrupt_host_exit_releases_own_listener() {
    const HOME_KEY: &str = "FLYENV_NGINX_CRASH_TEST_ROOT";
    if let Some(root) = std::env::var_os(HOME_KEY) {
        let port = std::env::var("FLYENV_NGINX_CRASH_TEST_PORT")
            .unwrap()
            .parse()
            .unwrap();
        let root = std::path::PathBuf::from(root);
        let b = TestClient::open(root.clone()).unwrap();
        let versions = call(&b, "scan", Value::Null);
        with_port(&b, port);
        let started = call(&b, "start", json!({"bin":versions[0]["bin"]}));
        fs::write(root.join("started-pid"), started["pid"].to_string()).unwrap();
        loop {
            thread::park();
        }
    }
    let root = tempdir().unwrap();
    let port = available();
    let unrelated = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let mut host = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "abrupt_host_exit_releases_own_listener",
        ])
        .env(HOME_KEY, root.path())
        .env("FLYENV_NGINX_CRASH_TEST_PORT", port.to_string())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let ready = root.path().join("started-pid");
    let deadline = Instant::now() + Duration::from_secs(15);
    while !ready.exists() {
        assert!(
            host.try_wait().unwrap().is_none(),
            "child test host exited early"
        );
        if Instant::now() >= deadline {
            host.kill().unwrap();
            host.wait().unwrap();
            panic!("timed out waiting for child host");
        }
        thread::sleep(Duration::from_millis(30));
    }
    assert!(request(port).contains("200 OK"));
    host.kill().unwrap();
    host.wait().unwrap();
    let deadline = Instant::now() + Duration::from_secs(8);
    while TcpStream::connect(("127.0.0.1", port)).is_ok() {
        assert!(
            Instant::now() < deadline,
            "Nginx listener survived host crash"
        );
        thread::sleep(Duration::from_millis(50));
    }
    assert!(TcpStream::connect(unrelated.local_addr().unwrap()).is_ok());
}

#[test]
fn measures_bounded_read_of_large_log() {
    let root = tempdir().unwrap();
    let b = TestClient::open(root.path().into()).unwrap();
    let q = json!({"kind":"access"});
    let log = call(&b, "logs", q.clone());
    let mut file = fs::File::create(log["path"].as_str().unwrap()).unwrap();
    let block = b"127.0.0.1 - GET /flyenv-native-evidence HTTP/1.1 200 OK\n".repeat(2048);
    let target = 128 * 1024 * 1024;
    let mut remaining = target;
    while remaining > 0 {
        let n = remaining.min(block.len());
        file.write_all(&block[..n]).unwrap();
        remaining -= n;
    }
    file.sync_all().unwrap();
    drop(file);
    let first = call(&b, "logs", q.clone());
    assert_eq!(first["text"].as_str().unwrap().len(), 65536);
    let mut samples = Vec::new();
    for _ in 0..31 {
        let t = Instant::now();
        let tail = call(&b, "logs", q.clone());
        let micros = t.elapsed().as_micros();
        assert_eq!(tail["text"].as_str().unwrap().len(), 65536);
        samples.push(micros);
    }
    samples.sort();
    println!(
        "128 MiB actual file, 64 KiB JSON tail, 31 warm samples µs: min={} median={} p95={} max={}",
        samples[0], samples[15], samples[29], samples[30]
    );
}

#[test]
fn existing_unowned_directories_are_preserved() {
    let root = tempdir().unwrap();
    let foreign = root.path().join("nginx/common/conf");
    fs::create_dir_all(&foreign).unwrap();
    let path = foreign.join("nginx.conf");
    fs::write(&path, "preserve\n").unwrap();
    let opened = TestClient::open(root.path().into());
    assert!(opened.is_err());
    assert_eq!(fs::read_to_string(path).unwrap(), "preserve\n");
    assert!(!root.path().join("nginx/instance.lock").exists());
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires a locally installed nginx"]
fn macos_factory_and_legacy_startup() {
    let root = tempdir().unwrap();
    let b = TestClient::open(root.path().into()).unwrap();
    let bin = call(&b, "scan", Value::Null)[0]["bin"].clone();
    let args = json!({"bin":bin});
    let original = call(&b, "configRead", json!({}));
    let template = original["text"].as_str().unwrap();
    assert_eq!(call(&b, "configDefault", json!({})), template);
    assert!(!template.contains("_temp_path"));
    let run = root.path().join("nginx/common/run");
    fs::remove_dir(&run).unwrap();
    let external = root.path().join("outside");
    fs::create_dir(&external).unwrap();
    std::os::unix::fs::symlink(&external, &run).unwrap();
    assert_eq!(
        b.dispatch("start", args.clone()).unwrap_err().code,
        "outsideRoot"
    );
    assert_eq!(fs::read_dir(&external).unwrap().count(), 0);
    fs::remove_file(&run).unwrap();
    let running = call(&b, "start", args.clone());
    assert_eq!(running["state"], "running");
    let sockets = std::process::Command::new("/usr/sbin/lsof")
        .args([
            "-a",
            "-p",
            &running["pid"].to_string(),
            "-iTCP",
            "-sTCP:LISTEN",
        ])
        .output()
        .unwrap();
    assert_eq!(sockets.status.code(), Some(1));
    assert!(sockets.stdout.is_empty() && sockets.stderr.is_empty());
    call(&b, "stop", args.clone());
    assert!(run.is_dir());
    let first = call(&b, "configRead", json!({}));
    let text = first["text"].as_str().unwrap();
    assert_eq!(text.matches("_temp_path run/").count(), 5);
    let account = std::process::Command::new("/usr/bin/id")
        .arg("-un")
        .output()
        .unwrap();
    assert!(account.status.success());
    let username = String::from_utf8(account.stdout).unwrap();
    assert!(text.starts_with(&format!("user {};\n", username.trim())));
    assert_eq!(call(&b, "configDefault", json!({})), template);
    assert_eq!(call(&b, "start", args.clone())["state"], "running");
    call(&b, "stop", args.clone());
    assert_eq!(call(&b, "configRead", json!({})), first);
    let old = text.replace("    proxy_temp_path run/proxy_temp;\n", "");
    let saved = call(
        &b,
        "configSave",
        json!({"revision":first["revision"],"text":old}),
    );
    call(&b, "check", args.clone());
    assert_eq!(
        call(&b, "configRead", json!({}))["revision"],
        saved["revision"]
    );
    assert_eq!(call(&b, "start", args.clone())["state"], "running");
    call(&b, "stop", args);
    let repaired = call(&b, "configRead", json!({}));
    assert_eq!(
        repaired["text"]
            .as_str()
            .unwrap()
            .matches("proxy_temp_path run/proxy_temp;")
            .count(),
        1
    );
    assert_eq!(
        repaired["text"]
            .as_str()
            .unwrap()
            .replace("    proxy_temp_path run/proxy_temp;\n", ""),
        old
    );
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires a locally installed nginx"]
fn factory_mime_types_are_effective() {
    let temp = tempdir().unwrap();
    let b = TestClient::open(temp.path().into()).unwrap();
    let bin = call(&b, "scan", Value::Null)[0]["bin"].clone();
    let port = available();
    let config = call(&b, "configRead", json!({}));
    let web = temp.path().join("www");
    fs::create_dir(&web).unwrap();
    for file in ["style.css", "unknown.flyenv"] {
        fs::write(web.join(file), "mime sample").unwrap();
    }
    let text = config["text"].as_str().unwrap().replacen(
        "http {",
        &format!(
            "http {{\n    server {{ listen 127.0.0.1:{port}; root \"{}\"; }}",
            web.display()
        ),
        1,
    );
    call(
        &b,
        "configSave",
        json!({"revision":config["revision"],"text":text}),
    );
    assert_eq!(call(&b, "start", json!({"bin":bin}))["state"], "running");
    for (file, mime) in [
        ("style.css", "text/css"),
        ("unknown.flyenv", "application/octet-stream"),
    ] {
        let mut socket = TcpStream::connect(("127.0.0.1", port)).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        write!(socket, "GET /{file} HTTP/1.0\r\nHost: localhost\r\n\r\n").unwrap();
        let mut response = String::new();
        socket.read_to_string(&mut response).unwrap();
        assert!(
            response.contains(&format!("Content-Type: {mime}\r\n")),
            "{response}"
        );
        assert!(response.ends_with("mime sample"));
    }
    call(&b, "stop", json!({"bin":bin}));
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires an installed nginx"]
fn startup_prepares_only_legacy_php_sites_and_preserves_local_logs() {
    let temp = tempdir().unwrap();
    let b = TestClient::open(temp.path().into()).unwrap();
    let bin = call(&b, "scan", Value::Null)[0]["bin"].clone();
    let args = json!({"bin":bin});
    let hosts = temp.path().join("hosts/host.json");
    b.route("hosts.ext.sites", json!({})).unwrap();
    let rows = json!([
        {"id":1,"phpVersion":83,"type":"php"},
        {"id":2,"phpVersion":83},
        {"id":3,"phpVersion":82},
        {"id":4,"phpVersion":81,"type":"node"},
        {"id":5,"phpVersion":80,"legacyReview":true},
        {"id":6,"phpVersion":0},
        {"id":7,"phpVersion":"79"},
        {"id":8},
        {"id":9,"phpVersion":78}
    ]);
    fs::write(&hosts, rows.to_string()).unwrap();
    let prefix = temp.path().join("nginx/common");
    let include = |minor| prefix.join(format!("conf/enable-php-{minor}.conf"));
    let outside = temp.path().join("unmanaged");
    std::os::unix::fs::symlink(&outside, include(78)).unwrap();
    fs::write(include(82), "# preserve").unwrap();
    let log = prefix.join("logs/custom.log");
    use std::os::unix::fs::PermissionsExt;
    fs::write(&log, "old").unwrap();
    fs::set_permissions(&log, fs::Permissions::from_mode(0o400)).unwrap();
    call(&b, "check", args.clone());
    assert!(!include(83).exists());
    let access = prefix.join("logs/access.log");
    fs::write(&access, "existing log").unwrap();
    fs::set_permissions(&access, fs::Permissions::from_mode(0o400)).unwrap();
    let failure = b.dispatch("start", args.clone()).unwrap_err();
    assert_eq!(failure.code, "permission", "{failure:?}");
    assert!(
        failure.message.contains("access.log") && failure.message.contains("Permission denied"),
        "{failure:?}"
    );
    assert_eq!(fs::read_to_string(&access).unwrap(), "existing log");
    assert!(fs::read_dir(prefix.join("logs")).unwrap().all(|e| {
        !e.unwrap()
            .file_name()
            .to_string_lossy()
            .contains(".previous-")
    }));
    fs::set_permissions(&access, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(fs::read_to_string(&log).unwrap(), "old");
    assert_eq!(fs::read_to_string(include(82)).unwrap(), "# preserve");
    let snippet = fs::read_to_string(include(83)).unwrap();
    assert!(snippet.contains("phpwebstudy-php-cgi-83.sock"));
    assert!(!snippet.contains("##VERSION##"));
    for other in [81, 80, 79, 0] {
        assert!(!include(other).exists());
    }

    let write_only = prefix.join("logs/write-only");
    fs::write(&write_only, "preserve").unwrap();
    fs::set_permissions(&write_only, fs::Permissions::from_mode(0o200)).unwrap();

    let conf = prefix.join("conf/nginx.conf");
    let mixed = fs::read_to_string(&conf)
        .unwrap()
        .replacen("http {\n", "http {\r\n", 1)
        .replace("    proxy_temp_path run/proxy_temp;\n", "");
    fs::write(&conf, &mixed).unwrap();
    fs::write(include(83), "# custom").unwrap();
    let running = call(&b, "start", args.clone());
    assert_eq!(running["state"], "running");
    fs::set_permissions(&access, fs::Permissions::from_mode(0o400)).unwrap();
    let failure = b.dispatch("restart", args.clone()).unwrap_err();
    assert_eq!(failure.code, "permission");
    assert!(failure.message.contains("access.log"));
    let current = call(&b, "status", Value::Null);
    assert_eq!(current["state"], "running");
    assert_eq!(current["pid"], running["pid"]);
    assert_eq!(fs::read_to_string(&access).unwrap(), "existing log");
    fs::set_permissions(&access, fs::Permissions::from_mode(0o600)).unwrap();
    call(&b, "stop", args);
    assert!(include(78).is_symlink() && !outside.exists());
    fs::set_permissions(&write_only, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(fs::read_to_string(write_only).unwrap(), "preserve");
    assert_eq!(fs::read_to_string(log).unwrap(), "old");
    assert_eq!(fs::read_to_string(conf).unwrap(), mixed);
    assert_eq!(fs::read_to_string(include(83)).unwrap(), "# custom");
    assert_eq!(fs::read_to_string(hosts).unwrap(), rows.to_string());
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires an installed nginx"]
fn startup_protects_live_pid_and_refuses_redirected_log() {
    let temp = tempdir().unwrap();
    let b = TestClient::open(temp.path().into()).unwrap();
    let bin = call(&b, "scan", Value::Null)[0]["bin"].clone();
    let args = json!({"bin":bin});
    let logs = temp.path().join("nginx/common/logs");
    let pidfile = logs.join("nginx.pid");
    let owner = std::process::id().to_string();
    fs::write(&pidfile, &owner).unwrap();
    let main = temp.path().join("nginx/common/conf/nginx.conf");
    let before = fs::read(&main).unwrap();
    let err = b.dispatch("start", args.clone()).unwrap_err();
    assert_eq!(err.code, "inUse", "{err:?}");
    assert_eq!(fs::read_to_string(&pidfile).unwrap(), owner);
    assert_eq!(fs::read(&main).unwrap(), before);
    let log = logs.join("access.log");
    assert!(!log.exists());
    fs::remove_file(&pidfile).unwrap();
    let outside = temp.path().join("outside");
    fs::write(&outside, "unmanaged").unwrap();
    std::os::unix::fs::symlink(&outside, &log).unwrap();
    let err = b.dispatch("start", args).unwrap_err();
    assert_eq!(err.code, "outsideRoot", "{err:?}");
    assert!(log.is_symlink());
    assert_eq!(fs::read_to_string(&outside).unwrap(), "unmanaged");
    assert!(!pidfile.exists());
}
