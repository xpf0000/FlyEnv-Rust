//! Pinned upstream phpMyAdmin bound to a live MariaDB server.
#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::json;
use std::{
    env, fs,
    path::{Path, PathBuf},
};
#[path = "sql_server/management.rs"]
mod management;
mod sql_server;
use management::{family_of, start};
use sql_server::api;

#[test]
#[ignore = "Downloads pinned phpMyAdmin, requires FLYENV_TEST_MYSQL_BIN pointing to mariadbd"]
fn mariadb_admin_site() {
    use std::{
        thread,
        time::{Duration, Instant},
    };
    let bin = PathBuf::from(env::var_os("FLYENV_TEST_MYSQL_BIN").unwrap())
        .canonicalize()
        .unwrap();
    assert_eq!(family_of(&bin), "mariadb");
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().canonicalize().unwrap();
    let app = AppContext::open(home.clone()).unwrap();
    let request = |op: &str| api(&app, &format!("mariadb.ext.adminSite{op}"), json!({}));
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
    assert!(root.starts_with(home.join("mariadb")));
    assert!(root.join("index.php").is_file());
    assert_eq!(request("Install")["root"], result["root"]);
    let (port, state) = start(&app, &bin);
    let target = json!({"bin":bin,"generation":state["generation"]});
    let route = "mariadb.ext.bindAdminSite";
    assert_eq!(api(&app, route, target.clone()), result["root"]);
    let conf = root.join("config.inc.php");
    let text = fs::read_to_string(&conf).unwrap();
    assert!(text.contains(&format!("['socket'] = '/tmp/flyenv test-{port}.sock'")));
    assert!(text.contains("fileinode("));
    fs::write(&conf, "custom").unwrap();
    assert!(app.request(route, &target.to_string()).is_err());
    assert_eq!(fs::read_to_string(&conf).unwrap(), "custom");
    app.shutdown().unwrap();
}
