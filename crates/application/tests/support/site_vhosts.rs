//! Real sites via the desktop routes. No external service, DNS or trusted CA.
use super::*;
use std::{
    io::{Read, Write},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::Duration,
};

struct Upstream {
    url: String,
    requests: Arc<AtomicUsize>,
    done: Arc<AtomicBool>,
    task: Option<thread::JoinHandle<()>>,
}
impl Upstream {
    fn serve(body: &'static str) -> Self {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        let done = Arc::new(AtomicBool::new(false));
        let stop = done.clone();
        let requests = Arc::new(AtomicUsize::new(0));
        let hits = requests.clone();
        let task = thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        stream.set_nonblocking(false).unwrap();
                        stream
                            .set_read_timeout(Some(Duration::from_secs(2)))
                            .unwrap();
                        let mut buf = [0; 4096];
                        if stream.read(&mut buf).unwrap_or_default() > 0 {
                            hits.fetch_add(1, Ordering::SeqCst);
                            let _ = write!(
                                stream,
                                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                                body.len()
                            );
                        }
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(10))
                    }
                    Err(err) => panic!("{err}"),
                }
            }
        });
        Self {
            url,
            requests,
            done,
            task: Some(task),
        }
    }
}
impl Drop for Upstream {
    fn drop(&mut self) {
        self.done.store(true, Ordering::Relaxed);
        self.task.take().unwrap().join().unwrap();
    }
}

fn exe(key: &str) -> PathBuf {
    env::split_paths(&env::var_os(key).unwrap())
        .next()
        .unwrap()
        .canonicalize()
        .unwrap()
}

fn ready(origin: Origin<'_>, path: &str, value: &str) {
    for _ in 0..30 {
        let output = origin.fetch(path);
        if output.status.success() && output.stdout == value.as_bytes() {
            return;
        }
        thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(
        origin.request(path),
        value,
        "{}:{}{path}",
        origin.name,
        origin.port
    );
}

fn edit(app: &AppContext, target: &Value, file: &Value, text: &str) -> Value {
    let saved = call(
        app,
        "hosts.ext.saveSiteVhost",
        json!({"target": target, "revision":file["revision"],"text":text}),
    );
    let path = Path::new(file["path"].as_str().unwrap());
    assert_eq!(fs::read_to_string(path).unwrap(), text);
    let reopened = call(app, "hosts.ext.readSiteVhost", target.clone());
    assert_eq!(saved["file"], reopened["file"]);
    saved
}

fn configure_servers(app: &AppContext) -> (Vec<u16>, [(&'static str, PathBuf); 4]) {
    let held = (0..16)
        .map(|_| TcpListener::bind(("127.0.0.1", 0)).unwrap())
        .collect::<Vec<_>>();
    let ports = held
        .iter()
        .map(|s| s.local_addr().unwrap().port())
        .collect::<Vec<_>>();
    drop(held);
    let engines = [
        ("nginx", exe("FLYENV_TEST_NGINX")),
        ("apache", exe("FLYENV_TEST_HTTPD")),
        ("caddy", exe("FLYENV_TEST_CADDY_BINS")),
        ("frankenphp", exe("FLYENV_TEST_FRANKENPHP_BINS")),
    ];
    for (i, (engine, bin)) in engines.iter().enumerate() {
        let rows = call(
            app,
            &format!("{engine}.scan"),
            json!({"dirs":[bin.parent().unwrap()]}),
        );
        assert!(
            rows.as_array()
                .unwrap()
                .iter()
                .any(|r| r["bin"] == json!(bin))
        );
        let mut selected = call(app, &format!("{engine}Preferences.get"), json!({}));
        selected["selected"] = json!(bin);
        call(app, &format!("{engine}Preferences.save"), selected);
        if *engine == "apache" {
            call(app, "apache.start", json!({"bin":bin}));
            call(app, "apache.stop", json!({}));
        }
        let config = call(app, &format!("{engine}.configRead"), json!({}));
        let text = match *engine {
            "apache" => format!("Listen 127.0.0.1:{}\nLogLevel info\n", ports[i]),
            "nginx" => with_base_listener(config["text"].as_str().unwrap(), ports[i]).replacen(
                "http {",
                "http {\n    include flyenv-sites.conf;",
                1,
            ),
            _ => caddy_fixture::http_site(&config, ports[i]),
        };
        call(
            app,
            &format!("{engine}.configSave"),
            json!({"revision":config["revision"],"text":text}),
        );
    }
    (ports, engines)
}

#[test]
#[ignore = "requires the four web engines on macOS"]
fn registrations_restart_running_servers_even_without_a_vhost_change() {
    let sandbox = tempfile::tempdir().unwrap();
    let base = sandbox.path().canonicalize().unwrap();
    let web = base.join("site");
    fs::create_dir(&web).unwrap();
    fs::write(web.join("index.html"), "restarted site").unwrap();
    let app = AppContext::open(base.join("data")).unwrap();
    let (ports, engines) = configure_servers(&app);
    let statuses = || {
        engines
            .each_ref()
            .map(|(id, _)| call(&app, &format!("{id}.status"), json!({})))
    };
    let check = |action: &str, before: &[Value; 4], running: usize| {
        let after = statuses();
        let last_generation = |owners: &[Value; 4]| {
            owners
                .iter()
                .map(|s| s["generation"].as_u64().unwrap())
                .max()
                .unwrap()
        };
        for (i, (engine, bin)) in engines.iter().enumerate() {
            if i >= running {
                assert!(
                    before[i]["pid"].is_null() && after[i]["pid"].is_null(),
                    "{engine} started on {action}"
                );
                assert_eq!(after[i]["generation"], before[i]["generation"]);
                continue;
            }
            assert_eq!(after[i]["state"], "running", "{engine}: {}", after[i]);
            assert_eq!(&after[i]["bin"], &json!(bin));
            assert_ne!(
                after[i]["pid"], before[i]["pid"],
                "{engine} did not restart on {action}"
            );
            assert!(after[i]["generation"].as_u64() > before[i]["generation"].as_u64());
            eprintln!(
                "{action}: {engine} {} -> {} (generation {})",
                before[i]["pid"], after[i]["pid"], after[i]["generation"]
            );
        }
        // OwnedService generations are process-wide. Only the isolated,
        // serial run can count launches without other tests consuming IDs.
        if env::args().any(|arg| arg == "--test-threads=1") {
            assert_eq!(
                last_generation(&after) - last_generation(before),
                running as u64,
                "unexpected number of launches on {action}"
            );
        }
        after
    };
    let mut list = call(&app, "hosts.ext.sites", json!({}));
    let mut site = json!({
        "name":"restart.test","alias":"","root":web,"httpPort":ports[4],"httpsPort":ports[5],
        "apachePort":0,"caddyPort":0,"frankenphpPort":0,
        "useSsl":false,"cert":"","key":"","phpBin":null,
    });
    let save = |list: &Value, site: &Value| {
        let saved = call(
            &app,
            "hosts.ext.saveSite",
            json!({"revision":list["revision"],"id":list["items"][0]["id"],"site":site}),
        );
        assert!(saved["applyError"].is_null(), "{saved}");
        saved
    };
    let remove = |list: &Value| {
        let result = call(
            &app,
            "hosts.ext.removeSite",
            json!({"revision":list["revision"],"id":list["items"][0]["id"]}),
        );
        assert!(result["applyError"].is_null(), "{result}");
        result
    };
    // A desktop first-site start is separate from applying a committed registration.
    let stopped = statuses();
    list = save(&list, &site);
    assert_eq!(list["staged"], true);
    check("stopped save", &stopped, 0);
    list = remove(&list);
    check("stopped remove", &stopped, 0);
    for (engine, bin) in &engines {
        call(&app, &format!("{engine}.startVersion"), json!({"bin":bin}));
    }
    let before = statuses();
    list = save(&list, &site);
    let added = check("add", &before, 4);
    let visit = |name| {
        ready(
            Origin {
                name,
                port: ports[4],
                cert: None,
            },
            "/",
            "restarted site",
        )
    };
    visit("restart.test");
    site["alias"] = "edited.test".into();
    list = save(&list, &site);
    let edited = check("alias", &added, 4);
    visit("edited.test");
    site["details"] = json!({"mark":"remark only"});
    list = save(&list, &site);
    let marked = check("remark", &edited, 4);
    assert_eq!(list["items"][0]["details"]["mark"], "remark only");
    let again = save(&list, &site);
    let repeated = check("save unchanged", &marked, 4);
    assert!(
        app.request(
            "hosts.ext.removeSite",
            &json!({"revision":"stale","id":again["items"][0]["id"]}).to_string()
        )
        .is_err()
    );
    assert_eq!(statuses(), repeated);
    let retried = call(&app, "hosts.ext.applySites", json!({}));
    assert!(retried["applyError"].is_null(), "{retried}");
    assert_eq!(
        statuses()[1..],
        repeated[1..],
        "retry restarted unchanged owners"
    );
    call(&app, "frankenphp.stop", json!({}));
    let subset = statuses();
    list = remove(&again);
    let empty = check("remove", &subset, 3);
    assert_eq!(list["items"], json!([]));
    assert!(TcpListener::bind(("127.0.0.1", ports[4])).is_ok());
    for child in ["api", "docs"] {
        fs::create_dir(web.join(child)).unwrap();
        fs::write(web.join(child).join("index.html"), "restarted site").unwrap();
    }
    let parked = call(
        &app,
        "hosts.ext.saveSite",
        json!({"revision":list["revision"],"site":site,"park":true}),
    );
    assert!(parked["applyError"].is_null(), "{parked}");
    assert_eq!(parked["items"].as_array().unwrap().len(), 3);
    check("park three sites", &empty, 3);
    visit("api.restart.test");
    visit("docs.edited.test");
    drop(app);
    for port in &ports[..5] {
        assert!(
            TcpListener::bind(("127.0.0.1", *port)).is_ok(),
            "{port} still bound"
        );
    }
}

#[test]
#[ignore = "requires the four web engines and OpenSSL on macOS"]
fn complete_documents_drive_four_owners_and_both_proxy_schemes() {
    let sandbox = tempfile::tempdir().unwrap();
    let base = sandbox.path().canonicalize().unwrap();
    let data = base.join("data with spaces");
    let web = base.join("site with spaces");
    fs::create_dir(&web).unwrap();
    fs::write(web.join("index.html"), "initial").unwrap();
    fs::write(web.join("apache.html"), "apache").unwrap();
    let cert = base.join("site cert.pem");
    let key = base.join("site key.pem");
    let issue = Command::new(exe("FLYENV_TEST_OPENSSL"))
        .args([
            "req",
            "-x509",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-days",
            "1",
            "-subj",
            "/CN=full.test",
            "-addext",
            "subjectAltName=DNS:full.test,DNS:alias.test,DNS:edited.test",
            "-out",
        ])
        .arg(&cert)
        .arg("-keyout")
        .arg(&key)
        .output()
        .unwrap();
    assert!(issue.status.success());
    let app = AppContext::open(data.clone()).unwrap();
    let (ports, engines) = configure_servers(&app);
    let server = |app: &AppContext, action: &str| {
        for (engine, bin) in &engines {
            let response = call(app, &format!("{engine}.{action}"), json!({"bin":bin}));
            assert_eq!(response["state"], "running", "{engine}: {response}");
        }
    };
    let first = Upstream::serve("first");
    let second = Upstream::serve("second");
    let save = |list: &Value, name: &str, proxy: Option<&Upstream>| {
        let rules = proxy
            .into_iter()
            .map(|up| json!({"path":"/api","url":up.url}))
            .collect::<Vec<_>>();
        let result = call(
            &app,
            "hosts.ext.saveSite",
            json!({
                "revision":list["revision"], "id":list["items"][0]["id"],
                "site":{"name":name,"alias":"alias.test","root":web,"phpBin":null,"reverseProxy":rules,
                    "httpPort":ports[4],"httpsPort":ports[5],"apachePort":ports[6],"apacheHttpsPort":ports[7],
                    "caddyPort":ports[8],"caddyHttpsPort":ports[9],"frankenphpPort":ports[10],"frankenphpHttpsPort":ports[11],
                    "useSsl":true,"autoSsl":false,"cert":cert,"key":key}
            }),
        );
        assert!(result["applyError"].is_null(), "{}", result["applyError"]);
        result
    };
    let origin = |port, secure: bool| Origin {
        name: "alias.test",
        port,
        cert: secure.then_some(cert.as_path()),
    };
    let initial = call(&app, "hosts.ext.sites", json!({}));
    let created = save(&initial, "full.test", Some(&first));
    server(&app, "startVersion");
    let site_ports = ports[4..12].as_chunks::<2>().0;
    let registered = || {
        site_ports
            .iter()
            .flat_map(|&[http, https]| [origin(http, false), origin(https, true)])
    };
    let caddy_family = || registered().skip(4);
    for at in registered() {
        ready(at, "/", "initial");
    }
    let proxy_check = |value: Option<&str>| {
        for at in caddy_family() {
            if let Some(value) = value {
                ready(at, "/api", value);
            } else {
                assert_eq!(at.http_status("/api"), "404", "port {}", at.port);
            }
        }
    };
    proxy_check(Some("first"));
    let id = created["items"][0]["id"].as_str().unwrap();
    // Reproduce the old editor's missing second managed block and prove that
    // the next ordinary edit restores HTTPS without changing the upstream.
    for (engine, i) in [("caddy", 8), ("frankenphp", 10)] {
        let target = json!({"engine":engine,"site":{"id":id,"revision":created["revision"]}});
        let file = call(&app, "hosts.ext.readSiteVhost", target.clone());
        let mut old = file["file"]["text"].as_str().unwrap().to_owned();
        let end = "#PWS-REVERSE-PROXY-END#";
        old.replace_range(
            old.rfind("#PWS-REVERSE-PROXY-BEGIN#").unwrap()..old.rfind(end).unwrap() + end.len(),
            "",
        );
        let applied = edit(&app, &target, &file["file"], &old);
        assert!(applied["applyError"].is_null(), "{applied}");
        ready(origin(ports[i], false), "/api", "first");
        assert_eq!(origin(ports[i + 1], true).http_status("/api"), "404");
    }
    let renamed = save(&created, "edited.test", Some(&first));
    proxy_check(Some("first"));
    let first_count = first.requests.load(Ordering::SeqCst);
    assert!(first_count >= 8);
    let changed = save(&renamed, "edited.test", Some(&second));
    proxy_check(Some("second"));
    let repeated = save(&changed, "edited.test", Some(&second));
    proxy_check(Some("second"));
    let second_count = second.requests.load(Ordering::SeqCst);
    assert!(second_count >= 8);
    let cleared = save(&repeated, "edited.test", None);
    proxy_check(None);
    assert_eq!(first.requests.load(Ordering::SeqCst), first_count);
    assert_eq!(second.requests.load(Ordering::SeqCst), second_count);
    for at in caddy_family() {
        ready(at, "/", "initial");
    }
    println!(
        "Caddy and FrankenPHP served both proxy schemes. Request counts stayed at {first_count} after switching and {second_count} after clearing."
    );
    for (i, (engine, _)) in engines.iter().enumerate() {
        let target = json!({"engine":engine,"site":{"id":id,"revision":cleared["revision"]}});
        let opened = call(&app, "hosts.ext.readSiteVhost", target.clone());
        let file = &opened["file"];
        assert_eq!(
            file["path"],
            json!(data.join(format!("hosts/vhost/{engine}/{id}.conf")))
        );
        let original = file["text"].as_str().unwrap();
        let http = ports[4 + 2 * i];
        let moved = ports[12 + i];
        if *engine == "nginx" {
            let proxy = original.replace(
                "#REWRITE-END",
                &format!(
                    "#REWRITE-END\n    location ^~ /{{ proxy_pass {}; }}",
                    first.url
                ),
            );
            let result = edit(&app, &target, file, &proxy);
            assert!(result["applyError"].is_null(), "{result}");
            ready(origin(http, false), "/", "first");
            ready(origin(ports[5], true), "/", "first");
            let restored = edit(&app, &target, &result["file"], original);
            assert!(restored["applyError"].is_null(), "{restored}");
            ready(origin(http, false), "/", "initial");
        }
        let fresh = call(&app, "hosts.ext.readSiteVhost", target.clone());
        let file = &fresh["file"];
        assert_eq!(file["text"], original);
        let text = match *engine {
            "nginx" => original.replace(
                &format!("listen {http};"),
                &format!(
                    "listen 127.0.0.1:{moved};\n    location = /hand {{ return 200 \"nginx\"; }}"
                ),
            ),
            "apache" => original
                .replace(&format!("*:{http}>"), &format!("*:{moved}>"))
                .replace(
                    "    ServerAdmin",
                    &format!(
                        "    Alias /hand \"{}\"\n    ServerAdmin",
                        web.join("apache.html").display()
                    ),
                ),
            _ => original
                .replace(&format!(":{http}"), &format!(":{moved}"))
                .replace(
                    "    encode",
                    &format!("    respond /hand \"{engine}\"\n    encode"),
                ),
        };
        let applied = edit(&app, &target, file, &text);
        assert!(
            applied["applyError"].is_null(),
            "{engine}: {}",
            applied["applyError"]
        );
        ready(origin(moved, false), "/hand", engine);
        ready(origin(ports[5 + 2 * i], true), "/hand", engine);
        let bad = edit(
            &app,
            &target,
            &applied["file"],
            &format!("incorrect_{engine}_directive\n{text}"),
        );
        let message = bad["applyError"]
            .as_str()
            .expect("the running engine rejected the saved source");
        assert!(!message.is_empty(), "{engine}");
        let fixed = edit(&app, &target, &bad["file"], &text);
        assert!(
            fixed["applyError"].is_null(),
            "{engine}: {}",
            fixed["applyError"]
        );
        ready(origin(moved, false), "/hand", engine);
        println!(
            "{engine} applied the new listener and custom response, then recovered from an invalid saved directive"
        );
    }
    app.shutdown().unwrap();
    drop(app);
    let reopened = AppContext::open(data).unwrap();
    for (engine, bin) in &engines {
        call(
            &reopened,
            &format!("{engine}.scan"),
            json!({"dirs":[bin.parent().unwrap()]}),
        );
    }
    server(&reopened, "startVersion");
    for (i, (engine, _)) in engines.iter().enumerate() {
        for at in [origin(ports[12 + i], false), origin(ports[5 + 2 * i], true)] {
            if matches!(*engine, "caddy" | "frankenphp") {
                assert_eq!(at.http_status("/api"), "404", "port {}", at.port);
            }
            ready(at, "/hand", engine);
        }
    }
    reopened.shutdown().unwrap();
}
