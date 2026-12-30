#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    time::{Duration, Instant},
};

fn call(app: &AppContext, route: &str, body: Value) -> Value {
    let raw = app.request(route, &body.to_string()).unwrap();
    serde_json::from_str(&raw).unwrap()
}
fn api(port: u16, uri: &str, key: Option<&str>, data: Option<Value>) -> (u16, Value) {
    let mut socket = TcpStream::connect(("127.0.0.1", port)).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let body = data.as_ref().map(Value::to_string).unwrap_or_default();
    write!(
        socket,
        "{} {uri} HTTP/1.0\r\nHost: 127.0.0.1\r\nConnection: close\r\n",
        if data.is_some() { "POST" } else { "GET" }
    )
    .unwrap();
    if let Some(key) = key {
        write!(socket, "Authorization: Bearer {key}\r\n").unwrap();
    }
    if data.is_some() {
        write!(
            socket,
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            body.len()
        )
        .unwrap();
    }
    write!(socket, "\r\n{body}").unwrap();
    let mut response = String::new();
    socket.read_to_string(&mut response).unwrap();
    let (head, body) = response.split_once("\r\n\r\n").unwrap();
    (
        head.split_whitespace().nth(1).unwrap().parse().unwrap(),
        serde_json::from_str(body).unwrap(),
    )
}
fn index(port: u16, key: Option<&str>, word: &str) {
    let (code, task) = api(
        port,
        "/indexes/books/documents?primaryKey=id",
        key,
        Some(json!([{"id":1,"title":word}])),
    );
    assert_eq!(code, 202);
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        let (code, state) = api(port, &format!("/tasks/{}", task["taskUid"]), key, None);
        assert_eq!(code, 200);
        if state["status"] == "succeeded" {
            break;
        }
        assert_ne!(state["status"], "failed");
        assert!(Instant::now() < until);
        std::thread::sleep(Duration::from_millis(35));
    }
}
fn search(port: u16, key: Option<&str>, word: &str) -> usize {
    let (code, results) = api(port, "/indexes/books/search", key, Some(json!({"q":word})));
    assert_eq!(code, 200);
    results["hits"].as_array().unwrap().len()
}
#[test]
#[ignore = "requires two real Meilisearch versions supplied through FLYENV_TEST_MEILI_NEW and FLYENV_TEST_MEILI_OLD"]
fn separate_versions_keep_search_data_and_credentials_private() {
    let area = tempfile::tempdir().unwrap();
    let home = area.path().canonicalize().unwrap();
    let bin = |var| {
        PathBuf::from(std::env::var_os(var).unwrap())
            .canonicalize()
            .unwrap()
    };
    let new = bin("FLYENV_TEST_MEILI_NEW");
    let old = bin("FLYENV_TEST_MEILI_OLD");
    // A duplicate version whose foreground invocation fails exercises rollback without
    // changing either engine or introducing a bad option into the user's shared TOML.
    let broken_dir = home.join("incomplete-installation");
    fs::create_dir(&broken_dir).unwrap();
    let broken = broken_dir.join("meilisearch");
    std::os::unix::fs::symlink(&new, broken_dir.join("real")).unwrap();
    fs::write(&broken, "#!/bin/sh\nif [ \"$1\" = --version ]; then exec \"$(dirname \"$0\")/real\" --version; fi\nexit 41\n").unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&broken, fs::Permissions::from_mode(0o700)).unwrap();
    let dirs = [
        new.parent().unwrap(),
        old.parent().unwrap(),
        broken_dir.as_path(),
    ];
    let app = AppContext::open(home.clone()).unwrap();
    let installed = call(&app, "meilisearch.scan", json!({"dirs":dirs}));
    let version = |bin: &PathBuf| {
        installed
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["bin"] == json!(bin))
            .unwrap()["version"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let new_version = version(&new);
    let old_version = version(&old);
    assert_ne!(new_version, old_version);
    let select = |bin: &PathBuf| {
        call(
            &app,
            "meilisearchPreferences.save",
            json!({"selected":bin,"dirs":dirs,"notes":{}}),
        )
    };
    let target = |bin: &PathBuf| call(&app, "meilisearch.ext.documentTarget", json!({"bin":bin}));
    let new_target = target(&new);
    let old_target = target(&old);
    let dir = |row: &Value| PathBuf::from(row["directory"].as_str().unwrap());
    let new_dir = dir(&new_target);
    let old_dir = dir(&old_target);
    assert_ne!(new_dir, old_dir);
    assert!(
        !new_dir.exists() && !old_dir.exists(),
        "display created data directories"
    );
    let prefs = call(&app, "meilisearchPreferences.get", json!({}));
    assert_eq!(prefs["selected"], "");
    select(&new);
    let port = TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let read = || call(&app, "meilisearch.configRead", json!({}));
    let save = |text: &str| {
        call(
            &app,
            "meilisearch.configSave",
            json!({"revision":read()["revision"],"text":text}),
        )
    };
    let open = |bin: &PathBuf| call(&app, "meilisearch.start", json!({"bin":bin}));
    let stop = || call(&app, "meilisearch.stop", json!({}));
    let default = read();
    assert_eq!(
        default["text"],
        call(&app, "meilisearch.configDefault", json!({}))
    );
    let config = default["text"]
        .as_str()
        .unwrap()
        .replace("localhost:7700", &format!("127.0.0.1:{port}"));
    save(&config);
    let launched = Instant::now();
    let a = open(&new);
    assert!(
        launched.elapsed() >= Duration::from_secs(2),
        "reported running before the two-second startup window elapsed"
    );
    assert_eq!(a["state"], "running");
    assert_eq!(
        call(&app, "meilisearch.ext.webUrl", json!({})),
        format!("http://127.0.0.1:{port}/")
    );
    assert_eq!(api(port, "/indexes", None, None).0, 200);
    let main = PathBuf::from(read()["path"].as_str().unwrap());
    let other_port = if port == 7700 { 7701 } else { 7700 };
    let web = || call(&app, "meilisearch.ext.webUrl", json!({}));
    let saved = fs::read_to_string(&main).unwrap();
    fs::write(
        &main,
        format!("# http_addr = \"localhost:{other_port}\"\n{saved}"),
    )
    .unwrap();
    assert_eq!(web(), Value::Null);
    fs::remove_file(&main).unwrap();
    assert_eq!(web(), Value::Null);
    assert!(!main.exists());
    fs::write(&main, saved).unwrap();
    assert_eq!(web(), format!("http://127.0.0.1:{port}/"));
    index(port, None, "Fjord");
    assert_eq!(search(port, None, "Fjord"), 1);
    stop();
    let log = call(
        &app,
        "meilisearch.logs",
        json!({"kind":new_target["stderrKind"]}),
    );
    assert!(!log["text"].as_str().unwrap().contains("--master-key"));
    let log_path = home
        .join("meilisearch")
        .join(format!("meilisearch-{new_version}-start-error.log"));
    assert!(
        !fs::read_to_string(log_path)
            .unwrap()
            .contains("--master-key")
    );
    let key = "private-acceptance-only-guard";
    let protected = config
        .replace("env = \"development\"", "env = \"production\"")
        .replace(
            "# master_key = \"YOUR_MASTER_KEY_VALUE\"",
            &format!("master_key = \"{key}\""),
        );
    assert!(!save(&protected).to_string().contains(key));
    assert!(!read().to_string().contains(key));
    assert!(
        !save(&format!(
            "{}\n# keep the configured key\n",
            read()["text"].as_str().unwrap()
        ))
        .to_string()
        .contains(key)
    );
    // An incidental occurrence in another TOML field must round-trip without
    // changing the database target or disclosing the actual authentication key.
    let protected = protected.replace("./data.ms", &format!("./data-{key}"));
    save(&protected);
    let display = read()["text"].as_str().unwrap().to_owned();
    assert!(!display.contains(key));
    let private_path = PathBuf::from(read()["path"].as_str().unwrap());
    let before = fs::read(&private_path).unwrap();
    save(&display);
    assert!(before == fs::read(&private_path).unwrap());
    // Keep the original data in place while exercising the remaining restarts.
    let protected = protected.replace(&format!("./data-{key}"), "./data.ms");
    save(&protected);
    let b = open(&new);
    assert_ne!(a["pid"], b["pid"]);
    assert_eq!(api(port, "/indexes", None, None).0, 401);
    assert_eq!(search(port, Some(key), "Fjord"), 1);
    assert_eq!(
        api(port, "/version", Some(key), None).1["pkgVersion"],
        new_version
    );
    let guarded = json!({"bin":new,"generation":b["generation"]}).to_string();
    let prior = fs::read(&private_path).unwrap();
    for (name, invalid) in [
        ("log_level", "NO_SUCH_LEVEL"),
        ("log_level", "info"),
        ("max_indexing_memory", "invalid-size"),
        ("http_payload_size_limit", "invalid-size"),
    ] {
        let mut bad = protected
            .lines()
            .filter(|line| !line.starts_with(&format!("{name} =")))
            .collect::<Vec<_>>()
            .join("\n");
        bad.push_str(&format!("\n{name} = '{invalid}'\n"));
        assert_eq!(
            app.request(
                "meilisearch.configSave",
                &json!({"revision":read()["revision"],"text":bad}).to_string()
            )
            .unwrap_err()
            .code,
            "config"
        );
        assert!(prior == fs::read(&private_path).unwrap());
        fs::write(&private_path, &bad).unwrap();
        assert_eq!(
            app.request("meilisearch.check", &json!({"bin":new}).to_string())
                .unwrap_err()
                .code,
            "config"
        );
        assert_eq!(
            app.request("meilisearch.restartSaved", &guarded)
                .unwrap_err()
                .code,
            "config"
        );
        assert_eq!(call(&app, "meilisearch.status", json!({}))["pid"], b["pid"]);
        assert_eq!(search(port, Some(key), "Fjord"), 1);
        fs::write(&private_path, &prior).unwrap();
    }
    assert_eq!(
        call(
            &app,
            "meilisearch.restartSaved",
            serde_json::from_str(&guarded).unwrap()
        )["pid"],
        b["pid"]
    );
    let occupied = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let elsewhere = occupied.local_addr().unwrap().port();
    save(&protected.replace(&format!(":{port}"), &format!(":{elsewhere}")));
    let guard = json!({"bin":new,"generation":b["generation"]}).to_string();
    assert_eq!(
        app.request("meilisearch.restartSaved", &guard)
            .unwrap_err()
            .code,
        "listen"
    );
    assert_eq!(call(&app, "meilisearch.status", json!({}))["pid"], b["pid"]);
    assert_eq!(search(port, Some(key), "Fjord"), 1);
    save(&(protected.clone() + "\n# accepted revision\n"));
    let restarted: Value =
        serde_json::from_str(&app.request("meilisearch.restartSaved", &guard).unwrap()).unwrap();
    assert_ne!(restarted["pid"], b["pid"]);
    assert!(app.request("meilisearch.restartSaved", &guard).is_err());
    assert_eq!(search(port, Some(key), "Fjord"), 1);
    let duplicate_target = target(&broken);
    assert_ne!(duplicate_target["stderrKind"], new_target["stderrKind"]);
    assert!(
        app.request(
            "meilisearch.logs",
            &json!({"kind":duplicate_target["stderrKind"]}).to_string()
        )
        .is_err()
    );
    let error = app
        .request("meilisearch.start", &json!({"bin":broken}).to_string())
        .unwrap_err();
    assert!(error.message.contains("Restored prior"));
    let b = call(&app, "meilisearch.status", json!({}));
    assert_eq!(b["bin"], json!(new));
    assert_eq!(search(port, Some(key), "Fjord"), 1);
    let marker = new_dir.join("data.ms/VERSION");
    assert_eq!(fs::read_to_string(&marker).unwrap().trim(), new_version);
    // A pre-existing incompatible target must not interrupt the active listener.
    let other_db = old_dir.join("data.ms");
    fs::create_dir_all(&other_db).unwrap();
    fs::write(other_db.join("VERSION"), &new_version).unwrap();
    let rejected = app
        .request("meilisearch.start", &json!({"bin":old}).to_string())
        .unwrap_err();
    assert_eq!(rejected.code, "dataVersion");
    assert_eq!(call(&app, "meilisearch.status", json!({}))["pid"], b["pid"]);
    assert_eq!(search(port, Some(key), "Fjord"), 1);
    fs::remove_file(other_db.join("VERSION")).unwrap();
    fs::remove_dir(other_db).unwrap();
    let c = open(&old);
    assert_ne!(c["pid"], b["pid"]);
    select(&old);
    assert_eq!(
        api(port, "/version", Some(key), None).1["pkgVersion"],
        old_version
    );
    assert!(
        api(port, "/indexes", Some(key), None).1["results"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    index(port, Some(key), "Glacier");
    assert_eq!(search(port, Some(key), "Glacier"), 1);
    assert!(
        app.request(
            "meilisearch.logs",
            &json!({"kind":new_target["stderrKind"]}).to_string()
        )
        .is_err()
    );
    stop();
    let dormant = new_dir.with_extension("retained");
    fs::rename(&new_dir, &dormant).unwrap();
    assert!(
        std::process::Command::new("/bin/cp")
            .args(["-R"])
            .arg(&old_dir)
            .arg(&new_dir)
            .status()
            .unwrap()
            .success()
    );
    select(&new);
    assert_eq!(
        app.request("meilisearch.start", &json!({"bin":new}).to_string())
            .unwrap_err()
            .code,
        "dataVersion"
    );
    assert_eq!(
        fs::read_to_string(new_dir.join("data.ms/VERSION"))
            .unwrap()
            .trim(),
        old_version
    );
    select(&old);
    open(&old);
    assert_eq!(search(port, Some(key), "Glacier"), 1);
    stop();
    fs::remove_dir_all(&new_dir).unwrap();
    fs::rename(dormant, &new_dir).unwrap();
    select(&new);
    open(&new);
    assert_eq!(search(port, Some(key), "Fjord"), 1);
    for v in [new_version, old_version] {
        for stream in ["error", "out"] {
            let path = home
                .join("meilisearch")
                .join(format!("meilisearch-{v}-start-{stream}.log"));
            let persisted = fs::read_to_string(&path).unwrap();
            assert!(!persisted.contains(key));
            assert!(!persisted.contains("--master-key"));
            assert_eq!(fs::metadata(path).unwrap().permissions().mode() & 0o077, 0);
        }
    }
    app.shutdown().unwrap();
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires FLYENV_TEST_MEILI_NEW and FLYENV_TEST_MEILI_OLD"]
fn original_toml_and_authenticated_tls_use_the_chosen_version() {
    for variable in ["FLYENV_TEST_MEILI_NEW", "FLYENV_TEST_MEILI_OLD"] {
        verify_options_and_tls(variable);
    }
}

#[cfg(target_os = "macos")]
fn verify_options_and_tls(variable: &str) {
    use std::process::Command;
    let area = tempfile::tempdir().unwrap();
    let home = area.path().canonicalize().unwrap();
    let app = AppContext::open(home.clone()).unwrap();
    let bin = PathBuf::from(std::env::var_os(variable).unwrap())
        .canonicalize()
        .unwrap();
    let dirs = [bin.parent().unwrap()];
    call(&app, "meilisearch.scan", json!({"dirs":dirs}));
    call(
        &app,
        "meilisearchPreferences.save",
        json!({"selected":bin,"dirs":dirs,"notes":{}}),
    );
    let target = call(&app, "meilisearch.ext.documentTarget", json!({"bin":bin}));
    let cwd = PathBuf::from(target["directory"].as_str().unwrap());
    let port = TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let launch = |extra: &str| {
        let file = call(&app, "meilisearch.configRead", json!({}));
        let text = format!(
            "http_addr = \"127.0.0.1:{port}\"\nno_analytics = true\nexperimental_max_number_of_batched_tasks = 100\n{extra}\n"
        );
        call(
            &app,
            "meilisearch.configSave",
            json!({"revision":file["revision"],"text":text}),
        );
        let started = app.request("meilisearch.start", &json!({"bin":bin}).to_string());
        if let Err(e) = started {
            let log = call(
                &app,
                "meilisearch.logs",
                json!({"kind":target["stderrKind"]}),
            );
            panic!(
                "Meilisearch {e}: {}",
                log["text"]
                    .as_str()
                    .unwrap()
                    .lines()
                    .rev()
                    .take(6)
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
    };
    let stop = || {
        call(&app, "meilisearch.stop", json!({}));
    };
    launch("");
    index(port, None, "Lighthouse");
    for name in ["/dumps", "/snapshots"] {
        let (code, created) = api(port, name, None, Some(json!({})));
        assert_eq!(code, 202, "{created}");
        let until = Instant::now() + Duration::from_secs(40);
        loop {
            let (code, state) = api(port, &format!("/tasks/{}", created["taskUid"]), None, None);
            assert_eq!(code, 200);
            if state["status"] == "succeeded" {
                break;
            }
            assert!(
                state["status"] != "failed" && Instant::now() < until,
                "{state}"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    stop();
    for kind in ["dump", "snapshot"] {
        let file = fs::read_dir(cwd.join(format!("{kind}s")))
            .unwrap()
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .find(|p| p.is_file())
            .expect("generated export");
        launch(&format!(
            "db_path = \"{}/from-{kind}\"\nimport_{kind} = \"{}\"",
            cwd.display(),
            file.display()
        ));
        // Both baseline engines accept these TOML options but do not import
        // without a separate CLI flag. FlyEnv never supplied that flag.
        let (code, indexes) = api(port, "/indexes", None, None);
        assert_eq!(code, 200);
        assert_eq!(indexes["results"], json!([]));
        let original = fs::read_to_string(home.join("meilisearch/meilisearch.toml")).unwrap();
        assert!(original.contains(&format!("import_{kind} = ")));
        stop();
    }
    fs::write(cwd.join("tls.cnf"),"[req]\ndistinguished_name=dn\n[dn]\n[server]\nbasicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature,keyEncipherment\nextendedKeyUsage=serverAuth\nsubjectAltName=IP:127.0.0.1,DNS:localhost\n").unwrap();
    assert!(
        Command::new("/usr/bin/openssl")
            .current_dir(&cwd)
            .args([
                "req",
                "-new",
                "-newkey",
                "rsa:2048",
                "-x509",
                "-nodes",
                "-config",
                "tls.cnf",
                "-extensions",
                "server",
                "-days",
                "1",
                "-subj",
                "/CN=localhost",
                "-keyout",
                "server.key",
                "-out",
                "server.pem"
            ])
            .output()
            .unwrap()
            .status
            .success()
    );
    launch(
        "ssl_cert_path = \"server.pem\"\nssl_key_path = \"server.key\"\nssl_resumption = true\nssl_tickets = true",
    );
    let url = format!("https://127.0.0.1:{port}/");
    assert_eq!(call(&app, "meilisearch.ext.webUrl", json!({})), url);
    let client = |argument: &str| {
        Command::new("python3")
            .current_dir(&cwd)
            .arg("-B")
            .arg(
                PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("../../tests/parity/meilisearch-client-auth.py"),
            )
            .arg(argument)
            .status()
            .unwrap()
    };
    let result = client(&format!("server:{port}"));
    stop();
    assert!(result.success(), "TLS failed with {variable}");
    assert!(client("prepare").success());
    launch(
        "ssl_cert_path = \"server.pem\"\nssl_key_path = \"server.key\"\nssl_auth_path = \"config/fixture-ca.pem\"\nssl_require_auth = true",
    );
    assert_eq!(call(&app, "meilisearch.ext.webUrl", json!({})), url);
    let result = client(&format!("mutual:{port}"));
    stop();
    assert!(
        result.success(),
        "client authentication failed with {variable}"
    );
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
    eprintln!(
        "{variable} {port}: TLS, anonymous rejection, client authentication and stop verified"
    );
}
