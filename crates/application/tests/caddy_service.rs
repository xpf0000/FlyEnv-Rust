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
    for _ in 0..2 {
        assert_eq!(call(&context, "caddy.ext.reloadChanged", json!({})), false);
    }
    assert_eq!(call(&context, "caddy.status", json!({})), running);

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
        let diagnostic = call(&app, "caddy.logs", json!({"kind":"error"}));
        assert!(
            diagnostic["text"]
                .as_str()
                .unwrap()
                .contains("address already in use"),
            "actual engine error missing"
        );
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

#[test]
#[ignore = "requires two real Caddy binaries in FLYENV_TEST_CADDY_BINS"]
fn both_engines_rotate_the_owned_journal_and_continue_after_clear() {
    use std::{fs, os::unix::fs::MetadataExt, thread, time::Instant};
    let bins: Vec<_> = env::split_paths(&env::var_os("FLYENV_TEST_CADDY_BINS").unwrap())
        .map(|b| b.canonicalize().unwrap())
        .collect();
    for bin in bins {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap().join("data");
        let app = AppContext::open(root.clone()).unwrap();
        let owner = root.join("caddy");
        let journal = owner.join("caddy.log");
        let dirs = [bin.parent().unwrap()];
        call(&app, "caddy.scan", json!({"dirs":dirs}));
        call(
            &app,
            "caddyPreferences.save",
            json!({"selected":bin,"dirs":dirs,"notes":{}}),
        );
        let config = call(&app, "caddy.configRead", json!({}));
        let factory = config["text"].as_str().unwrap();
        for setting in ["roll_size 1gb", "roll_keep 5", "roll_keep_for 720h"] {
            assert!(factory.contains(setting), "{setting}");
        }
        let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let changed = factory
            .replace(":8180", &format!(":{port}"))
            .replace("roll_size 1gb", "roll_size 1mib");
        call(
            &app,
            "caddy.configSave",
            json!({"text":changed,"revision":config["revision"]}),
        );
        call(&app, "caddy.check", json!({"bin":bin}));
        assert!(!journal.exists(), "Validation must use disposable outputs");
        call(&app, "caddy.start", json!({"bin":bin}));
        let initial = journal.metadata().unwrap().ino();
        let padding = "a".repeat(12 * 1024);
        for i in 0..600 {
            assert!(http(port, &format!("/rotate-{i}?data={padding}")).contains(" 404 "));
        }
        let archives = || {
            fs::read_dir(&owner)
                .unwrap()
                .filter_map(|entry| {
                    let path = entry.ok()?.path();
                    path.file_name()?
                        .to_str()?
                        .starts_with("caddy-flyenv-")
                        .then_some(path)
                })
                .collect::<Vec<_>>()
        };
        let deadline = Instant::now() + Duration::from_secs(4);
        while (archives().len() != 5
            || archives()
                .iter()
                .any(|p| p.extension().is_none_or(|x| x != "gz")))
            && Instant::now() < deadline
        {
            thread::sleep(Duration::from_millis(25));
        }
        assert_eq!(archives().len(), 5);
        for archive in archives() {
            assert_eq!(archive.extension().unwrap(), "gz");
            assert!(
                std::process::Command::new("/usr/bin/gzip")
                    .arg("-t")
                    .arg(archive)
                    .status()
                    .unwrap()
                    .success()
            );
        }
        assert_ne!(journal.metadata().unwrap().ino(), initial);
        let cursor = call(&app, "caddy.logs", json!({"kind":"error"}))["cursor"].clone();
        http(port, "/before-clear");
        assert!(
            call(&app, "caddy.logs", json!({"kind":"error","cursor":cursor}))["text"]
                .as_str()
                .unwrap()
                .contains("/before-clear")
        );
        let cleared = call(&app, "caddy.logClear", json!({"kind":"error"}));
        assert_eq!(cleared["text"], "");
        http(port, "/after-clear");
        let actual = fs::read(&journal).unwrap();
        assert!(
            !actual.starts_with(&[0]),
            "The live writer left a hole after clearing"
        );
        let after = call(
            &app,
            "caddy.logs",
            json!({"kind":"error","cursor":cleared["cursor"]}),
        );
        assert!(after["text"].as_str().unwrap().contains("/after-clear"));
        assert!(!after["text"].as_str().unwrap().contains("/before-clear"));
        assert_eq!(archives().len(), 5);
        assert!(fs::read(&journal).unwrap().starts_with(b"{"));
        let pid = call(&app, "caddy.status", json!({}))["pid"].clone();
        assert!(pid.is_number());
        let project = temp.path().canonicalize().unwrap().join("chosen project");
        fs::create_dir(&project).unwrap();
        fs::write(project.join("index.html"), "chosen project contents").unwrap();
        let secondary = owner.join("logs/requests.log");
        let site_config = changed
            .replace(
                owner.join("www").to_str().unwrap(),
                project.to_str().unwrap(),
            )
            .replace(
                "\tlog\n}",
                &format!(
                    "\tlog {{\n\t\toutput file \"{}\"\n\t}}\n}}",
                    secondary.display()
                ),
            );
        let current = call(&app, "caddy.configRead", json!({}));
        call(
            &app,
            "caddy.configSave",
            json!({"text":site_config,"revision":current["revision"]}),
        );
        assert!(
            !secondary.exists(),
            "Validation should leave user logs untouched"
        );
        let live = call(&app, "caddy.status", json!({}));
        call(
            &app,
            "caddy.restartSaved",
            json!({"bin":bin,"generation":live["generation"]}),
        );
        assert!(http(port, "/").ends_with("chosen project contents"));
        http(port, "/second-output");
        assert!(
            fs::read_to_string(&secondary)
                .unwrap()
                .contains("/second-output")
        );
        // A directory occupying the assigned file reports a journal failure,
        // stops the owned process and retains previously committed bytes.
        let kept = owner.join("previous-journal");
        fs::rename(&journal, &kept).unwrap();
        fs::create_dir(&journal).unwrap();
        let cached = call(&app, "caddy.configRead", json!({}));
        assert!(
            app.request(
                "caddy.configSave",
                &json!({"text":changed,"revision":cached["revision"]}).to_string()
            )
            .is_err()
        );
        // Secondary request logging no longer uses the primary journal; return
        // to the primary configuration before checking a live output failure.
        fs::remove_dir(&journal).unwrap();
        fs::rename(&kept, &journal).unwrap();
        call(
            &app,
            "caddy.configSave",
            json!({"text":changed,"revision":cached["revision"]}),
        );
        let live = call(&app, "caddy.status", json!({}));
        call(
            &app,
            "caddy.restartSaved",
            json!({"bin":bin,"generation":live["generation"]}),
        );
        fs::rename(&journal, &kept).unwrap();
        fs::create_dir(&journal).unwrap();
        http(port, "/journal-failure");
        let deadline = Instant::now() + Duration::from_secs(6);
        loop {
            let state = call(&app, "caddy.status", json!({}));
            if state["state"] == "error" {
                assert!(state["error"].as_str().unwrap().contains("journal"));
                assert!(state["pid"].is_null());
                break;
            }
            assert!(
                Instant::now() < deadline,
                "Journal failure did not stop Caddy"
            );
            thread::sleep(Duration::from_millis(20));
        }
        assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
        fs::remove_dir(&journal).unwrap();
        fs::rename(&kept, &journal).unwrap();
        assert!(
            fs::read_to_string(&journal)
                .unwrap()
                .contains("/after-clear")
        );
        let explicit = changed
            .replace("roll_keep 5", "")
            .replace("roll_keep_for 720h", "");
        let current = call(&app, "caddy.configRead", json!({}));
        let saved = call(
            &app,
            "caddy.configSave",
            json!({"text":explicit, "revision":current["revision"]}),
        );
        let started = call(&app, "caddy.start", json!({"bin":bin}));
        for i in 0..650 {
            assert!(http(port, &format!("/explicit-{i}?q={padding}")).contains(" 404 "));
        }
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline && archives().len() != 10 {
            thread::sleep(Duration::from_millis(25));
        }
        assert_eq!(
            archives().len(),
            10,
            "explicit writer must retain Caddy's default count"
        );
        let unsupported =
            explicit.replace("roll_size 1mib", "roll_size 1mib\n\t\t\troll_local_time");
        let error = app
            .request(
                "caddy.configSave",
                &json!({"text":unsupported, "revision":saved["revision"]}).to_string(),
            )
            .unwrap_err();
        assert!(
            error.message.contains("roll_local_time"),
            "{}",
            error.message
        );
        assert_eq!(
            call(&app, "caddy.configRead", json!({}))["revision"],
            saved["revision"]
        );
        assert_eq!(call(&app, "caddy.status", json!({}))["pid"], started["pid"]);
        assert!(http(port, "/after-rejected-writer").contains(" 404 "));
        app.shutdown().unwrap();
        eprintln!(
            "{} private port {port}, template keeps five archives, explicit file keeps ten, rejected writer preserved PID {}",
            bin.display(),
            started["pid"]
        );
    }
}

#[test]
#[ignore = "requires a real Caddy binary in FLYENV_TEST_CADDY_BINS"]
fn watch_external_edits_without_adopting_an_invalid_or_transient_file() {
    let bin = env::split_paths(&env::var_os("FLYENV_TEST_CADDY_BINS").unwrap())
        .next()
        .unwrap()
        .canonicalize()
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let app = AppContext::open(root.clone()).unwrap();
    let dirs = [bin.parent().unwrap()];
    call(&app, "caddy.scan", json!({"dirs":dirs}));
    call(
        &app,
        "caddyPreferences.save",
        json!({"selected":bin,"dirs":dirs,"notes":{}}),
    );
    let path = root.join("caddy/Caddyfile");
    let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace(":8180", &format!(":{port}"));
    std::fs::write(&path, &text).unwrap();
    let old = call(&app, "caddy.start", json!({"bin":bin}));
    let poll = || call(&app, "caddy.ext.reloadChanged", json!({}));
    assert_eq!(poll(), false);
    std::fs::write(&path, "broken {").unwrap();
    assert_eq!(poll(), false);
    assert!(app.request("caddy.ext.reloadChanged", "{}").is_err());
    assert_eq!(poll(), false);
    assert_eq!(call(&app, "caddy.status", json!({}))["pid"], old["pid"]);
    assert!(http(port, "/").contains("FlyEnv Caddy"));
    for body in ["intermediate", "final"] {
        std::fs::write(
            &path,
            text.replace("file_server", &format!("respond {body}")),
        )
        .unwrap();
        assert_eq!(poll(), false);
    }
    assert_eq!(poll(), true);
    assert!(http(port, "/").ends_with("final"));
    assert_eq!(poll(), false);
    call(&app, "caddy.stop", json!({}));
    assert_eq!(poll(), false);
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "downloads the official macOS Caddy release into a temporary application root"]
fn corrupt_static_cache_and_running_removal() {
    let version = "2.11.9";
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap().join("private");
    let app = AppContext::open(root.clone()).unwrap();
    let catalog = || {
        call(&app, "caddy.catalog", json!({}))
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["version"] == version)
            .unwrap()
            .clone()
    };
    assert_eq!(catalog()["installed"], false);
    let cache = root.join(format!("caddy/cache/caddy-{version}.tar.gz"));
    std::fs::create_dir_all(cache.parent().unwrap()).unwrap();
    std::fs::write(&cache, b"truncated archive").unwrap();
    let package = root.join(format!("caddy/packages/caddy-{version}"));
    let bin = package.join("caddy");
    let deadline = std::time::Instant::now() + Duration::from_secs(150);
    call(&app, "caddy.download", json!({"version":version}));
    loop {
        let progress = call(&app, "caddy.downloadStatus", json!({}));
        if progress["state"] == "installed" {
            break;
        }
        assert!(
            progress["state"] != "error" && std::time::Instant::now() < deadline,
            "{progress}"
        );
        std::thread::sleep(Duration::from_millis(150));
    }
    assert!(cache.metadata().unwrap().len() > 1000000);
    let identity = catalog()["removalIdentity"].clone();
    assert!(identity.is_string());
    call(&app, "caddy.scan", json!({"dirs":[]}));
    call(
        &app,
        "caddyPreferences.save",
        json!({"selected":bin,"dirs":[],"notes":{}}),
    );
    let original = call(&app, "caddy.configRead", json!({}));
    let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let config = original["text"]
        .as_str()
        .unwrap()
        .replace(":8180", &format!(":{port}"));
    call(
        &app,
        "caddy.configSave",
        json!({"text":config,"revision":original["revision"]}),
    );
    let running = call(&app, "caddy.start", json!({"bin":bin}));
    assert!(http(port, "/").contains("FlyEnv Caddy"));
    let mut request = json!({"version":version,"confirmed":true,"confirmation":"Force Delete","removalIdentity":"stale"});
    assert!(
        app.request("caddy.uninstall", &request.to_string())
            .is_err()
    );
    assert_eq!(call(&app, "caddy.status", json!({})), running);
    request["removalIdentity"] = identity;
    call(&app, "caddy.uninstall", request);
    assert!(!package.exists());
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
    assert_eq!(call(&app, "caddy.configRead", json!({}))["text"], config);
    println!(
        "Cache repaired, stale identity retained PID {}, confirmed removal released {port}",
        running["pid"]
    );
}

#[test]
fn caddy_draft_file_boundary_without_panel() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let app = AppContext::open(base.join("app")).unwrap();
    let original = call(&app, "caddy.configRead", json!({}));
    let input = base.join("source.conf");
    let output = base.join("Caddyfile-custom.conf");
    let draft = format!("# 外部配置\n{}", original["text"].as_str().unwrap());
    std::fs::write(&input, &draft).unwrap();
    let imported = app.import_config_snapshot(&input).unwrap();
    assert_eq!(imported, draft);
    app.export_config_snapshot(&output, &imported).unwrap();
    assert_eq!(std::fs::read_to_string(output).unwrap(), draft);
    let separate = base.join("other folder");
    std::fs::create_dir(&separate).unwrap();
    let copy = separate.join("Caddyfile-custom.conf");
    app.export_config_snapshot(&copy, &imported).unwrap();
    assert_eq!(std::fs::read(copy).unwrap(), draft.as_bytes());
    assert_eq!(std::fs::read(&input).unwrap(), draft.as_bytes());
    std::fs::write(&input, vec![b'x'; 5 * 1024 * 1024 + 1]).unwrap();
    assert!(app.import_config_snapshot(&input).is_err());
    assert!(
        app.export_config_snapshot(&base.join("app/caddy/Caddyfile"), &draft)
            .is_err()
    );
    assert_eq!(call(&app, "caddy.configRead", json!({})), original);
}
