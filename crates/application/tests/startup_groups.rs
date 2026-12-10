//! Exercise the public startup-group routes through real private storage.
use flyenv_application::AppContext;
use serde_json::{Value, json};

fn call(app: &AppContext, op: &str, args: Value) -> Result<Value, String> {
    let value = app
        .request(&format!("startup-group.ext.{op}"), &args.to_string())
        .map_err(|e| e.to_string())?;
    Ok(serde_json::from_str(&value).unwrap())
}

#[test]
fn revisions_order_defaults_and_inactive_creation_limit_survive_reopen() {
    let root = tempfile::tempdir().unwrap();
    let app = AppContext::open(root.path().into()).unwrap();
    let empty = call(&app, "groups", json!({})).unwrap();
    let draft = json!({"name":"  Local stack  ","description":"API","color":"#409eff","items":[
        {"id":"server","module":"redis","type":"service-version","versionPath":"/opt/redis","versionBin":"/opt/redis/bin/redis-server"},
        {"id":"app","module":"node","type":"language-project","projectId":"api","projectPath":"/projects/api"}
    ]});
    let saved = call(
        &app,
        "saveGroup",
        json!({"revision":empty["revision"],"draft":draft}),
    )
    .unwrap();
    let group = &saved["groups"][0];
    assert_eq!(group["name"], "Local stack");
    let id = group["id"].clone();
    assert!(id.as_str().is_some_and(|s| !s.is_empty()));
    assert_eq!(group["items"], draft["items"]);
    assert!(
        call(
            &app,
            "removeGroup",
            json!({"revision":empty["revision"],"id":id})
        )
        .is_err()
    );
    assert!(
        call(
            &app,
            "saveGroup",
            json!({"revision":saved["revision"],"draft":draft})
        )
        .is_err()
    );
    assert!(
        call(
            &app,
            "reorder",
            json!({"revision":saved["revision"],"ids":[]})
        )
        .is_err()
    );
    let ordered = call(
        &app,
        "reorder",
        json!({"revision":saved["revision"],"ids":[id]}),
    )
    .unwrap();
    assert_eq!(ordered, saved);
    let chosen = call(
        &app,
        "setDefault",
        json!({"revision":saved["revision"],"id":id}),
    )
    .unwrap();
    drop(app);
    let reopened = AppContext::open(root.path().into()).unwrap();
    assert_eq!(call(&reopened, "groups", json!({})).unwrap(), chosen);
    let cleared = call(
        &reopened,
        "saveGroup",
        json!({"revision":chosen["revision"],"id":id,"draft":{"name":"Empty","items":[]}}),
    )
    .unwrap();
    assert!(cleared["defaultStartupGroupId"].is_null());
    assert_eq!(cleared["groups"][0]["createdAt"], group["createdAt"]);
    assert!(
        call(
            &reopened,
            "setDefault",
            json!({"revision":cleared["revision"],"id":id})
        )
        .is_err()
    );
    let removed = call(
        &reopened,
        "removeGroup",
        json!({"revision":cleared["revision"],"id":id}),
    )
    .unwrap();
    assert_eq!(removed["groups"], json!([]));
}

#[cfg(unix)]
#[test]
#[ignore = "requires two real redis-server and two real mongod installations"]
fn registered_versions_run_together_without_changing_the_selected_installations() {
    use std::{
        env,
        io::{Read, Write},
        net::{TcpListener, TcpStream},
        path::PathBuf,
        time::Duration,
    };
    let data = tempfile::tempdir().unwrap();
    let app = AppContext::open(data.path().into()).unwrap();
    let request = |route: &str, args: Value| -> Value {
        serde_json::from_str(
            &app.request(route, &args.to_string())
                .unwrap_or_else(|e| panic!("{route}: {e}")),
        )
        .unwrap()
    };
    let mut active = Vec::new();
    for (module, first, second) in [
        ("redis", "FLYENV_TEST_REDIS_7", "FLYENV_TEST_REDIS_8"),
        ("mongodb", "FLYENV_TEST_MONGODB_7", "FLYENV_TEST_MONGODB_8"),
    ] {
        let bins = [first, second].map(|k| {
            PathBuf::from(env::var_os(k).unwrap())
                .canonicalize()
                .unwrap()
        });
        let dirs = bins.iter().map(|b| b.parent().unwrap()).collect::<Vec<_>>();
        let port = TcpListener::bind(("127.0.0.1", 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        request(&format!("{module}.scan"), json!({"dirs":dirs}));
        let save = |bin: &PathBuf| {
            request(
                &format!("{module}Preferences.save"),
                json!({"selected":bin,"dirs":dirs,"notes":{}}),
            )
        };
        save(&bins[0]);
        let target = request(
            &format!("{module}.ext.documentTarget"),
            json!({"bin":bins[0]}),
        );
        let doc = request(
            &format!("{module}.configRead"),
            json!({"target":target["kind"]}),
        );
        let original = doc["text"].as_str().unwrap();
        let changed = if module == "mongodb" {
            format!("{original}  port: {port}\n")
        } else {
            let mut lines = original.lines().map(|s| s.to_string()).collect::<Vec<_>>();
            lines.retain(|line| !line.trim_start().starts_with("port "));
            lines.push(format!("port {port}"));
            lines.join("\n") + "\n"
        };
        request(
            &format!("{module}.configSave"),
            json!({"revision":doc["revision"],"text":changed}),
        );
        let preferred = save(&bins[1]);
        let running = request(&format!("{module}.startVersion"), json!({"bin":bins[0]}));
        assert_eq!(running["state"], "running");
        assert_eq!(running["bin"], bins[0].to_str().unwrap());
        let err = app
            .request(
                &format!("{module}.stopVersion"),
                &json!({"bin":bins[1]}).to_string(),
            )
            .unwrap_err();
        assert_eq!(err.code, "superseded");
        assert_eq!(request(&format!("{module}.status"), json!({})), running);
        assert_eq!(
            request(&format!("{module}Preferences.get"), json!({})),
            preferred
        );
        active.push((module, bins, port, running));
    }
    // MongoDB's own readiness verifies OP_MSG and the child peer PID.
    // Repeat the Redis protocol check after the second server is running.
    let mut conn = TcpStream::connect(("127.0.0.1", active[0].2)).unwrap();
    conn.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    conn.write_all(b"*1\r\n$4\r\nPING\r\n").unwrap();
    let mut pong = [0; 7];
    conn.read_exact(&mut pong).unwrap();
    assert_eq!(&pong, b"+PONG\r\n");
    for (module, bins, port, _) in active.into_iter().rev() {
        let stopped = request(&format!("{module}.stopVersion"), json!({"bin":bins[0]}));
        assert_eq!(stopped["state"], "stopped");
        assert!(TcpListener::bind(("127.0.0.1", port)).is_ok());
    }
    app.shutdown().unwrap();
}
