use super::sql_server::{api, scan, success};
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{net::TcpListener, path::Path};
pub(super) fn family_of(bin: &Path) -> &'static str {
    match bin.file_name().and_then(|name| name.to_str()) {
        Some("mariadbd") => "mariadb",
        Some("mysqld") => "mysql",
        _ => panic!("Expected mariadbd or mysqld"),
    }
}

pub(super) fn start(app: &AppContext, bin: &Path) -> (u16, Value) {
    let family = family_of(bin);
    let dirs = [bin.parent().unwrap().to_owned()];
    assert!(
        scan(app, family, &dirs)
            .iter()
            .any(|v| v["bin"] == json!(bin))
    );
    api(
        app,
        &format!("{family}Preferences.save"),
        json!({"selected":bin,"dirs":dirs,"notes":{}}),
    );
    let doc = api(
        app,
        &format!("{family}.ext.documentTarget"),
        json!({"bin":bin}),
    );
    let mut config = api(
        app,
        &format!("{family}.configRead"),
        json!({"target":doc["kind"]}),
    );
    if family == "mariadb" {
        assert_eq!(doc["socket"], "/tmp/mysql.sock");
        let raw = config["text"].as_str().unwrap();
        assert!(
            raw.starts_with("[mariadbd]")
                && raw.contains("port = 3306")
                && raw.contains("/tmp/mysql.sock")
        );
        let legacy = raw
            .lines()
            .filter(|line| !line.starts_with("port") && !line.starts_with("socket"))
            .collect::<Vec<_>>()
            .join("\n")
            .replace("[mariadbd]", "[mysqld]");
        config = api(
            app,
            "mariadb.configSave",
            json!({"revision":config["revision"], "text":legacy}),
        );
        assert_eq!(
            api(app, "mariadb.ext.documentTarget", json!({"bin":bin}))["socket"],
            "/tmp/mysql.sock"
        );
    }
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
        &format!("{family}.configSave"),
        json!({"revision":config["revision"],"text":text}),
    );
    drop(socket);
    let state = api(app, &format!("{family}.start"), json!({"bin":bin}));
    assert_eq!(
        success(bin, family, port, "SELECT @@socket", "root"),
        format!("/tmp/flyenv test-{port}.sock")
    );
    (port, state)
}
