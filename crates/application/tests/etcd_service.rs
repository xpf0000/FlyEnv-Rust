//! Real macOS frontend routes, private members and local etcdctl clients.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    net::{TcpListener, TcpStream},
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::Command,
};

fn call(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}
fn save(app: &AppContext, text: &str) -> Value {
    let doc = call(app, "etcd.configRead", json!({}));
    call(
        app,
        "etcd.configSave",
        json!({"text":text,"revision":doc["revision"]}),
    )
}
fn select(app: &AppContext, root: &Path, bin: &Path) {
    let rows = call(app, "etcd.scan", json!({"dirs":[root]}));
    assert!(
        rows.as_array()
            .unwrap()
            .iter()
            .any(|row| row["bin"] == json!(bin)),
        "{rows}"
    );
    call(
        app,
        "etcdPreferences.save",
        json!({"selected":bin,"notes":{},"dirs":[root]}),
    );
}
fn ctl(bin: &Path, port: u16, args: &[&str]) -> String {
    let out = Command::new(bin.with_file_name("etcdctl"))
        .env_clear()
        .current_dir(bin.parent().unwrap())
        .args([
            format!("--endpoints=http://127.0.0.1:{port}"),
            "--command-timeout=3s".into(),
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}
fn listeners(pid: u64, ports: [u16; 2]) {
    let out = Command::new("/usr/sbin/lsof")
        .args([
            "-nP",
            "-a",
            "-p",
            &pid.to_string(),
            "-iTCP",
            "-sTCP:LISTEN",
            "-Fn",
        ])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    for port in ports {
        assert!(
            text.lines().any(|s| s == format!("n127.0.0.1:{port}")),
            "{text}"
        );
    }
}
#[test]
#[ignore = "requires two macOS release directories in FLYENV_TEST_ETCD_BINS"]
fn real_members_with_private_ports_and_reopen() {
    let originals: Vec<_> =
        env::split_paths(&env::var_os("FLYENV_TEST_ETCD_BINS").unwrap()).collect();
    assert_eq!(originals.len(), 2);
    let temp = tempfile::tempdir().unwrap();
    let tmp = temp.path().canonicalize().unwrap();
    if env::var_os("FLYENV_ETCD_TEST_CHILD").is_none() {
        let status = Command::new(env::current_exe().unwrap())
            .env("FLYENV_ETCD_TEST_CHILD", "1")
            .env("HOME", &tmp)
            .env("FLYENV_DATA_ROOT", tmp.join("legacy"))
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .args([
                "--ignored",
                "--exact",
                "real_members_with_private_ports_and_reopen",
                "--nocapture",
            ])
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    let root = tmp.join("app");
    let installs = tmp.join("local releases");
    let mut bins = vec![];
    for original in originals {
        let dir = installs.join(bins.len().to_string());
        fs::create_dir_all(&dir).unwrap();
        let bin = dir.join("etcd");
        fs::copy(&original, &bin).unwrap();
        symlink(original.with_file_name("etcdctl"), dir.join("etcdctl")).unwrap();
        bins.push(bin);
    }
    let api = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let peer = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let ports = [
        api.local_addr().unwrap().port(),
        peer.local_addr().unwrap().port(),
    ];
    drop((api, peer));
    let mut versions = vec![];
    for (i, bin) in bins.iter().enumerate() {
        let app = AppContext::open(root.clone()).unwrap();
        select(&app, &installs, bin);
        let doc = call(&app, "etcd.configRead", json!({}));
        let template = call(&app, "etcd.configDefault", json!({}));
        let yaml = template
            .as_str()
            .unwrap()
            .replace("2379", &ports[0].to_string())
            .replace("2380", &ports[1].to_string())
            + "\n# retained comment\n";
        let saved = save(&app, &yaml);
        assert_eq!(saved["text"], yaml);
        if i == 0 {
            assert!(
                app.request(
                    "etcd.configSave",
                    &json!({"revision":doc["revision"],"text":yaml}).to_string()
                )
                .is_err()
            )
        }
        let start = call(&app, "etcd.start", json!({"bin":bin}));
        assert_eq!(start["state"], "running");
        let pid = start["pid"].as_u64().unwrap();
        listeners(pid, ports);
        let status: Value =
            serde_json::from_str(&ctl(bin, ports[0], &["endpoint", "status", "-w", "json"]))
                .unwrap();
        assert!(status[0]["Status"]["leader"].as_u64().unwrap() > 0);
        let version = status[0]["Status"]["version"].as_str().unwrap();
        versions.push(version.to_owned());
        assert_eq!(
            ctl(bin, ports[0], &["get", "/marker", "--print-value-only"]),
            ""
        );
        assert_eq!(ctl(bin, ports[0], &["put", "/marker", version]), "OK");
        let member = root.join("etcd/profiles").join(version);
        assert!(member.join("data/member/snap/db").is_file());
        assert!(member.join("wal").is_dir());
        assert!(!bin.parent().unwrap().join("etcd-flyenv-test.etcd").exists());
        for port in ports {
            let occupied = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            let blocked = occupied.local_addr().unwrap().port();
            save(&app, &yaml.replace(&port.to_string(), &blocked.to_string()));
            let error = app
                .request(
                    "etcd.restartSaved",
                    &json!({"bin":bin,"generation":start["generation"]}).to_string(),
                )
                .unwrap_err();
            assert_eq!(error.code, "listen");
            assert_eq!(call(&app, "etcd.status", json!({}))["pid"], pid);
            assert_eq!(
                ctl(bin, ports[0], &["get", "/marker", "--print-value-only"]),
                version
            );
        }
        let unsafe_path = bin.parent().unwrap().join("old member");
        save(
            &app,
            &format!("{yaml}data-dir: 'old member' # legacy cwd\n"),
        );
        let error = app
            .request(
                "etcd.restartSaved",
                &json!({"bin":bin,"generation":start["generation"]}).to_string(),
            )
            .unwrap_err();
        assert!(error.message.contains(unsafe_path.to_str().unwrap()));
        assert!(!unsafe_path.exists());
        save(&app, &yaml);
        let kind = format!("out:{version}:{}", bin.display());
        let stdout = call(&app, "etcd.logs", json!({"kind":kind}));
        assert_eq!(stdout["exists"], true);
        assert!(stdout["text"].as_str().unwrap().contains("etcd"));
        let old_id = stdout["cursor"]["id"].clone();
        let errkind = format!("error:{version}:{}", bin.display());
        assert_eq!(
            call(&app, "etcd.logs", json!({"kind":errkind}))["exists"],
            true
        );
        call(&app, "etcd.stopVersion", json!({"bin":bin}));
        for port in ports {
            assert!(TcpStream::connect(("127.0.0.1", port)).is_err())
        }
        let log = PathBuf::from(stdout["path"].as_str().unwrap());
        fs::rename(&log, log.with_extension("old")).unwrap();
        fs::write(&log, "replacement").unwrap();
        assert!(
            app.request(
                "etcd.logClear",
                &json!({"kind":kind,"expectedId":old_id}).to_string()
            )
            .is_err()
        );
        assert_eq!(fs::read_to_string(log).unwrap(), "replacement");
        println!(
            "etcd {version}: PID {pid}, client {}, peer {}, leader, put, TERM, stale log rejected",
            ports[0], ports[1]
        );
        drop(app);
    }
    let app = AppContext::open(root.clone()).unwrap();
    for (i, bin) in bins.iter().enumerate() {
        select(&app, &installs, bin);
        let state = call(&app, "etcd.start", json!({"bin":bin}));
        assert_eq!(
            ctl(bin, ports[0], &["get", "/marker", "--print-value-only"]),
            versions[i]
        );
        call(&app, "etcd.stop", json!({"bin":bin}));
        println!(
            "reopened {} PID {}: isolated KV restored",
            versions[i], state["pid"]
        );
    }
    let fake = installs.join("cli");
    fs::create_dir(&fake).unwrap();
    let bin = fake.join("etcd");
    fs::write(&bin, "#!/bin/sh\necho 'etcdctl version: 3.9.0'\n").unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    let dup = installs.join("same version");
    fs::create_dir(&dup).unwrap();
    let copy = dup.join("etcd");
    fs::copy(&bins[0], &copy).unwrap();
    let alias = installs.join("alias");
    fs::create_dir(&alias).unwrap();
    symlink(&bins[0], alias.join("etcd")).unwrap();
    let list = call(
        &app,
        "application.installed",
        json!({"targets":[{"module":"etcd","dirs":[installs]}],"mode":"refresh"}),
    );
    let rows = list[0]["items"].as_array().unwrap();
    for path in [&copy, &bins[0]] {
        assert_eq!(
            rows.iter().filter(|row| row["bin"] == json!(path)).count(),
            1
        );
    }
    assert!(
        list[0]["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["bin"] == json!(bin))
    );
    assert!(
        app.request("etcd.startVersion", &json!({"bin":bin}).to_string())
            .is_err()
    );

    select(&app, &installs, &bins[0]);
    let first = call(&app, "etcd.start", json!({"bin":bins[0]}));
    for route in ["etcd.startVersion", "etcd.stopVersion"] {
        assert!(
            app.request(route, &json!({"bin":bins[1]}).to_string())
                .is_err()
        );
        assert_eq!(call(&app, "etcd.status", json!({}))["pid"], first["pid"]);
    }
    let old_cfg = call(&app, "etcd.configRead", json!({}));
    let config = root.join("etcd/etcd.yaml");
    fs::write(&config, "listen-client-urls: [unterminated\n").unwrap();
    let active = call(&app, "etcd.status", json!({}));
    assert_eq!(
        app.request(
            "etcd.restartSaved",
            &json!({"bin":bins[0],"generation":active["generation"]}).to_string()
        )
        .unwrap_err()
        .code,
        "config"
    );
    assert_eq!(call(&app, "etcd.status", json!({}))["pid"], first["pid"]);
    save(&app, old_cfg["text"].as_str().unwrap());
    let errlog = root
        .join("etcd")
        .join(format!("etcd-{}-start-error.log", versions[0]));
    let preserved = tmp.join("untouched log");
    fs::write(&preserved, "private fixture").unwrap();
    fs::rename(&errlog, errlog.with_extension("prior")).unwrap();
    symlink(&preserved, &errlog).unwrap();
    let active = call(&app, "etcd.status", json!({}));
    assert!(
        app.request(
            "etcd.restartSaved",
            &json!({"bin":bins[0],"generation":active["generation"]}).to_string()
        )
        .is_err()
    );
    assert_eq!(call(&app, "etcd.status", json!({}))["pid"], first["pid"]);
    assert_eq!(fs::read_to_string(&preserved).unwrap(), "private fixture");
    fs::remove_file(&errlog).unwrap();
    fs::rename(errlog.with_extension("prior"), &errlog).unwrap();
    let bad = installs.join("fails on start");
    fs::create_dir(&bad).unwrap();
    let b = bad.join("etcd");
    let count = bad.join("probe-count");
    let script = format!(
        "#!/bin/sh\nif [ \"$1\" = --version ]; then echo x >> '{}'; echo 'etcd Version: 3.0.99'; exit 0; fi\necho CURRENT-ETCD-FAILURE >&2\nexit 42\n",
        count.display()
    );
    fs::write(&b, script).unwrap();
    fs::set_permissions(&b, fs::Permissions::from_mode(0o755)).unwrap();
    let query = json!({"targets":[{"module":"etcd","dirs":[installs]}],"mode":"refresh"});
    for _ in 0..2 {
        call(&app, "application.installed", query.clone());
    }
    assert_eq!(fs::read_to_string(&count).unwrap().lines().count(), 1);
    let profile = root.join("etcd/profiles/3.0.99");
    fs::create_dir_all(&profile).unwrap();
    fs::write(profile.join("unclaimed"), "existing member material").unwrap();
    assert_eq!(
        app.request("etcd.start", &json!({"bin":b}).to_string())
            .unwrap_err()
            .code,
        "ownership"
    );
    assert_eq!(
        fs::read_to_string(profile.join("unclaimed")).unwrap(),
        "existing member material"
    );
    assert_eq!(call(&app, "etcd.status", json!({}))["pid"], first["pid"]);
    fs::remove_file(profile.join("unclaimed")).unwrap();
    fs::write(
        root.join("etcd/etcd-3.0.99-start-error.log"),
        "HISTORICAL-ERROR\n",
    )
    .unwrap();
    let failure = app
        .request("etcd.start", &json!({"bin":b}).to_string())
        .unwrap_err();
    assert!(
        failure.message.contains("CURRENT-ETCD-FAILURE")
            && failure.message.contains("Restored prior")
            && !failure.message.contains("HISTORICAL-ERROR"),
        "{}",
        failure.message
    );
    assert!(!profile.join(".flyenv-release").exists());
    assert_eq!(
        ctl(
            &bins[0],
            ports[0],
            &["get", "/marker", "--print-value-only"]
        ),
        versions[0]
    );
    for replacement in [Some(&bins[1]), Some(&copy), None] {
        // The candidate stops the old member first and signals when rollback is imminent.
        let started = bad.join("candidate-entered");
        let resume = bad.join("release");
        let script = format!(
            "#!/bin/sh\nif [ \"$1\" = --version ]; then echo 'etcd Version: 3.0.99'; exit 0; fi\n: > '{}'\ni=0; while [ ! -f '{}' ] && [ $i -lt 120 ]; do /bin/sleep 0.1; i=$((i+1)); done\necho CANDIDATE-EXIT >&2\nexit 42\n",
            started.display(),
            resume.display()
        );
        fs::write(&b, script).unwrap();
        call(&app, "application.installed", query.clone());
        let old_file = bins[0].with_file_name("etcd-original");
        let db = root
            .join("etcd/profiles")
            .join(&versions[0])
            .join("data/member/snap/db");
        std::thread::scope(|scope| {
            let switch = scope.spawn(|| app.request("etcd.start", &json!({"bin":b}).to_string()));
            let limit = std::time::Instant::now() + std::time::Duration::from_secs(10);
            while !started.is_file() && std::time::Instant::now() < limit {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            assert!(started.is_file(), "candidate never entered startup");
            let previous = fs::read(&db).unwrap();
            let Some(replacement) = replacement else {
                let held = tmp.join("detached-db");
                fs::rename(&db, &held).unwrap();
                fs::copy(&held, &db).unwrap();
                fs::write(&resume, "resume").unwrap();
                let error = switch.join().unwrap().unwrap_err();
                assert_eq!(error.code, "recovery");
                assert!(
                    error.message.contains("CANDIDATE-EXIT")
                        && error.message.contains("member changed"),
                    "{}",
                    error.message
                );
                assert!(TcpStream::connect(("127.0.0.1", ports[0])).is_err());
                assert_eq!(fs::read(&db).unwrap(), previous);
                fs::remove_file(&db).unwrap();
                fs::rename(&held, &db).unwrap();
                println!(
                    "rollback refused a substituted member file; neither version is listening"
                );
                return;
            };
            fs::rename(&bins[0], &old_file).unwrap();
            fs::copy(replacement, &bins[0]).unwrap();
            let rows = call(&app, "application.installed", query.clone());
            let observed = rows[0]["items"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["bin"] == json!(bins[0]))
                .unwrap();
            assert_eq!(
                observed["version"],
                if replacement == &copy {
                    &versions[0]
                } else {
                    &versions[1]
                }
                .as_str()
            );
            fs::write(&resume, "resume").unwrap();
            let error = switch.join().unwrap().unwrap_err();
            assert!(
                error.message.contains("CANDIDATE-EXIT")
                    && error
                        .message
                        .contains("installation changed since the launch plan"),
                "{}",
                error.message
            );
            assert!(TcpStream::connect(("127.0.0.1", ports[0])).is_err());
            assert_eq!(fs::read(&db).unwrap(), previous);
        });
        if replacement.is_some() {
            fs::rename(&old_file, &bins[0]).unwrap();
        }
        fs::remove_file(started).unwrap();
        fs::remove_file(resume).unwrap();
        select(&app, &installs, &bins[0]);
        call(&app, "etcd.start", json!({"bin":bins[0]}));
        assert_eq!(
            ctl(
                &bins[0],
                ports[0],
                &["get", "/marker", "--print-value-only"]
            ),
            versions[0]
        );
    }
    let live = call(&app, "etcd.status", json!({}));
    let profile = root.join("etcd/profiles").join(&versions[0]);
    let wal = fs::read_dir(profile.join("wal"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|v| v == "wal"))
        .unwrap();
    for path in [
        profile.join("data/member/snap/db"),
        wal,
        profile.join("wal"),
        profile.join("data/member/snap"),
    ] {
        let prior = path.metadata().unwrap().permissions();
        let mode = if path.is_dir() { 0o500 } else { 0o400 };
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
        assert_eq!(
            ctl(
                &bins[0],
                ports[0],
                &["get", "/marker", "--print-value-only"]
            ),
            versions[0]
        );
        for route in ["etcd.check", "etcd.restart", "etcd.restartSaved"] {
            let error = app
                .request(
                    route,
                    &json!({"bin":bins[0],"generation":live["generation"]}).to_string(),
                )
                .unwrap_err();
            assert_eq!(error.code, "permission", "{route}: {}", error.message);
            let status = call(&app, "etcd.status", json!({}));
            assert_eq!(status["pid"], live["pid"]);
            assert_eq!(status["generation"], live["generation"]);
        }
        fs::set_permissions(path, prior).unwrap();
    }
    let held_data = tmp.join("held-data");
    let held_wal = tmp.join("held-wal");
    let assert_preserved = || {
        for (route, bin) in [
            ("etcd.restartSaved", &bins[0]),
            ("etcd.restart", &bins[0]),
            ("etcd.start", &bins[1]),
        ] {
            let result = app.request(
                route,
                &json!({"bin":bin,"generation":live["generation"]}).to_string(),
            );
            assert_eq!(result.unwrap_err().code, "ownership", "{route}");
            assert_eq!(call(&app, "etcd.status", json!({})), live);
        }
        listeners(live["pid"].as_u64().unwrap(), ports);
        assert_eq!(
            ctl(
                &bins[0],
                ports[0],
                &["get", "/marker", "--print-value-only"]
            ),
            versions[0]
        );
    };
    let data = profile.join("data");
    let journal = profile.join("wal");
    fs::rename(&data, &held_data).unwrap();
    fs::rename(&journal, &held_wal).unwrap();
    assert_preserved();
    assert!(!data.exists() && !journal.exists());
    fs::rename(&held_data, &data).unwrap();
    fs::create_dir(&journal).unwrap();
    assert_preserved();
    // A plausible WAL in another directory must not let the replacement take over.
    let segment = fs::read_dir(&held_wal)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().is_some_and(|ext| ext == "wal"))
        .unwrap();
    let name = segment.file_name().unwrap();
    fs::copy(&segment, journal.join(name)).unwrap();
    assert_preserved();
    fs::remove_file(journal.join(name)).unwrap();
    fs::remove_dir(&journal).unwrap();
    fs::rename(&held_wal, &journal).unwrap();
    let db = data.join("member/snap/db");
    let held_db = tmp.join("held-db");
    fs::rename(&db, &held_db).unwrap();
    fs::copy(&held_db, &db).unwrap();
    assert_preserved();
    fs::remove_file(&db).unwrap();
    fs::rename(&held_db, &db).unwrap();
    println!(
        "detached member and substituted db or WAL: refused, PID {} retained both listeners and KV",
        live["pid"]
    );
    let live = call(
        &app,
        "etcd.restartSaved",
        json!({"bin":bins[0],"generation":live["generation"]}),
    );
    assert_eq!(live["state"], "running");
    listeners(live["pid"].as_u64().unwrap(), ports);
    assert_eq!(
        ctl(
            &bins[0],
            ports[0],
            &["get", "/marker", "--print-value-only"]
        ),
        versions[0]
    );
    let release_marker = profile.join(".flyenv-release");
    let held = tmp.join("held-release-marker");
    fs::rename(&release_marker, &held).unwrap();
    assert_eq!(
        app.request("etcd.start", &json!({"bin":bins[1]}).to_string())
            .unwrap_err()
            .code,
        "ownership"
    );
    assert_eq!(call(&app, "etcd.status", json!({})), live);
    fs::rename(&held, &release_marker).unwrap();
    fs::rename(&errlog, &held).unwrap();
    symlink(&preserved, &errlog).unwrap();
    assert!(
        app.request("etcd.start", &json!({"bin":bins[1]}).to_string())
            .is_err()
    );
    assert_eq!(call(&app, "etcd.status", json!({})), live);
    fs::remove_file(&errlog).unwrap();
    fs::rename(&held, &errlog).unwrap();
    let saved_bin = bins[0].with_file_name("running-actual");
    fs::rename(&bins[0], &saved_bin).unwrap();
    fs::copy(&bins[1], &bins[0]).unwrap();
    call(&app, "application.installed", query.clone());
    let detached = call(&app, "etcd.status", json!({}));
    for field in ["state", "pid", "bin", "generation"] {
        assert_eq!(detached[field], live[field]);
    }
    assert!(
        detached["error"]
            .as_str()
            .is_some_and(|message| message.contains(&versions[0]))
    );
    for route in [
        "etcd.startVersion",
        "etcd.stopVersion",
        "etcd.start",
        "etcd.restart",
        "etcd.restartSaved",
    ] {
        let error = app
            .request(
                route,
                &json!({"bin":bins[0],"generation":live["generation"]}).to_string(),
            )
            .unwrap_err();
        assert_eq!(
            error.code, "installationChanged",
            "{route}: {}",
            error.message
        );
        assert_eq!(call(&app, "etcd.status", json!({})), detached);
    }
    assert_eq!(
        ctl(
            &bins[0],
            ports[0],
            &["get", "/marker", "--print-value-only"]
        ),
        versions[0]
    );
    println!(
        "read-only db, WAL and directories; same-path replacement: refused, PID {} and generation {} preserved",
        live["pid"], live["generation"]
    );
    call(&app, "etcd.stop", json!({}));
    fs::remove_file(root.join("etcd/etcd.yaml.default")).unwrap();
    drop(app);
    let reopened = AppContext::open(root.clone()).unwrap();
    assert!(call(&reopened, "etcd.configDefault", json!({})).is_null());
    assert!(root.join("etcd/etcd.yaml").is_file());
    println!(
        "invalid CLI, real same-version copies, symlink dedup, one version probe, failure/rollback + untouched prior member verified"
    );
}
