//! MySQL-only macOS integration. Real managers are queried read-only.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

fn call(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}
#[test]
#[ignore = "Requires installed Homebrew and MacPorts"]
fn live_catalogs() {
    let tmp = tempfile::tempdir().unwrap();
    let app = AppContext::open(tmp.path().into()).unwrap();
    for source in ["port", "brew"] {
        let response = call(&app, "mysql.packageCatalog", json!({"source":source}));
        let rows = response["rows"].as_array().unwrap();
        println!("{source} {response}");
        assert!(!rows.is_empty());
        for row in rows {
            let name = row["name"].as_str().unwrap();
            assert!(name.starts_with("mysql"));
            if source == "port" {
                assert_eq!(row["companions"], json!([format!("{name}-server")]));
            }
        }
    }
}

#[test]
#[ignore = "Downloads the pinned upstream phpMyAdmin zip to a private data root"]
fn admin_download() {
    let tmp = tempfile::tempdir().unwrap();
    let app = AppContext::open(tmp.path().into()).unwrap();
    let request = |op: &str| call(&app, &format!("mysql.ext.adminSite{op}"), json!({}));
    let wait = |end: &str| {
        let until = Instant::now() + Duration::from_secs(100);
        loop {
            let snapshot = request("Status");
            assert!(
                snapshot["error"].is_null() || snapshot["state"] == "cancelled",
                "{snapshot}"
            );
            if snapshot["state"] == end {
                return snapshot;
            }
            assert!(Instant::now() < until, "{snapshot}");
            thread::sleep(Duration::from_millis(100));
        }
    };
    request("Install");
    request("Cancel");
    assert!(wait("cancelled")["root"].is_null());
    request("Install");
    let result = wait("installed");
    let root = Path::new(result["root"].as_str().unwrap());
    assert!(root.starts_with(tmp.path().canonicalize().unwrap()));
    assert!(root.join("index.php").is_file());
    assert_eq!(request("Install")["root"], result["root"]);
    fs::remove_file(root.join("index.php")).unwrap();
    assert!(app.request("mysql.ext.adminSiteInstall", "{}").is_err());
}

#[test]
fn private_port_pair() {
    const CHILD: &str = "FLYENV_PRIVATE_MYSQL_MANAGER";
    let Some(path) = env::var_os(CHILD) else {
        let tmp = tempfile::tempdir().unwrap();
        let manager = tmp.path().join("port");
        fs::write(&manager,r#"#!/bin/sh
set -eu
echo "$*" >> "${0%/*}/calls"
case "$1" in
search) printf 'mysql987\t9.8.7\tdatabases\tMultithreaded SQL database server\nmysql986\t9.8.6\tdatabases\tclient only\n' ;;
clean) test "$*" = "clean -v mysql987 mysql987-server" ;;
install) test "$*" = "install -v mysql987 mysql987-server" || exit 11; exit 17 ;;
*) exit 99 ;;
esac
"#).unwrap();
        fs::set_permissions(manager, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(
            Command::new(env::current_exe().unwrap())
                .args(["--exact", "private_port_pair"])
                .env(CHILD, tmp.path())
                .env("PATH", format!("{}:/usr/bin:/bin", tmp.path().display()))
                .status()
                .unwrap()
                .success()
        );
        return;
    };
    let root = Path::new(&path);
    let app = AppContext::open(root.join("data")).unwrap();
    let catalog = call(&app, "mysql.packageCatalog", json!({"source":"port"}));
    assert_eq!(catalog["program"]["path"], json!(root.join("port")));
    assert_eq!(catalog["rows"].as_array().unwrap().len(), 1);
    let mut args = json!({"module":"mysql","key":"mysql987-install","target":{"source":"port","action":"install","name":"mysql987","version":"9.8.7","managerPath":root.join("port")},"confirmed":false,"resumeOnly":false,"cols":80,"rows":24});
    assert!(
        app.request("terminal.catalogOpen", &args.to_string())
            .is_err()
    );
    args["confirmed"] = json!(true);
    let opened = call(&app, "terminal.catalogOpen", args);
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        let state = call(&app, "terminal.read", json!({"id":opened["id"]}));
        if let Some(code) = state["code"].as_i64() {
            call(&app, "terminal.close", json!({"id":opened["id"]}));
            assert_eq!(code, 17, "{state}");
            break;
        }
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(40));
    }
    let calls = fs::read_to_string(root.join("calls")).unwrap();
    assert!(
        calls.ends_with("clean -v mysql987 mysql987-server\ninstall -v mysql987 mysql987-server\n"),
        "{calls}"
    );
}
