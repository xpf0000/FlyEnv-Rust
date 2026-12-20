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
            "--default-character-set=utf8mb4",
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
fn start(app: &AppContext, bin: &Path) -> (u16, Value) {
    let dirs = [bin.parent().unwrap().to_owned()];
    assert!(
        scan(app, "mysql", &dirs)
            .iter()
            .any(|v| v["bin"] == json!(bin))
    );
    api(
        app,
        "mysqlPreferences.save",
        json!({"selected":bin,"dirs":dirs,"notes":{}}),
    );
    let doc = api(app, "mysql.ext.documentTarget", json!({"bin":bin}));
    let config = api(app, "mysql.configRead", json!({"target":doc["kind"]}));
    let socket = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = socket.local_addr().unwrap().port();
    let text = config["text"]
        .as_str()
        .unwrap()
        .replace(
            "[mysqld]",
            &format!("[mysqld]\nport={port}\nsocket=\"/tmp/flyenv test-{port}.sock\""),
        )
        .replace(
            "NO_ENGINE_SUBSTITUTION",
            "NO_ENGINE_SUBSTITUTION,NO_BACKSLASH_ESCAPES",
        );
    api(
        app,
        "mysql.configSave",
        json!({"revision":config["revision"],"text":text}),
    );
    drop(socket);
    let state = api(app, "mysql.start", json!({"bin":bin}));
    assert_eq!(
        success(bin, "mysql", port, "SELECT @@socket", "root"),
        format!("/tmp/flyenv test-{port}.sock")
    );
    (port, state)
}

#[test]
#[ignore = "Set FLYENV_TEST_MYSQL_BIN to an installed mysqld"]
fn manage_owned_server() {
    let bin = PathBuf::from(env::var_os("FLYENV_TEST_MYSQL_BIN").unwrap())
        .canonicalize()
        .unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let app = AppContext::open(root.join("source")).unwrap();
    let (port, state) = start(&app, &bin);
    // A changed file must not redirect account operations before restart.
    let config = api(&app, "mysql.configRead", json!({}));
    let save_socket = |file: &Value, value: &str| {
        api(
            &app,
            "mysql.configSave",
            json!({"text": value, "revision":file["revision"]}),
        )
    };
    let original = config["text"].as_str().unwrap();
    let changed = save_socket(&config, &original.replace("flyenv test-", "flyenv next-"));
    let request = |op: &str, mut data: Value| {
        data["bin"] = json!(bin);
        data["generation"] = api(&app, "mysql.status", json!({}))["generation"].clone();
        app.request(&format!("mysql.ext.{op}"), &data.to_string())
            .map(|s| serde_json::from_str::<Value>(&s).unwrap())
    };
    let call = |op: &str, data: Value| request(op, data).unwrap_or_else(|e| panic!("{op}: {e}"));
    let create = |name: &str, password: &str| json!({"database":name,"user":"test_user","password":password,"charset":"utf8mb4","collation":"utf8mb4_bin"});
    assert!(request("addDatabase", create("mysql", "xxy")).is_err());
    assert!(request("addDatabase", create("bad;sql", "xxy")).is_err());
    call("addDatabase", create("demo_one", r"a\b#1"));
    save_socket(&changed, original);
    call("addDatabase", create("demo_one", r"c\d#2"));
    call("addDatabase", create("demo_two", r"c\d#2"));
    assert_eq!(call("savedPassword", json!({"user":"test_user"})), r"c\d#2");
    let user = |pwd: &str, query: &str| {
        Command::new(bin.with_file_name("mysql"))
            .env_clear()
            .env("MYSQL_PWD", pwd)
            .args([
                "--no-defaults",
                "--protocol=TCP",
                "-h",
                "127.0.0.1",
                "-P",
                &port.to_string(),
                "-utest_user",
                "-BN",
                "-e",
                query,
            ])
            .output()
            .unwrap()
            .status
            .success()
    };
    assert!(!user(r"a\b#1", "SELECT 1"));
    assert!(user(r"c\d#2", "USE demo_one"));
    let query = |sql: &str| success(&bin, "mysql", port, sql, "root");
    query(
        "CREATE DATABASE demoxone; CREATE TABLE demo_one.items (txt varchar(128)); INSERT INTO demo_one.items VALUES ('中文🐬');",
    );
    assert!(!user(r"c\d#2", "USE demoxone"));
    assert_eq!(
        query(
            "SELECT DEFAULT_COLLATION_NAME FROM information_schema.SCHEMATA WHERE SCHEMA_NAME='demo_one'"
        ),
        "utf8mb4_bin"
    );
    call(
        "saveMark",
        json!({"database":"demo_one","user":"test_user","mark":"备注"}),
    );
    call("saveBackupDir", json!({"backupDir":root}));
    let list = call("listDatabases", json!({}));
    assert!(!list.to_string().contains("#2"));
    assert_eq!(list["backupDir"], json!(root));
    let rows = list["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    let row = rows.iter().find(|r| r["database"] == "demo_one").unwrap();
    assert_eq!(row["user"], "test_user");
    assert_eq!(row["mark"], "备注");
    assert_eq!(row["users"], json!(["test_user", "root"]));
    let report = call(
        "backupDatabases",
        json!({"backupDir":root,"databases":["demo_one","absent","demo_two","../outside"]}),
    );
    assert_eq!(report["errors"].as_array().unwrap().len(), 2, "{report}");
    assert!(
        report["errors"][0].as_str().unwrap().contains("1049"),
        "{report}"
    );
    assert_eq!(report["files"].as_array().unwrap().len(), 2);
    let dump = fs::read_to_string(report["files"][0].as_str().unwrap()).unwrap();
    assert!(dump.contains("中文🐬"));
    call("savePassword", json!({"user":"root","password":"wrong"}));
    assert!(request("listDatabases", json!({})).is_err());
    let denied = call(
        "backupDatabases",
        json!({"backupDir":root,"databases":["demo_one"]}),
    );
    assert!(
        denied["errors"][0].as_str().unwrap().contains("1045"),
        "{denied}"
    );
    assert!(!denied.to_string().contains("wrong"));
    assert_eq!(query("select 1"), "1");
    call(
        "resetPassword",
        json!({"user":"root","password":"new_admin"}),
    );
    assert!(
        app.request(
            "mysql.ext.listDatabases",
            &json!({"bin":bin,"generation":state["generation"]}).to_string()
        )
        .is_err()
    );
    for (op, mut data) in [
        (
            "saveMark",
            json!({"database":"demo_one","user":"test_user","mark":"stale"}),
        ),
        ("savePassword", json!({"user":"root","password":"stale"})),
        ("resetPassword", json!({"user":"root","password":"stale"})),
    ] {
        data["bin"] = json!(bin);
        data["generation"] = state["generation"].clone();
        assert!(
            app.request(&format!("mysql.ext.{op}"), &data.to_string())
                .is_err()
        );
    }
    assert_eq!(success(&bin, "mysql", port, "SELECT 1", "new_admin"), "1");
    call(
        "resetPassword",
        json!({"user":"test_user","password":r"rotate\1"}),
    );
    assert!(user(r"rotate\1", "USE demo_one"));
    assert_eq!(call("listDatabases", json!({})), list);
    app.shutdown().unwrap();
    let dest = AppContext::open(root.join("dest")).unwrap();
    let (target, _) = start(&dest, &bin);
    let import = format!("CREATE DATABASE landed; USE landed;\n{dump}");
    success(&bin, "mysql", target, &import, "root");
    assert_eq!(
        success(
            &bin,
            "mysql",
            target,
            "SELECT txt FROM landed.items",
            "root"
        ),
        "中文🐬"
    );
    dest.shutdown().unwrap();
}

#[test]
#[ignore = "Set FLYENV_TEST_MYSQL_BIN to an installed mysqld"]
fn protected_records_and_no_clobber() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let bin = PathBuf::from(env::var_os("FLYENV_TEST_MYSQL_BIN").unwrap())
        .canonicalize()
        .unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let home = root.join("home");
    let app = AppContext::open(home.clone()).unwrap();
    let (port, state) = start(&app, &bin);
    let generation = &state["generation"];
    let call = |op: &str, mut data: Value| {
        data["bin"] = json!(bin);
        data["generation"] = generation.clone();
        app.request(&format!("mysql.ext.{op}"), &data.to_string())
            .map(|s| serde_json::from_str::<Value>(&s).unwrap())
    };
    let doc = api(&app, "mysql.ext.documentTarget", json!({"bin":bin}));
    let file = home.join("mysql").join(format!(
        "management-{}.json",
        doc["series"].as_str().unwrap()
    ));
    let outside = root.join("foreign");
    fs::write(&outside, b"keep").unwrap();
    symlink(&outside, &file).unwrap();
    assert!(call("savePassword", json!({"user":"root","password":"root"})).is_err());
    assert_eq!(fs::read(&outside).unwrap(), b"keep");
    fs::remove_file(&file).unwrap();
    call("savePassword", json!({"user":"root","password":"root"})).unwrap();
    assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o600);
    assert!(call("saveBackupDir", json!({"backupDir":home.join("mysql")})).is_err());
    assert!(call("backupDatabases", json!({"databases":[],"backupDir":root})).is_err());
    assert!(
        call(
            "resetPassword",
            json!({"user":"flyenv_health","password":"invalid"})
        )
        .is_err()
    );
    assert_eq!(api(&app, "mysql.status", json!({}))["pid"], state["pid"]);
    success(
        &bin,
        "mysql",
        port,
        "CREATE DATABASE retain_payload",
        "root",
    );
    let report = call(
        "backupDatabases",
        json!({"databases":["retain_payload","retain_payload"],"backupDir":root}),
    )
    .unwrap();
    assert_eq!(report["files"].as_array().unwrap().len(), 1);
    assert_eq!(report["errors"].as_array().unwrap().len(), 1);
    let path = Path::new(report["files"][0].as_str().unwrap());
    assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o600);
    assert!(!fs::read_dir(&root).unwrap().any(|e| {
        e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".flyenv-backup-")
    }));
    call(
        "savePassword",
        json!({"user":"root","password":"saved-only"}),
    )
    .unwrap();
    app.shutdown().unwrap();
    drop(app);
    let reopened = AppContext::open(home).unwrap();
    scan(&reopened, "mysql", &[bin.parent().unwrap().to_owned()]);
    let stopped = api(&reopened, "mysql.status", json!({}));
    assert_eq!(
        api(
            &reopened,
            "mysql.ext.savedPassword",
            json!({"bin":bin,"generation":stopped["generation"],"user":"root"})
        ),
        "saved-only"
    );
    reopened.shutdown().unwrap();
}

#[test]
#[ignore = "Set FLYENV_TEST_MYSQL_BIN to an installed mysqld"]
fn account_reconciliation() {
    let bin = PathBuf::from(env::var_os("FLYENV_TEST_MYSQL_BIN").unwrap())
        .canonicalize()
        .unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().canonicalize().unwrap();
    let app = AppContext::open(home.clone()).unwrap();
    let (port, state) = start(&app, &bin);
    let call = |op: &str, mut data: Value| {
        data["bin"] = json!(bin);
        data["generation"] = state["generation"].clone();
        api(&app, &format!("mysql.ext.{op}"), data)
    };
    let create = |user: &str| {
        call(
            "addDatabase",
            json!({"database":"retain_demo","user":user,"password":"test-secret","charset":"utf8mb4","collation":""}),
        )
    };
    let row = || call("listDatabases", json!({}))["rows"][0].clone();
    create("aaa");
    call(
        "saveMark",
        json!({"database":"retain_demo","user":"aaa","mark":"保留"}),
    );
    create("aaa");
    assert_eq!(row()["mark"], "保留");
    create("zzz");
    let current = row();
    assert_eq!(current["mark"], "保留");
    assert_eq!(current["user"], "zzz");
    let query = |sql: &str| success(&bin, "mysql", port, sql, "root");
    query("REVOKE SELECT ON `retain\\_demo`.* FROM 'zzz'@'localhost'");
    assert_eq!(row()["user"], "aaa");
    assert_eq!(call("savedPassword", json!({"user":"zzz"})), "test-secret");
    query("DROP USER 'zzz'@'localhost'");
    assert_eq!(row()["user"], "aaa");
    assert_eq!(call("savedPassword", json!({"user":"zzz"})), "");
    query("DROP DATABASE retain_demo");
    assert!(
        call("listDatabases", json!({}))["rows"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(call("savedPassword", json!({"user":"aaa"})), "test-secret");
    create("aaa");
    assert_eq!(row()["mark"], "");
    app.shutdown().unwrap();
}
