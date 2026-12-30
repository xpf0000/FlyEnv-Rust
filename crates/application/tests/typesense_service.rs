//! Private Typesense API/peering listeners and stable, separately owned indexes.
#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
fn call(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}
fn read(app: &AppContext) -> Value {
    call(app, "typesense.configRead", json!({}))
}
fn save(app: &AppContext, text: &str) -> Value {
    call(
        app,
        "typesense.configSave",
        json!({"revision":read(app)["revision"],"text":text}),
    )
}
fn request(port: u16, path: &str, key: Option<&str>, body: Option<Value>) -> (u16, Value) {
    let mut http = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    http.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let method = if body.is_some() { "POST" } else { "GET" };
    write!(
        http,
        "{method} {path} HTTP/1.0\r\nHost: 127.0.0.1\r\nConnection: close\r\n"
    )
    .unwrap();
    if let Some(key) = key {
        write!(http, "X-TYPESENSE-API-KEY: {key}\r\n").unwrap();
    }
    if let Some(body) = body {
        let raw = body.to_string();
        write!(
            http,
            "Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{raw}",
            raw.len()
        )
        .unwrap()
    } else {
        http.write_all(b"\r\n").unwrap()
    }
    let mut response = String::new();
    http.read_to_string(&mut response).unwrap();
    let (head, body) = response.split_once("\r\n\r\n").unwrap();
    (
        head.split_whitespace().nth(1).unwrap().parse().unwrap(),
        serde_json::from_str(body).unwrap(),
    )
}
fn ports() -> (u16, u16) {
    let a = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let b = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    (
        a.local_addr().unwrap().port(),
        b.local_addr().unwrap().port(),
    )
}
fn gone(port: u16) {
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err())
}
#[test]
fn masked_configuration_and_confirmed_log_generation() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let app = AppContext::open(root.clone()).unwrap();
    let original = read(&app);
    let file = root.join("typesense/typesense-server.ini");
    let private = fs::read_to_string(&file).unwrap();
    let key = private
        .lines()
        .find_map(|l| l.strip_prefix("api-key = "))
        .unwrap();
    assert_eq!(key.len(), 64);
    assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o600);
    assert!(!original.to_string().contains(key));
    assert!(
        original["text"]
            .as_str()
            .unwrap()
            .contains("<stored-api-key>")
    );
    let sample = "api-key = flat-fixture\r\n[server]\r\napi-key=  \"example fixture\"  \r\n";
    fs::write(&file, sample).unwrap();
    let editor = read(&app)["text"].as_str().unwrap().to_owned();
    assert!(!editor.contains("fixture"));
    let new = save(&app, &format!("{editor}enable-cors = false\n"));
    assert!(fs::read_to_string(&file).unwrap().starts_with(sample));
    assert!(!new.to_string().contains("fixture"));
    assert!(
        app.request(
            "typesense.configSave",
            &json!({"revision":original["revision"],"text":editor}).to_string()
        )
        .is_err()
    );
    for option in [
        "peering-address = 0.0.0.0",
        "data-dir = /outside",
        "nodes = nodes.txt",
    ] {
        assert!(
            app.request(
                "typesense.configSave",
                &json!({"revision":new["revision"],"text":format!("{editor}{option}")}).to_string()
            )
            .is_err()
        );
    }
    let log = root.join("typesense/log/typesense-access.log");
    fs::create_dir_all(log.parent().unwrap()).unwrap();
    fs::write(&log, "first").unwrap();
    let old = call(&app, "typesense.logs", json!({"kind":"access"}));
    fs::rename(&log, log.with_extension("old")).unwrap();
    fs::write(&log, "second").unwrap();
    assert_eq!(
        app.request(
            "typesense.logClear",
            &json!({"kind":"access","expectedId":old["cursor"]["id"]}).to_string()
        )
        .unwrap_err()
        .code,
        "conflict"
    );
    assert_eq!(fs::read_to_string(log).unwrap(), "second");
}
fn select(app: &AppContext, bin: &Path) {
    let dir = bin.parent().unwrap();
    let rows = call(app, "typesense.scan", json!({"dirs":[dir]}));
    assert!(
        rows.as_array()
            .unwrap()
            .iter()
            .any(|row| row["bin"] == json!(bin)),
        "{rows}"
    );
    call(
        app,
        "typesensePreferences.save",
        json!({"dirs":[dir],"notes":{},"selected":bin}),
    );
}
#[test]
#[ignore = "requires two local releases in FLYENV_TEST_TYPESENSE_BINS"]
fn owned_real_indexes_authenticate_and_reopen() {
    let bins: Vec<PathBuf> = env::split_paths(&env::var_os("FLYENV_TEST_TYPESENSE_BINS").unwrap())
        .map(|p| p.canonicalize().unwrap())
        .collect();
    assert_eq!(bins.len(), 2);
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap().join("search service");
    let (api, peer) = ports();
    for (i, bin) in bins.iter().enumerate() {
        let app = AppContext::open(root.clone()).unwrap();
        select(&app, bin);
        let base = read(&app)["text"].as_str().unwrap().to_owned();
        let data = root.join("typesense").join(format!("index {i}"));
        let cfg = format!(
            "[server]\napi-key = <stored-api-key>\ndata-dir = {}\napi-port = {api}\npeering-port = {peer}\nthread-pool-size = 2\nenable-access-logging = true\n",
            data.display()
        );
        if i > 0 {
            let err = app
                .request("typesense.start", &json!({"bin":bin}).to_string())
                .unwrap_err();
            assert_eq!(err.code, "dataVersion");
            assert!(!base.contains(data.to_str().unwrap()));
        }
        let saved = save(&app, &cfg);
        let raw = fs::read_to_string(root.join("typesense/typesense-server.ini")).unwrap();
        let key = raw
            .lines()
            .find_map(|l| l.strip_prefix("api-key = "))
            .unwrap();
        assert_eq!(key.len(), 64);
        assert!(!saved.to_string().contains(key));
        let checked = call(&app, "typesense.check", json!({"bin":bin}));
        assert!(!checked.to_string().contains(key));
        let launched = Instant::now();
        let start = call(&app, "typesense.start", json!({"bin":bin}));
        assert!(
            launched.elapsed() >= Duration::from_secs(2),
            "reported running before the two-second startup window elapsed"
        );
        assert_eq!(start["state"], "running");
        let pid = start["pid"].as_u64().unwrap();
        for credential in [None, Some("bad-fixture")] {
            assert_eq!(request(api, "/collections", credential, None).0, 401);
        }
        assert_eq!(request(api, "/debug", None, None).0, 401);
        let release = request(api, "/debug", Some(key), None).1["version"]
            .as_str()
            .unwrap()
            .to_owned();
        assert_eq!(
            fs::read_to_string(data.join(".flyenv-release"))
                .unwrap()
                .trim(),
            release
        );
        assert_eq!(
            request(
                api,
                "/collections",
                Some(key),
                Some(json!({"name":"fixture","fields":[{"name":"title","type":"string"}]}))
            )
            .0,
            201
        );
        assert_eq!(
            request(
                api,
                "/collections/fixture/documents",
                Some(key),
                Some(json!({"id":"one","title":format!("coral {release}")}))
            )
            .0,
            201
        );
        let search = "/collections/fixture/documents/search?q=coral&query_by=title";
        for (name, original) in [("api-port", api), ("peering-port", peer)] {
            let denied = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
            let busy = denied.local_addr().unwrap().port();
            save(
                &app,
                &cfg.replace(&format!("{name} = {original}"), &format!("{name} = {busy}")),
            );
            assert_eq!(
                app.request("typesense.restart", &json!({"bin":bin}).to_string())
                    .unwrap_err()
                    .code,
                "listen"
            );
            assert_eq!(call(&app, "typesense.status", json!({}))["pid"], pid);
            assert_eq!(request(api, search, Some(key), None).1["found"], 1);
        }
        save(&app, &cfg);
        let failure_dir = tmp
            .path()
            .canonicalize()
            .unwrap()
            .join(format!("failed-{i}"));
        fs::create_dir(&failure_dir).unwrap();
        let wrapper = failure_dir.join("typesense-server");
        std::os::unix::fs::symlink(bin, failure_dir.join("engine")).unwrap();
        fs::write(
            &wrapper,
            r#"#!/bin/sh
if [ "$1" = --version ]; then exec "$(dirname "$0")/engine" --version; fi
cat "${1#--config=}" >&2
exit 41
"#,
        )
        .unwrap();
        fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o700)).unwrap();
        call(
            &app,
            "typesense.scan",
            json!({"dirs":[bin.parent().unwrap(),failure_dir]}),
        );
        let fresh = cfg.replace(data.to_str().unwrap(), "uninitialized");
        save(&app, &fresh);
        let denied = app
            .request(
                "typesense.startVersion",
                &json!({"bin":wrapper}).to_string(),
            )
            .unwrap_err();
        assert_eq!(denied.code, "inUse");
        let late = app
            .request("typesense.start", &json!({"bin":wrapper}).to_string())
            .unwrap_err();
        assert!(
            late.message.contains("41") && late.message.contains("Restored"),
            "Unexpected exit or recovery: {}",
            late.message.replace(key, "[redacted]")
        );
        assert!(!late.message.contains(key));
        assert!(
            fs::read_dir(root.join("typesense/uninitialized"))
                .unwrap()
                .next()
                .is_none()
        );
        save(&app, &cfg);
        let recovered = call(&app, "typesense.status", json!({}));
        assert_eq!(recovered["state"], "running");
        assert_ne!(recovered["pid"], pid);
        assert_eq!(request(api, search, Some(key), None).1["found"], 1);
        let startup = call(&app, "typesense.logs", json!({"kind":"startup"}));
        assert!(startup["text"].as_str().unwrap().contains("ready"));
        assert!(!startup.to_string().contains(key));
        app.shutdown().unwrap();
        drop(app);
        gone(api);
        gone(peer);
        let reopened = AppContext::open(root.clone()).unwrap();
        select(&reopened, bin);
        let again = call(&reopened, "typesense.start", json!({"bin":bin}));
        assert_ne!(again["pid"], pid);
        assert_eq!(
            request(api, search, Some(key), None).1["hits"][0]["document"]["title"],
            format!("coral {release}")
        );
        call(&reopened, "typesense.stop", json!({}));
        gone(api);
        gone(peer);
        let access = call(&reopened, "typesense.logs", json!({"kind":"access"}));
        assert!(access["text"].as_str().unwrap().contains("/collections"));
        assert!(!access.to_string().contains(key));
        let server = call(&reopened, "typesense.logs", json!({"kind":"server"}));
        assert!(server["exists"].as_bool().unwrap());
        assert!(!server.to_string().contains(key));
        println!(
            "Typesense {release} API {api} / peering {peer}: {pid} -> {}; both competing ports kept owner, search persisted",
            again["pid"]
        );
        reopened.shutdown().unwrap();
    }
}

#[test]
fn failed_launch_keeps_preexisting_release_marker() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();
    let root = base.join("app");
    let dir = base.join("test binary");
    fs::create_dir(&dir).unwrap();
    let bin = dir.join("typesense-server");
    fs::write(
        &bin,
        "#!/bin/sh\nif [ \"$1\" = --version ]; then echo 'Typesense 29.1'; exit 1; fi\nexit 41\n",
    )
    .unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    let app = AppContext::open(root.clone()).unwrap();
    select(&app, &bin);
    let (api, peer) = ports();
    save(
        &app,
        &format!(
            "[server]\napi-key=<stored-api-key>\ndata-dir=data\napi-port={api}\npeering-port={peer}\n"
        ),
    );
    let marker = root.join("typesense/data/.flyenv-release");
    fs::create_dir_all(marker.parent().unwrap()).unwrap();
    fs::write(&marker, "29.1\n").unwrap();
    let err = app
        .request("typesense.start", &json!({"bin":bin}).to_string())
        .unwrap_err();
    assert!(err.message.contains("41"));
    assert_eq!(fs::read_to_string(marker).unwrap(), "29.1\n");
}

#[cfg(target_os = "macos")]
#[path = "typesense_service/legacy.rs"]
mod legacy;
