//! Product routes and real authenticated SQL. Uses only installed, explicitly named binaries.
#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::Write,
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

fn api(app: &AppContext, route: &str, arg: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &arg.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}
fn sql(bin: &Path, family: &str, port: u16, query: &str, password: &str) -> Output {
    let mut auth = tempfile::NamedTempFile::new().unwrap();
    writeln!(auth, "[client]\nuser=root\npassword={password}").unwrap();
    let mut child = Command::new(bin.with_file_name(family))
        .env_clear()
        .env("HOME", auth.path().parent().unwrap())
        .arg(format!("--defaults-file={}", auth.path().display()))
        .args([
            "--protocol=TCP",
            "-h",
            "127.0.0.1",
            "-P",
            &port.to_string(),
            "--connect-timeout=2",
            "-BN",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(query.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}
fn success(bin: &Path, family: &str, port: u16, query: &str, password: &str) -> String {
    let out = sql(bin, family, port, query, password);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().into()
}
fn scan(app: &AppContext, family: &str, dirs: &[PathBuf]) -> Vec<Value> {
    api(
        app,
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":family,"dirs":dirs}]}),
    )[0]["items"]
        .as_array()
        .unwrap()
        .clone()
}
#[test]
#[ignore = "FLYENV_TEST_SQL_BINS names two installed servers from different series of the same family"]
fn two_series_preserve_authenticated_data_and_reject_foreign_targets() {
    let bins = env::split_paths(&env::var_os("FLYENV_TEST_SQL_BINS").unwrap())
        .map(|p| p.canonicalize().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(bins.len(), 2);
    let family = if bins[0].ends_with("mariadbd") {
        "mariadb"
    } else {
        "mysql"
    };
    let dirs = bins
        .iter()
        .map(|p| p.parent().unwrap().to_owned())
        .collect::<Vec<_>>();
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap().join("private data");
    let app = AppContext::open(root.clone()).unwrap();
    let rows = scan(&app, family, &dirs);
    let choose = |app: &AppContext, bin: &Path| {
        api(
            app,
            &format!("{family}Preferences.save"),
            json!({"selected":bin,"notes":{},"dirs":dirs}),
        );
    };
    let call = |app: &AppContext, op: &str, v: Value| api(app, &format!("{family}.{op}"), v);
    let mut docs = vec![];
    let mut ports = vec![];
    for (i, bin) in bins.iter().enumerate() {
        assert!(rows.iter().any(|row| row["bin"] == json!(bin)), "{rows:?}");
        choose(&app, bin);
        let target = call(&app, "ext.documentTarget", json!({"bin":bin}));
        let config = call(&app, "configRead", json!({"target":target["kind"]}));
        let default = call(&app, "configDefault", json!({"target":target["kind"]}));
        assert_eq!(config["text"], default);
        let config = if family == "mysql" && i == 0 {
            use sha2::{Digest, Sha256};
            use std::os::unix::fs::MetadataExt;
            let profile = root.join("mysql");
            let uid = profile.metadata().unwrap().uid();
            let digest = format!(
                "{:x}",
                Sha256::digest(profile.as_os_str().as_encoded_bytes())
            );
            let series = target["series"].as_str().unwrap();
            let file = profile.join(format!("my-{series}.cnf"));
            let endpoint = Path::new("/tmp")
                .canonicalize()
                .unwrap()
                .join(format!("flyenv-db-{uid}-{}/{series}.sock", &digest[..24]));
            let legacy = default.as_str().unwrap().replace(
                "datadir=",
                &format!("port = 3306\nsocket=\"{}\"\ndatadir=", endpoint.display()),
            );
            let customized = legacy.replace("3306", "3333") + "# keep\n";
            fs::write(&file, &customized).unwrap();
            assert_eq!(call(&app, "configRead", json!({}))["text"], customized);
            fs::write(&file, &legacy).unwrap();
            let migrated = call(&app, "configRead", json!({}));
            assert_eq!(migrated["text"], default);
            assert_eq!(fs::read_to_string(file).unwrap(), legacy);
            migrated
        } else {
            config
        };

        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let text = config["text"].as_str().unwrap().replace("port = 3306", "")
            + &format!("\nport = {port}")
            + "\nslow_query_log=1\nlong_query_time=0\ninnodb_buffer_pool_size=32M\n";
        let cfg = call(
            &app,
            "configSave",
            json!({"revision":config["revision"],"text":text}),
        );
        let failed = |op: &str, req: Value| {
            app.request(&format!("{family}.{op}"), &req.to_string())
                .is_err()
        };
        assert!(failed(
            "configSave",
            json!({"revision":config["revision"],"text":text})
        ));
        assert!(failed(
            "configSave",
            json!({"revision":cfg["revision"],"text":format!("{text}\ninit-file=/tmp/other")})
        ));
        assert_eq!(
            cfg,
            call(&app, "configRead", json!({"target":target["kind"]}))
        );
        assert!(failed("start", json!({"bin":bin})));
        drop(listener);
        if i == 1 {
            assert!(failed("configRead", json!({"target":docs[0]})));
        }
        let data = root
            .join(family)
            .join(format!("data-{}", target["series"].as_str().unwrap()));
        fs::create_dir(&data).unwrap();
        fs::write(data.join("keep"), b"customer").unwrap();
        assert!(failed("start", json!({"bin":bin})));
        assert_eq!(fs::read(data.join("keep")).unwrap(), b"customer");
        fs::remove_file(data.join("keep")).unwrap();
        fs::remove_dir(&data).unwrap();
        if family == "mysql" {
            assert_eq!(target["socket"], "/tmp/mysql.sock");
            for bad in [
                "relative",
                "/tmp/../x",
                "/tmp/a'bad",
                "/tmp/a\nsocket=/tmp/b",
            ] {
                assert!(failed(
                    "configSave",
                    json!({"revision":cfg["revision"],"text":format!("{text}\nsocket={bad}")})
                ));
            }
        }
        let status = call(&app, "start", json!({"bin":bin}));
        if family == "mysql" {
            assert_eq!(
                success(bin, family, port, "SELECT @@socket", "root"),
                "/tmp/mysql.sock"
            );
        }
        let other = call(&app, "ext.documentTarget", json!({"bin":bins[1-i]}));
        assert_ne!(other["kind"], target["kind"]);
        assert!(failed("logs", json!({"kind":other["errorKind"]})));
        assert!(failed("logClear", json!({"kind":other["slowKind"]})));
        let foreign_accounts = success(
            bin,
            family,
            port,
            "SELECT COUNT(*) FROM mysql.user WHERE user='' OR (user='root' AND host<>'localhost')",
            "root",
        );
        assert_eq!(foreign_accounts, "0");
        let grants = success(
            bin,
            family,
            port,
            "SHOW GRANTS FOR 'flyenv_health'@'localhost'",
            "root",
        );
        assert_eq!(grants.lines().count(), 1);
        assert!(grants.starts_with("GRANT USAGE ON *.* TO "));
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(data.metadata().unwrap().permissions().mode() & 0o777, 0o700);
        assert_eq!(
            data.join(".flyenv-health")
                .metadata()
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        assert_eq!(status["state"], "running");
        assert!(!sql(bin, family, port, "SELECT 1", "wrong").status.success());
        assert!(!sql(bin, family, port, "SELECT 1", "").status.success());
        success(
            bin,
            family,
            port,
            &format!(
                "CREATE DATABASE proof; CREATE TABLE proof.rows_saved(id INT); INSERT INTO proof.rows_saved VALUES({i})"
            ),
            "root",
        );
        assert!(failed("stopVersion", json!({"bin":bins[1-i]})));
        assert_eq!(call(&app, "status", json!({}))["pid"], status["pid"]);
        let health = fs::read_to_string(data.join(".flyenv-health")).unwrap();
        let argv = Command::new("/bin/ps")
            .args(["-p", &status["pid"].to_string(), "-o", "command="])
            .output()
            .unwrap();
        assert!(argv.status.success());
        assert!(!String::from_utf8_lossy(&argv.stdout).contains(&health));
        assert!(!target.to_string().contains(&health));
        for kind in ["errorKind", "slowKind"] {
            let log = call(&app, "logs", json!({"kind":target[kind]}));
            assert_eq!(log["exists"], true);
            assert!(!log["text"].as_str().unwrap().contains(&health));
        }
        success(
            bin,
            family,
            port,
            "ALTER USER 'root'@'localhost' IDENTIFIED BY 'changed-local-test'",
            "root",
        );
        call(
            &app,
            "restartSaved",
            json!({"bin":bin,"generation":status["generation"]}),
        );
        assert_eq!(
            success(
                bin,
                family,
                port,
                "SELECT id FROM proof.rows_saved",
                "changed-local-test"
            ),
            i.to_string()
        );
        call(&app, "stopVersion", json!({"bin":bin}));
        assert!(!sql(bin, family, port, "SELECT 1", "root").status.success());
        let pidfile = data.join(".flyenv-server.pid");
        let own_process = format!("{}\n", std::process::id());
        fs::write(&pidfile, &own_process).unwrap();
        assert!(failed("start", json!({"bin":bin})));
        assert_eq!(fs::read_to_string(&pidfile).unwrap(), own_process);
        fs::remove_file(&pidfile).unwrap();
        let alert = data.join("linked");
        let outside = tmp.path().join("external");
        fs::write(&outside, "preserve").unwrap();
        std::os::unix::fs::symlink(&outside, &alert).unwrap();
        assert!(failed("start", json!({"bin":bin})));
        assert_eq!(fs::read_to_string(&outside).unwrap(), "preserve");
        fs::remove_file(alert).unwrap();
        docs.push(target["kind"].clone());
        ports.push(port);
        eprintln!(
            "{family} {} restarted with stored SQL row",
            target["series"]
        );
    }
    drop(app);
    let reopened = AppContext::open(root).unwrap();
    scan(&reopened, family, &dirs);
    for (i, bin) in bins.iter().enumerate() {
        call(&reopened, "startVersion", json!({"bin":bin}));
        assert_eq!(
            success(
                bin,
                family,
                ports[i],
                "SELECT id FROM proof.rows_saved",
                "changed-local-test"
            ),
            i.to_string()
        );
        call(&reopened, "stopVersion", json!({"bin":bin}));
    }
}

#[test]
#[ignore = "FLYENV_TEST_SQL_PAIR names one MySQL and one MariaDB server"]
fn both_module_owners_run_and_shutdown_independently() {
    let bins = env::split_paths(&env::var_os("FLYENV_TEST_SQL_PAIR").unwrap())
        .map(|p| p.canonicalize().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(bins.len(), 2);
    let tmp = tempfile::tempdir().unwrap();
    let app = AppContext::open(tmp.path().canonicalize().unwrap()).unwrap();
    let mut ports = Vec::new();
    for (family, bin) in ["mysql", "mariadb"].into_iter().zip(&bins) {
        let dirs = vec![bin.parent().unwrap().to_owned()];
        assert!(
            scan(&app, family, &dirs)
                .iter()
                .any(|r| r["bin"] == json!(bin))
        );
        api(
            &app,
            &format!("{family}Preferences.save"),
            json!({"selected":bin,"dirs":dirs,"notes":{}}),
        );
        let cfg = api(&app, &format!("{family}.configRead"), json!({}));
        let free = TcpListener::bind(("127.0.0.1", 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        ports.push(free);
        let set_port = |cfg: Value, port: u16| {
            api(
                &app,
                &format!("{family}.configSave"),
                json!({"text":format!("{}\nport = {port}",cfg["text"].as_str().unwrap().replace("port = 3306","")),"revision":cfg["revision"]}),
            )
        };
        if family == "mariadb" {
            let occupied = set_port(cfg.clone(), ports[0]);
            assert!(
                app.request("mariadb.start", &json!({"bin":bin}).to_string())
                    .is_err()
            );
            assert_eq!(
                success(&bins[0], "mysql", ports[0], "SELECT 7", "root"),
                "7"
            );
            api(
                &app,
                "mariadb.configSave",
                json!({"text":cfg["text"],"revision":occupied["revision"]}),
            );
        }
        set_port(cfg, free);
        api(&app, &format!("{family}.start"), json!({"bin":bin}));
    }
    let mysql = api(&app, "mysql.status", json!({}));
    let maria = api(&app, "mariadb.status", json!({}));
    assert_ne!(mysql["pid"], maria["pid"]);
    api(&app, "mysql.stopVersion", json!({"bin":bins[0]}));
    assert_eq!(api(&app, "mariadb.status", json!({}))["pid"], maria["pid"]);
    assert_eq!(
        success(&bins[1], "mariadb", ports[1], "SELECT 11", "root"),
        "11"
    );
    app.shutdown().unwrap();
    assert!(
        !sql(&bins[1], "mariadb", ports[1], "SELECT 1", "root")
            .status
            .success()
    );
}
