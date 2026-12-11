//! Optional real desktop integration. All database and desktop state is created under one fresh root.
#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::Command,
};
fn api(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}
fn select(app: &AppContext, bin: &Path) {
    let args = json!({"dirs":[bin.parent().unwrap()]});
    api(app, "postgresql.scan", args.clone());
    api(
        app,
        "postgresqlPreferences.save",
        json!({"dirs":args["dirs"],"selected":bin,"notes":{}}),
    );
}
fn port() -> u16 {
    TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}
fn sql(bin: &Path, socket: &str, port: u16) -> String {
    let r = Command::new(bin.with_file_name("psql"))
        .env_clear()
        .args([
            "-XAtw",
            "-h",
            socket,
            "-U",
            "root",
            "-d",
            "postgres",
            "-p",
            &port.to_string(),
            "-c",
            "select 42",
        ])
        .output()
        .unwrap();
    assert!(r.status.success());
    String::from_utf8(r.stdout).unwrap().trim().into()
}
#[test]
#[ignore = "uses local pgAdmin 9.17 software, compatible Python, and two PostgreSQL installations"]
fn desktop_tracks_the_live_database_and_survives_reopen() {
    let pg: Vec<PathBuf> = env::split_paths(&env::var_os("FLYENV_TEST_PGADMIN_BINS").unwrap())
        .map(|p| p.canonicalize().unwrap())
        .collect();
    assert_eq!(pg.len(), 2);
    let python = PathBuf::from(env::var_os("FLYENV_TEST_PGADMIN_PYTHON").unwrap())
        .canonicalize()
        .unwrap();
    let packages = PathBuf::from(env::var_os("FLYENV_TEST_PGADMIN_LIB").unwrap())
        .canonicalize()
        .unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap().join("owned");
    let desktop = root.join("postgresql/pgadmin4");
    let sqlite = desktop.join("data/pgadmin4.db");
    let mut previous_identity = None;
    for (index, bin) in pg.iter().enumerate() {
        let app = AppContext::open(root.clone()).unwrap();
        assert!(app.request("postgresql.ext.pgAdminOpen", "{}").is_err());
        api(&app, "postgresql.logs", json!({"kind":"pgadmin-main"}));
        if index == 0 {
            assert!(
                Command::new(&python)
                    .arg("-I")
                    .arg(concat!(
                        env!("CARGO_MANIFEST_DIR"),
                        "/../../tests/fixtures/pgadmin/seed.py"
                    ))
                    .args([&desktop, &python, &packages])
                    .status()
                    .unwrap()
                    .success()
            );
        }
        api(&app, "python.scan", json!({"dirs":[python.parent()]}));
        api(
            &app,
            "pythonPreferences.save",
            json!({"dirs":[python.parent()],"notes":{},"selected":""}),
        );
        select(&app, bin);
        api(&app, "postgresql.ext.initialize", json!({"bin":bin}));
        let config = api(&app, "postgresql.configRead", json!({}));
        let dbport = port();
        let text = format!(
            "{}\nlisten_addresses='127.0.0.1'\nport={dbport}\n",
            config["text"].as_str().unwrap()
        );
        api(
            &app,
            "postgresql.configSave",
            json!({"text":text,"revision":config["revision"]}),
        );
        let service = api(&app, "postgresql.start", json!({"bin":bin}));
        let socket =
            api(&app, "postgresql.ext.documentTarget", json!({"bin":bin}))["socketDirectory"]
                .as_str()
                .unwrap()
                .to_owned();
        let disk = api(&app, "postgresql.configRead", json!({}));
        api(
            &app,
            "postgresql.configSave",
            json!({"text":format!("{text}\nport={}\n",port()),"revision":disk["revision"]}),
        );
        select(&app, &pg[1 - index]);
        let occupied = TcpListener::bind(("127.0.0.1", 5050)).ok();
        let opened = std::thread::scope(|s| {
            let one = s.spawn(|| api(&app, "postgresql.ext.pgAdminOpen", json!({})));
            let two = api(&app, "postgresql.ext.pgAdminOpen", json!({}));
            assert_eq!(one.join().unwrap(), two);
            two
        });
        let status = api(&app, "postgresql.ext.pgAdminStatus", json!({}));
        let http = status["port"].as_u64().unwrap() as u16;
        if occupied.is_some() {
            assert_ne!(http, 5050);
        }
        assert_eq!(opened["url"], format!("http://127.0.0.1:{http}"));
        let state=Command::new(&python).args(["-I","-c",r#"
import sqlite3,sys
with sqlite3.connect(sys.argv[1]) as db:
 rows=db.execute("SELECT id,user_id,port,save_password FROM server WHERE name='FlyEnv PostgreSQL'").fetchall()
 assert len(rows)==1 and rows[0][2]==int(sys.argv[2])
 if sys.argv[3]=='0':
  db.execute("UPDATE server SET password=?,save_password=1 WHERE id=?",(b'synthetic-marker',rows[0][0]))
 else:
  assert db.execute("SELECT password FROM server WHERE id=?",(rows[0][0],)).fetchone()==(b'synthetic-marker',)
"#]).arg(&sqlite).arg(dbport.to_string()).arg(index.to_string()).status().unwrap();
        assert!(state.success());
        if index == 0 {
            let changed=Command::new(&python).args(["-I","-c","import sqlite3,sys; db=sqlite3.connect(sys.argv[1]); db.execute('UPDATE server SET port=65000'); db.commit()"]).arg(&sqlite).status().unwrap();
            assert!(changed.success());
            assert_eq!(api(&app, "postgresql.ext.pgAdminOpen", json!({})), opened);
            let row=Command::new(&python).args(["-I","-c","import sqlite3,sys; db=sqlite3.connect(sys.argv[1]); assert db.execute('SELECT port,password FROM server').fetchone()==(int(sys.argv[2]),b'synthetic-marker')"])
                .arg(&sqlite).arg(dbport.to_string()).status().unwrap();
            assert!(row.success());
            assert_eq!(
                api(&app, "postgresql.ext.pgAdminStatus", json!({}))["pid"],
                status["pid"]
            );
        }
        let identity = fs::read(desktop.join("data/flyenv-registration.json")).unwrap();
        if let Some(old) = previous_identity {
            assert_eq!(old, identity);
        }
        previous_identity = Some(identity);
        if index == 0 {
            api(&app, "postgresql.ext.pgAdminStop", json!({}));
            assert!(TcpStream::connect(("127.0.0.1", http)).is_err());
            assert_eq!(sql(bin, &socket, dbport), "42");
            std::thread::scope(|scope| {
                let waiter = scope.spawn(|| app.request("postgresql.ext.pgAdminOpen", "{}"));
                let until = std::time::Instant::now() + std::time::Duration::from_secs(25);
                while api(&app, "postgresql.ext.pgAdminStatus", json!({}))["phase"] != "starting" {
                    assert!(std::time::Instant::now() < until);
                    std::thread::sleep(std::time::Duration::from_millis(30));
                }
                api(&app, "postgresql.ext.pgAdminStop", json!({}));
                assert_eq!(waiter.join().unwrap().unwrap_err().code, "superseded");
            });
            assert_eq!(
                api(&app, "postgresql.ext.pgAdminStatus", json!({}))["phase"],
                "stopped"
            );
            api(&app, "postgresql.ext.pgAdminOpen", json!({}));
        }
        let live = api(&app, "postgresql.ext.pgAdminStatus", json!({}));
        if index == 0 {
            api(&app, "postgresql.stop", json!({}));
            assert_eq!(
                api(&app, "postgresql.ext.pgAdminStatus", json!({}))["phase"],
                "stopped"
            );
        } else {
            app.shutdown().unwrap();
        }
        assert!(TcpStream::connect(("127.0.0.1", live["port"].as_u64().unwrap() as u16)).is_err());
        eprintln!(
            "Database {} on {dbport}; pgAdmin {} on {http}; registered port and teardown confirmed",
            service["pid"], status["pid"]
        );
    }
}

#[test]
#[ignore = "requires an installed PostgreSQL and IPv6 loopback"]
fn desktop_rejects_an_ipv4_listener_not_owned_by_the_running_postmaster() {
    let bin = env::split_paths(&env::var_os("FLYENV_TEST_PGADMIN_BINS").unwrap())
        .next()
        .unwrap()
        .canonicalize()
        .unwrap();
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path().canonicalize().unwrap().join("owned");
    let app = AppContext::open(root.clone()).unwrap();
    select(&app, &bin);
    api(&app, "postgresql.ext.initialize", json!({"bin":bin}));
    let foreign = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = foreign.local_addr().unwrap().port();
    foreign.set_nonblocking(true).unwrap();
    let configuration = api(&app, "postgresql.configRead", json!({}));
    let text = format!(
        "{}\nlisten_addresses='127.0.0.1,::1'\nport={port}\n",
        configuration["text"].as_str().unwrap()
    );
    api(
        &app,
        "postgresql.configSave",
        json!({"revision":configuration["revision"],"text":text}),
    );
    let database = api(&app, "postgresql.start", json!({"bin":bin}));
    assert_eq!(database["state"], "running");
    let profile = api(&app, "postgresql.ext.documentTarget", json!({"bin":bin}));
    let socket = profile["socketDirectory"].as_str().unwrap();
    assert_eq!(sql(&bin, socket, port), "42");

    let legacy = root.join("postgresql/pgadmin4");
    fs::create_dir(&legacy).unwrap();
    fs::write(legacy.join("desktop-mode"), "fixture").unwrap();
    let rejected = app.request("postgresql.ext.pgAdminOpen", "{}").unwrap_err();
    assert_eq!(rejected.code, "databaseListener", "{rejected}");
    assert_eq!(
        fs::read_to_string(legacy.join("desktop-mode")).unwrap(),
        "fixture"
    );
    assert_eq!(sql(&bin, socket, port), "42");
    assert_eq!(
        foreign.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}
