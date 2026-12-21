//! Run against two already-installed engines. Every database and socket is created in a private root.
#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    net::TcpListener,
    path::{Path, PathBuf},
    process::Command,
};
fn api(app: &AppContext, route: &str, value: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &value.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}
fn select(app: &AppContext, bin: &Path, dirs: &[PathBuf]) {
    api(
        app,
        "postgresqlPreferences.save",
        json!({"selected":bin,"dirs":dirs,"notes":{}}),
    );
}
fn scan(app: &AppContext, dirs: &[PathBuf]) -> Vec<Value> {
    api(
        app,
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"postgresql","dirs":dirs}]}),
    )[0]["items"]
        .as_array()
        .unwrap()
        .clone()
}
fn sql(bin: &Path, socket: &Value, port: u16, query: &str) -> String {
    let result = Command::new(bin.with_file_name("psql"))
        .env_clear()
        .args([
            "-XAtw",
            "-U",
            "root",
            "-d",
            "postgres",
            "-h",
            socket.as_str().unwrap(),
            "-p",
            &port.to_string(),
            "-c",
            query,
        ])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap().trim().into()
}
#[test]
#[ignore = "FLYENV_TEST_PG_CTLS must name two existing pg_ctl files of different majors"]
fn private_postgres_profiles_switch_and_reopen_without_data_conversion() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap().join("app");
    let bins = env::split_paths(&env::var_os("FLYENV_TEST_PG_CTLS").unwrap())
        .map(|p| p.canonicalize().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(bins.len(), 2);
    let dirs = bins
        .iter()
        .map(|b| b.parent().unwrap().parent().unwrap().to_owned())
        .collect::<Vec<_>>();
    let app = AppContext::open(root.clone()).unwrap();
    let installed = scan(&app, &dirs);
    let mut ports = vec![];
    let mut targets = vec![];
    let mut clusters = vec![];
    let mut active = None;
    for (i, bin) in bins.iter().enumerate() {
        let row = installed.iter().find(|r| r["bin"] == json!(bin)).unwrap();
        select(&app, bin, &dirs);
        let profile = api(&app, "postgresql.ext.dataProfile", json!({"bin":bin}));
        let mut data = PathBuf::from(profile["directory"].as_str().unwrap());
        if i == 1 {
            // Changing the directory touches no existing user database, and a running cluster forbids it.
            let requested =
                Path::new(profile["customRoot"].as_str().unwrap()).join("selected profile");
            assert!(
                app.request(
                    "postgresql.ext.setDataProfile",
                    &json!({"bin":bin,"directory":requested}).to_string()
                )
                .is_err()
            );
            api(&app, "postgresql.stopVersion", json!({"bin":bins[0]}));
            let bad = tmp.path().join("foreign");
            fs::create_dir(&bad).unwrap();
            fs::write(bad.join("keep"), "keep").unwrap();
            assert!(
                app.request(
                    "postgresql.ext.setDataProfile",
                    &json!({"bin":bin,"directory":bad}).to_string()
                )
                .is_err()
            );
            assert_eq!(fs::read(bad.join("keep")).unwrap(), b"keep");
            api(
                &app,
                "postgresql.ext.setDataProfile",
                json!({"bin":bin,"directory":requested}),
            );
            data = requested;
        }
        let target = api(&app, "postgresql.ext.initialize", json!({"bin":bin}));
        assert!(
            row["version"]
                .as_str()
                .unwrap()
                .starts_with(target["major"].as_str().unwrap())
        );
        let cfg = api(
            &app,
            "postgresql.configRead",
            json!({"target":target["kind"]}),
        );
        let default = api(
            &app,
            "postgresql.configDefault",
            json!({"target":target["kind"]}),
        );
        assert_eq!(default, cfg["text"]);
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let text = format!(
            "{}\nlisten_addresses = '127.0.0.1'\nport = {port}\n",
            cfg["text"].as_str().unwrap()
        );
        api(
            &app,
            "postgresql.configSave",
            json!({"revision":cfg["revision"],"text":text}),
        );
        assert!(
            app.request(
                "postgresql.configSave",
                &json!({"revision":cfg["revision"],"text":""}).to_string()
            )
            .is_err()
        );
        let result = api(&app, "postgresql.check", json!({"bin":bin}));
        assert!(result.to_string().contains(&port.to_string()));
        if i == 0 {
            fs::write(data.join("pg.log"), "FATAL: stale historical error\n").unwrap();
            let err = app
                .request("postgresql.start", &json!({"bin":bin}).to_string())
                .unwrap_err();
            assert!(
                err.message.contains("FATAL") && !err.message.contains("historical"),
                "{err}"
            );
            assert_eq!(listener.local_addr().unwrap().port(), port);
        }
        if i == 0 {
            let version_file = data.join("PG_VERSION");
            let actual = fs::read(&version_file).unwrap();
            fs::write(&version_file, "99\n").unwrap();
            assert!(
                app.request("postgresql.start", &json!({"bin":bin}).to_string())
                    .is_err()
            );
            assert_eq!(fs::read(&version_file).unwrap(), b"99\n");
            fs::write(version_file, actual).unwrap();
            let current = api(
                &app,
                "postgresql.configRead",
                json!({"target":target["kind"]}),
            );
            let invalid = format!(
                "{}\nshared_buffers = invalid\n",
                current["text"].as_str().unwrap()
            );
            assert!(
                app.request(
                    "postgresql.configSave",
                    &json!({"revision":current["revision"],"text":invalid}).to_string()
                )
                .is_err()
            );
            assert_eq!(
                api(
                    &app,
                    "postgresql.configRead",
                    json!({"target":target["kind"]})
                ),
                current
            );
            let pidfile = data.join("postmaster.pid");
            let data_record = format!("{}\n{}\n", std::process::id(), data.display());
            fs::write(&pidfile, &data_record).unwrap();
            assert!(
                app.request("postgresql.start", &json!({"bin":bin}).to_string())
                    .is_err()
            );
            assert_eq!(fs::read_to_string(&pidfile).unwrap(), data_record);
            fs::remove_file(&pidfile).unwrap();
            let foreign = tmp.path().join("preserve-this-file");
            fs::write(&foreign, b"keep").unwrap();
            let linked = data.join("linked");
            std::os::unix::fs::symlink(&foreign, &linked).unwrap();
            assert!(
                app.request("postgresql.start", &json!({"bin":bin}).to_string())
                    .is_err()
            );
            fs::remove_file(linked).unwrap();
            assert_eq!(fs::read(foreign).unwrap(), b"keep");
        }
        drop(listener);
        let state = api(&app, "postgresql.start", json!({"bin":bin}));
        assert_eq!(state["state"], "running");
        let sock = &target["socketDirectory"];
        assert_eq!(
            sql(bin, sock, port, "SHOW data_directory"),
            data.to_string_lossy()
        );
        sql(
            bin,
            sock,
            port,
            &format!("CREATE TABLE marker (value integer); INSERT INTO marker VALUES ({i})"),
        );
        assert_eq!(
            sql(bin, sock, port, "SELECT value FROM marker"),
            i.to_string()
        );
        let log = api(&app, "postgresql.logs", json!({"kind":target["kind"]}));
        assert!(
            log["text"]
                .as_str()
                .unwrap()
                .contains("ready to accept connections")
        );
        active = Some(state);
        clusters.push(data);
        targets.push(target);
        ports.push(port);
    }
    assert_ne!(targets[0]["major"], targets[1]["major"]);
    assert!(
        app.request(
            "postgresql.stopVersion",
            &json!({"bin":bins[0]}).to_string()
        )
        .is_err()
    );
    assert_eq!(
        api(&app, "postgresql.status", json!({}))["pid"],
        active.unwrap()["pid"]
    );
    assert!(
        app.request(
            "postgresql.logClear",
            &json!({"kind":targets[0]["kind"]}).to_string()
        )
        .is_err()
    );
    let existing = api(&app, "postgresql.status", json!({}));
    let blocked_port = TcpListener::bind(("127.0.0.1", ports[0])).unwrap();
    assert_eq!(
        app.request(
            "postgresql.startVersion",
            &json!({"bin":bins[0]}).to_string()
        )
        .unwrap_err()
        .code,
        "listen"
    );
    assert_eq!(
        api(&app, "postgresql.status", json!({}))["pid"],
        existing["pid"]
    );
    assert!(!clusters[0].join("postmaster.pid").exists());
    assert_eq!(
        sql(
            &bins[1],
            &targets[1]["socketDirectory"],
            ports[1],
            "SELECT value FROM marker"
        ),
        "1"
    );
    drop(blocked_port);
    // A separately occupied destination may not interrupt the currently healthy database.
    let occupied = clusters[0].join("postmaster.pid");
    fs::write(
        &occupied,
        format!("{}\n{}\n", std::process::id(), clusters[0].display()),
    )
    .unwrap();
    assert!(
        app.request(
            "postgresql.startVersion",
            &json!({"bin":bins[0]}).to_string()
        )
        .is_err()
    );
    assert_eq!(
        sql(
            &bins[1],
            &targets[1]["socketDirectory"],
            ports[1],
            "SELECT value FROM marker"
        ),
        "1"
    );
    fs::remove_file(occupied).unwrap();
    let mut session = Command::new(bins[1].with_file_name("psql"))
        .env_clear()
        .env("PGAPPNAME", "flyenv-transaction-proof")
        .args([
            "-XAtw",
            "-U",
            "root",
            "-d",
            "postgres",
            "-h",
            targets[1]["socketDirectory"].as_str().unwrap(),
            "-p",
            &ports[1].to_string(),
            "-c",
            "BEGIN; UPDATE marker SET value=99; SELECT pg_sleep(25); COMMIT",
        ])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while sql(
        &bins[1],
        &targets[1]["socketDirectory"],
        ports[1],
        "SELECT count(*) FROM pg_stat_activity WHERE application_name='flyenv-transaction-proof' AND wait_event='PgSleep'",
    ) != "1"
    {
        assert!(
            std::time::Instant::now() < deadline,
            "PostgreSQL transaction did not start"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let first = api(&app, "postgresql.startVersion", json!({"bin":bins[0]}));
    assert_eq!(first["bin"], json!(bins[0]));
    assert!(!session.wait().unwrap().success());
    assert_eq!(
        api(&app, "postgresqlPreferences.get", json!({}))["selected"],
        json!(bins[1])
    );
    assert_eq!(
        sql(
            &bins[0],
            &targets[0]["socketDirectory"],
            ports[0],
            "SELECT value FROM marker"
        ),
        "0"
    );
    let old_record = fs::read_to_string(clusters[0].join("postmaster.pid")).unwrap();
    app.shutdown().unwrap();
    drop(app);
    assert!(!clusters.iter().any(|p| p.join("postmaster.pid").exists()));
    let reopened = AppContext::open(root).unwrap();
    assert!(
        reopened
            .request("postgresql.start", &json!({"bin":bins[1]}).to_string())
            .is_err()
    );
    scan(&reopened, &dirs);
    let doc = api(
        &reopened,
        "postgresql.ext.documentTarget",
        json!({"bin":bins[1]}),
    );
    assert_eq!(targets[1]["kind"], doc["kind"]);
    let state = api(&reopened, "postgresql.start", json!({"bin":bins[1]}));
    assert_eq!(
        sql(
            &bins[1],
            &doc["socketDirectory"],
            ports[1],
            "SELECT value FROM marker"
        ),
        "1"
    );
    api(
        &reopened,
        "postgresql.restartSaved",
        json!({"bin":bins[1],"generation":state["generation"]}),
    );
    assert!(
        reopened
            .request(
                "postgresql.restartSaved",
                &json!({"bin":bins[1],"generation":state["generation"]}).to_string()
            )
            .is_err()
    );
    api(&reopened, "postgresql.stop", json!({}));
    let mut exited = Command::new("/usr/bin/true").spawn().unwrap();
    let dead_pid = exited.id();
    exited.wait().unwrap();
    let stale = format!("{dead_pid}\n{}", old_record.split_once('\n').unwrap().1);
    fs::write(clusters[0].join("postmaster.pid"), stale).unwrap();
    api(&reopened, "postgresql.startVersion", json!({"bin":bins[0]}));
    let selected = api(
        &reopened,
        "postgresql.ext.documentTarget",
        json!({"bin":bins[1]}),
    );
    assert_eq!(
        sql(
            &bins[0],
            &selected["socketDirectory"],
            ports[0],
            "SELECT value FROM marker"
        ),
        "0"
    );
    reopened.shutdown().unwrap();
    assert!(!clusters.iter().any(|p| p.join("postmaster.pid").exists()));
}

#[test]
#[ignore = "requires two FLYENV_TEST_PG_CTLS"]
fn external_profile_binds_directory_identity_and_preserves_legacy_data() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().canonicalize().unwrap();
    let root = base.join("app");
    let bins = env::split_paths(&env::var_os("FLYENV_TEST_PG_CTLS").unwrap())
        .map(|p| p.canonicalize().unwrap())
        .collect::<Vec<_>>();
    let dirs = bins
        .iter()
        .map(|b| b.parent().unwrap().parent().unwrap().to_owned())
        .collect::<Vec<_>>();
    let bin = &bins[0];
    let path = base.join("外部 pg data");
    fs::create_dir(&path).unwrap();
    let change = "postgresql.ext.setDataProfile";
    let choose = json!({"bin":bin,"directory":path});
    let app = AppContext::open(root.clone()).unwrap();
    scan(&app, &dirs);
    select(&app, bin, &dirs);
    let link = base.join("redirect");
    symlink(&path, &link).unwrap();
    assert!(
        app.request(change, &json!({"bin":bin,"directory":link}).to_string())
            .is_err()
    );
    assert!(app.request(change, &choose.to_string()).is_err());
    assert!(
        app.picked_service_data_directory("postgresql", bin, &link)
            .is_err()
    );
    assert_eq!(
        app.picked_service_data_directory("postgresql", bin, &path)
            .unwrap(),
        path
    );
    assert_eq!(app.service_data_directory("postgresql", bin).unwrap(), path);
    let target = api(&app, "postgresql.ext.initialize", json!({"bin":bin}));
    assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o700);
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let cfg = api(&app, "postgresql.configRead", json!({}));
    api(
        &app,
        "postgresql.configSave",
        json!({"text":format!("port = {port}\nmax_connections = 47\n"),"revision":cfg["revision"]}),
    );
    drop(app);
    fs::remove_file(path.join(".flyenv-owned")).unwrap();
    let app = AppContext::open(root).unwrap();
    scan(&app, &dirs);
    assert_eq!(
        api(&app, "postgresql.ext.dataProfile", json!({"bin":bin}))["directory"],
        json!(path)
    );
    let socket = api(&app, "postgresql.ext.documentTarget", json!({"bin":bin}));
    api(&app, "postgresql.startVersion", json!({"bin":bin}));
    assert_eq!(
        sql(
            bin,
            &socket["socketDirectory"],
            port,
            "SHOW max_connections"
        ),
        "47"
    );
    assert_eq!(
        sql(bin, &socket["socketDirectory"], port, "SHOW data_directory"),
        path.to_str().unwrap()
    );
    api(&app, "postgresql.stopVersion", json!({"bin":bin}));
    assert!(path.join("pg.log").metadata().unwrap().len() > 0);
    select(&app, &bins[1], &dirs);
    assert!(
        app.picked_service_data_directory("postgresql", &bins[1], &path)
            .is_err()
    );
    assert!(
        app.request(change, &json!({"bin":bins[1],"directory":path}).to_string())
            .is_err()
    );
    select(&app, bin, &dirs);
    fs::rename(&path, base.join("kept")).unwrap();
    fs::create_dir(&path).unwrap();
    assert!(
        app.request(
            "postgresql.ext.initialize",
            &json!({"bin":bin,"target":target["kind"]}).to_string()
        )
        .is_err()
    );
    assert!(fs::read_dir(&path).unwrap().next().is_none());
    api(&app, change, json!({"bin":bin}));
    assert!(base.join("kept/global/pg_control").is_file());
}
