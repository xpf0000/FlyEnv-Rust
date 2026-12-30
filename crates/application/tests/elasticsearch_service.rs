#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    fs,
    net::{TcpListener, TcpStream},
    path::PathBuf,
};
fn call(app: &AppContext, route: &str, body: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &body.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}
fn api(port: u16, method: &str, path: &str, body: Option<Value>) -> (u16, Value) {
    let mut cmd = std::process::Command::new("/usr/bin/curl");
    cmd.env_clear().args([
        "-q",
        "--noproxy",
        "*",
        "--silent",
        "--show-error",
        "--max-time",
        "20",
        "--request",
        method,
        "--header",
        "Content-Type: application/json",
        "--write-out",
        "\n%{http_code}",
    ]);
    if let Some(body) = body {
        cmd.arg("--data-binary").arg(body.to_string());
    }
    let output = cmd
        .arg(format!("http://127.0.0.1:{port}{path}"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{method} {path}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    let (body, code) = text.rsplit_once('\n').unwrap();
    (
        code.parse().unwrap(),
        serde_json::from_str(body).unwrap_or_else(|e| {
            panic!(
                "{method} {path} returned {code}: {e} ({})",
                body.chars().take(200).collect::<String>()
            )
        }),
    )
}
#[test]
#[ignore = "two real Elasticsearch bin/elasticsearch installations (FLYENV_TEST_ELASTICSEARCH_BINS)"]
fn two_development_nodes_keep_their_indexes_and_exact_jvm_owners() {
    let code = tempfile::tempdir().unwrap();
    let bins = std::env::split_paths(&std::env::var_os("FLYENV_TEST_ELASTICSEARCH_BINS").unwrap())
        .enumerate()
        .map(|(i, p)| {
            // A code-only fixture exercises explicit development mode. Never start against
            // an administrator's existing distribution configuration, plugins or data.
            let p = p.canonicalize().unwrap();
            let distribution = p.parent().unwrap().parent().unwrap();
            let dest = code.path().canonicalize().unwrap().join(i.to_string());
            fs::create_dir(&dest).unwrap();
            for item in [
                "bin",
                "lib",
                "modules",
                if cfg!(target_os = "macos") {
                    "jdk.app"
                } else {
                    "jdk"
                },
            ] {
                let mut copy = std::process::Command::new("/bin/cp");
                copy.arg(if cfg!(target_os = "macos") {
                    "-cR"
                } else {
                    "-R"
                });
                assert!(
                    copy.arg(distribution.join(item))
                        .arg(dest.join(item))
                        .status()
                        .unwrap()
                        .success()
                );
            }
            dest.join("bin/elasticsearch")
        })
        .collect::<Vec<_>>();
    assert_eq!(bins.len(), 2);
    let dirs = bins.iter().map(|p| p.parent().unwrap()).collect::<Vec<_>>();
    let root = tempfile::tempdir().unwrap();
    let app = AppContext::open(root.path().canonicalize().unwrap()).unwrap();
    let rows = call(&app, "elasticsearch.scan", json!({"dirs":dirs}));
    let versions = bins
        .iter()
        .map(|b| {
            rows.as_array()
                .unwrap()
                .iter()
                .find(|v| v["bin"] == json!(b))
                .expect("real engine must be discovered")["version"]
                .clone()
        })
        .collect::<Vec<_>>();
    assert_ne!(versions[0], versions[1]);
    let select = |i: usize| {
        call(
            &app,
            "elasticsearchPreferences.save",
            json!({"selected":bins[i],"dirs":dirs,"notes":{}}),
        )
    };
    let target = |i: usize| {
        call(
            &app,
            "elasticsearch.ext.documentTarget",
            json!({"bin":bins[i]}),
        )
    };
    let start = |i: usize| call(&app, "elasticsearch.start", json!({"bin":bins[i]}));
    let stop = || call(&app, "elasticsearch.stop", json!({}));
    let read = |k: &str| call(&app, "elasticsearch.configRead", json!({"target":k}));
    let save = |v: &Value, text: &str| {
        call(
            &app,
            "elasticsearch.configSave",
            json!({"revision":v["revision"],"text":text}),
        )
    };
    let reservations = (0..4)
        .map(|_| TcpListener::bind(("127.0.0.1", 0)).unwrap())
        .collect::<Vec<_>>();
    let ports = reservations
        .iter()
        .map(|l| l.local_addr().unwrap().port())
        .collect::<Vec<_>>();
    drop(reservations);
    let mut yamls = vec![];
    let mut docs = vec![];
    for (i, bin) in bins.iter().enumerate() {
        select(i);
        let empty = target(i);
        assert_eq!(empty["enabled"], false);
        assert!(!PathBuf::from(empty["directory"].as_str().unwrap()).exists());
        assert_eq!(
            app.request("elasticsearch.start", &json!({"bin":bin}).to_string())
                .unwrap_err()
                .code,
            "developmentMode"
        );
        let p = call(
            &app,
            "elasticsearch.ext.enableDevelopment",
            json!({"bin":bin}),
        );
        assert_eq!(p["enabled"], true);
        let id = p["id"].as_str().unwrap();
        let yaml = read(&format!("{id}:elasticsearch.yml"));
        let text = yaml["text"]
            .as_str()
            .unwrap()
            .replace("http.port: 9200", &format!("http.port: {}", ports[2 * i]))
            .replace(
                "transport.port: 9300",
                &format!("transport.port: {}", ports[2 * i + 1]),
            );
        // The private runner shares a nearly full test volume. Keep disk
        // safeguards active, with absolute watermarks for this small fixture.
        let text = text
            + "\ncluster.routing.allocation.disk.watermark.low: 256mb\ncluster.routing.allocation.disk.watermark.high: 192mb\ncluster.routing.allocation.disk.watermark.flood_stage: 128mb\n";
        yamls.push(save(&yaml, &text));
        docs.push(p);
    }
    select(0);
    assert!(
        app.request(
            "elasticsearch.configSave",
            &json!({"revision":yamls[1]["revision"],"text":yamls[1]["text"]}).to_string()
        )
        .is_err()
    );
    for (turn, i) in [0usize, 1, 0, 1].into_iter().enumerate() {
        eprintln!("Starting selected Elasticsearch {}", versions[i]);
        let state = start(i);
        select(i);
        assert_eq!(state["state"], "running");
        let port = ports[2 * i];
        let (status, about) = api(port, "GET", "/", None);
        assert_eq!(status, 200);
        assert_eq!(about["version"]["number"], versions[i]);
        let node = api(
            port,
            "GET",
            "/_nodes/_local/process?filter_path=nodes.*.process.id",
            None,
        )
        .1;
        assert_eq!(
            node["nodes"].as_object().unwrap().values().next().unwrap()["process"]["id"],
            state["pid"]
        );
        let (status, _) = api(port, "GET", "/private-table/_doc/1", None);
        if status == 404 {
            assert_eq!(
                api(
                    port,
                    "PUT",
                    "/private-table/_doc/1?refresh=true",
                    Some(json!({"version":versions[i]}))
                )
                .0,
                201
            );
        }
        assert_eq!(
            api(port, "GET", "/private-table/_search", None).1["hits"]["hits"][0]["_source"]["version"],
            versions[i]
        );
        let key = format!("{}:elasticsearch.log", docs[i]["id"].as_str().unwrap());
        let log = call(&app, "elasticsearch.logs", json!({"kind":key}));
        assert!(!log["text"].as_str().unwrap().is_empty());
        if i == 0 {
            if turn == 0 {
                // Fail after stopping the previous owner, inside the real target engine.
                let bad = PathBuf::from(docs[1]["directory"].as_str().unwrap()).join("data/_state");
                fs::write(&bad, "private invalid cluster metadata directory").unwrap();
                let error = app
                    .request("elasticsearch.start", &json!({"bin":bins[1]}).to_string())
                    .unwrap_err();
                assert!(error.message.contains("Restored the previous"), "{error}");
                fs::remove_file(bad).unwrap();
                assert_eq!(
                    api(port, "GET", "/private-table/_doc/1", None).1["_source"]["version"],
                    versions[0]
                );
            }
            let state = call(&app, "elasticsearch.status", json!({}));
            let held = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            let other = held.local_addr().unwrap().port();
            let key = format!("{}:elasticsearch.yml", docs[0]["id"].as_str().unwrap());
            let doc = read(&key);
            save(
                &doc,
                &doc["text"].as_str().unwrap().replace(
                    &format!("transport.port: {}", ports[1]),
                    &format!("transport.port: {other}"),
                ),
            );
            let args = json!({"bin":bins[0],"generation":state["generation"]}).to_string();
            assert_eq!(
                app.request("elasticsearch.restartSaved", &args)
                    .unwrap_err()
                    .code,
                "listen"
            );
            assert_eq!(
                call(&app, "elasticsearch.status", json!({}))["pid"],
                state["pid"]
            );
            save(&read(&key), doc["text"].as_str().unwrap());
        }
    }
    stop();
    let root = PathBuf::from(docs[1]["directory"].as_str().unwrap());
    let yaml = root.join("config/elasticsearch.yml");
    let plain = fs::read_to_string(&yaml).unwrap();
    let protected = plain.replace(
        "xpack.security.enabled: false",
        "xpack.security.enabled: true",
    );
    fs::write(&yaml, &protected).unwrap();
    for (route, args) in [
        (
            "elasticsearch.ext.enableDevelopment",
            json!({"bin":bins[1]}),
        ),
        ("elasticsearch.start", json!({"bin":bins[1]})),
        (
            "elasticsearch.configSave",
            json!({"text":plain,"revision":yamls[1]["revision"]}),
        ),
    ] {
        assert_eq!(
            app.request(route, &args.to_string()).unwrap_err().code,
            "securedProfile"
        );
    }
    assert_eq!(fs::read_to_string(&yaml).unwrap(), protected);
    fs::write(&yaml, plain).unwrap();
    fs::rename(root.join("data"), root.join("original-data")).unwrap();
    fs::create_dir(root.join("data")).unwrap();
    assert_eq!(
        app.request("elasticsearch.start", &json!({"bin":bins[1]}).to_string())
            .unwrap_err()
            .code,
        "ownership"
    );
    app.shutdown().unwrap();
    for p in ports {
        assert!(TcpStream::connect(("127.0.0.1", p)).is_err());
    }
    for doc in docs {
        assert!(
            fs::metadata(PathBuf::from(doc["directory"].as_str().unwrap()).join("data"))
                .unwrap()
                .is_dir()
        );
    }
}

#[test]
#[cfg(target_os = "macos")]
#[ignore = "requires real FLYENV_TEST_ELASTICSEARCH_BINS and the isolated macOS TLS fixture"]
fn selected_distributions_keep_their_tls_realm_and_reopen_their_own_indexes() {
    use std::{
        io::Write,
        path::Path,
        process::{Command, Stdio},
        time::{Duration, Instant},
    };
    let root = tempfile::tempdir().unwrap();
    let profile = root.path().canonicalize().unwrap();
    let app = AppContext::open(profile.clone()).unwrap();
    let fixture = || {
        let mut python = Command::new("python3");
        python.arg("-B").arg(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/parity/elasticsearch-auth-fixture.py"),
        );
        python
    };
    for installation in
        std::env::split_paths(&std::env::var_os("FLYENV_TEST_ELASTICSEARCH_BINS").unwrap())
    {
        let source = installation.canonicalize().unwrap();
        let temp = tempfile::tempdir().unwrap();
        let workspace = temp.path().canonicalize().unwrap();
        let output = fixture()
            .arg("prepare")
            .arg(source.parent().unwrap().parent().unwrap())
            .arg(&workspace)
            .stderr(Stdio::inherit())
            .output()
            .unwrap();
        assert!(output.status.success());
        let access: Value = serde_json::from_slice(&output.stdout).unwrap();
        let dist = workspace.join("0");
        let bin = dist.join("bin/elasticsearch");
        let scan = call(&app, "elasticsearch.scan", json!({"dirs":[dist]}));
        let version = scan
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["bin"] == json!(bin))
            .expect("distribution")["version"]
            .as_str()
            .unwrap();
        call(
            &app,
            "elasticsearchPreferences.save",
            json!({"selected":bin,"dirs":[dist],"notes":{}}),
        );
        let args = json!({"bin":bin});
        let target = call(&app, "elasticsearch.ext.documentTarget", args.clone());
        assert_eq!(target["directory"], json!(dist));
        let id = target["id"].as_str().unwrap();
        let doc = call(
            &app,
            "elasticsearch.configRead",
            json!({"target":format!("{id}:elasticsearch.yml")}),
        );
        let original = fs::read_to_string(dist.join("config/elasticsearch.yml")).unwrap();
        assert_eq!(doc["text"], original);
        let accounts = fs::read(dist.join("config/users")).unwrap();
        for mode in ["create", "read"] {
            let start = Instant::now();
            let state = call(&app, "elasticsearch.start", args.clone());
            assert!(start.elapsed() >= Duration::from_secs(5));
            assert_eq!(state["state"], "running");
            let mut child = fixture()
                .arg(mode)
                .arg(&dist)
                .arg(state["pid"].to_string())
                .arg(version)
                .stdin(Stdio::piped())
                .spawn()
                .unwrap();
            child
                .stdin
                .take()
                .unwrap()
                .write_all(&output.stdout)
                .unwrap();
            assert!(child.wait().unwrap().success());
            let log = call(
                &app,
                "elasticsearch.logs",
                json!({"kind":format!("{id}:elasticsearch.log")}),
            );
            assert!(!log["text"].as_str().unwrap().is_empty());
            assert_eq!(
                call(&app, "elasticsearch.stop", json!({}))["state"],
                "stopped"
            );
            for name in ["http", "transport"] {
                assert!(
                    TcpStream::connect(("127.0.0.1", access[name].as_u64().unwrap() as u16))
                        .is_err()
                );
            }
            assert_eq!(
                fs::read_to_string(dist.join("config/elasticsearch.yml")).unwrap(),
                original
            );
            assert!(fs::read(dist.join("config/users")).unwrap() == accounts);
        }
    }
}
