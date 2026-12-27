#![cfg(unix)]
#[path = "support/caddy.rs"]
mod caddy_fixture;
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    net::TcpListener,
    path::{Path, PathBuf},
    process::Command,
};

fn call(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|error| panic!("{route}: {error}")),
    )
    .unwrap()
}
// Keep the extra, non-site listener explicit on macOS.
fn with_base_listener(text: &str, port: u16) -> String {
    if cfg!(target_os = "macos") {
        assert!(!text.contains("127.0.0.1:18088"));
        text.replacen(
            "http {",
            &format!("http {{\n    server {{ listen 127.0.0.1:{port}; return 200 \"ok\"; }}"),
            1,
        )
    } else {
        text.replace("127.0.0.1:18088", &format!("127.0.0.1:{port}"))
    }
}

fn port() -> u16 {
    TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}
struct Origin<'a> {
    name: &'a str,
    port: u16,
    cert: Option<&'a Path>,
}
impl Origin<'_> {
    fn command(&self, path: &str) -> Command {
        let mut command = Command::new("/usr/bin/curl");
        command
            .args(["-q", "--noproxy", "*", "--max-time", "5", "--resolve"])
            .arg(format!("{}:{}:127.0.0.1", self.name, self.port));
        if let Some(cert) = self.cert {
            command.arg("--cacert").arg(cert);
        }
        let scheme = if self.cert.is_some() { "https" } else { "http" };
        command.arg(format!("{scheme}://{}:{}{path}", self.name, self.port));
        command
    }
    fn fetch(&self, path: &str) -> std::process::Output {
        self.command(path).arg("-fsS").output().unwrap()
    }
    fn http_status(&self, path: &str) -> String {
        let out = self
            .command(path)
            .args(["-sS", "-o", "/dev/null", "-w", "%{http_code}"])
            .output()
            .unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap()
    }
    fn request(&self, path: &str) -> String {
        let output = self.fetch(path);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }
}

#[test]
#[ignore = "requires FLYENV_TEST_NGINX, FLYENV_TEST_FPM, FLYENV_TEST_OPENSSL"]
fn native_sites_stage_static_tls_and_active_php_by_id_and_keep_other_sites_on_conflict() {
    let work = tempfile::tempdir().unwrap();
    let root = work.path().canonicalize().unwrap();
    let data = root.join("data");
    let project = root.join("project with spaces");
    fs::create_dir(&project).unwrap();
    fs::write(project.join("index.html"), b"shared private root").unwrap();
    fs::write(
        project.join("info.php"),
        br#"<?php echo PHP_VERSION . ':' . PHP_SAPI . ':' . $_GET["q"];"#,
    )
    .unwrap();
    let cert = root.join("cert.pem");
    let key = root.join("key.pem");
    let openssl = env::var_os("FLYENV_TEST_OPENSSL").unwrap();
    assert!(
        Command::new(openssl)
            .args([
                "req",
                "-x509",
                "-newkey",
                "rsa:2048",
                "-nodes",
                "-days",
                "1",
                "-subj",
                "/CN=alpha.test",
                "-addext",
                "subjectAltName=DNS:alpha.test,DNS:renamed.test,DNS:alias.test",
                "-keyout"
            ])
            .arg(&key)
            .arg("-out")
            .arg(&cert)
            .output()
            .unwrap()
            .status
            .success()
    );
    let bin = |name| {
        PathBuf::from(env::var_os(name).unwrap())
            .canonicalize()
            .unwrap()
    };
    let nginx = bin("FLYENV_TEST_NGINX");
    let fpm = bin("FLYENV_TEST_FPM");
    let app = AppContext::open(data.clone()).unwrap();
    for (owner, bin) in [("php", &fpm), ("nginx", &nginx)] {
        let rows = call(
            &app,
            &format!("{owner}.scan"),
            json!({"dirs":[bin.parent().unwrap()]}),
        );
        assert!(
            rows.as_array()
                .unwrap()
                .iter()
                .any(|row| row["bin"] == json!(bin))
        );
    }
    let php = call(&app, "php.startVersion", json!({"bin":fpm}));
    assert_eq!(php["state"], "running");
    let p = [port(), port(), port(), port()];
    let unique = p.into_iter().collect::<std::collections::BTreeSet<_>>();
    assert_eq!(unique.len(), p.len());
    let save = |revision: &Value, id: Option<&str>, name, http, tls, php: Option<&Path>| {
        call(
            &app,
            "hosts.ext.saveSite",
            json!({"revision":revision,"id":id,"site":{
                "name":name,"alias":if name=="renamed.test" {"alias.test"} else {""},"root":project,
                "httpPort":http,"httpsPort":p[1],"useSsl":tls,"cert":cert,"key":key,"phpBin":php
            }}),
        )
    };
    let list = call(&app, "hosts.ext.sites", json!({}));
    let original = call(&app, "nginx.configRead", json!({}));
    let nginx_path = PathBuf::from(original["path"].as_str().unwrap());
    let include = nginx_path.with_file_name("flyenv-sites.conf");
    let factory = fs::read(&nginx_path).unwrap();
    let bom = [b"\xef\xbb\xbf".as_slice(), &factory].concat();
    fs::write(&nginx_path, &bom).unwrap();
    let alpha = save(&list["revision"], None, "alpha.test", p[0], true, None);
    assert!(
        alpha["applyError"]
            .as_str()
            .unwrap()
            .contains("inside the http block")
    );
    assert_eq!(fs::read(&nginx_path).unwrap(), bom);
    assert!(!include.exists());
    fs::write(&nginx_path, &factory).unwrap();
    let prepared = call(&app, "hosts.ext.applySites", json!({}));
    assert!(
        prepared["applyError"].is_null(),
        "{}",
        prepared["applyError"]
    );
    assert_eq!(prepared["staged"], true);
    let alpha_id = alpha["items"][0]["id"].as_str().unwrap();
    let config = call(&app, "nginx.configRead", json!({}));
    let text = config["text"].as_str().unwrap();
    assert!(text.contains("include flyenv-sites.conf;"));
    call(
        &app,
        "nginx.configSave",
        json!({"revision":config["revision"],"text":with_base_listener(text, p[3])}),
    );
    let initial = call(&app, "nginx.startVersion", json!({"bin":nginx}));
    assert_eq!(initial["state"], "running");
    assert_eq!(
        Origin {
            name: "alpha.test",
            port: p[0],
            cert: None
        }
        .request("/"),
        "shared private root"
    );
    assert_eq!(
        Origin {
            name: "alpha.test",
            port: p[1],
            cert: Some(&cert)
        }
        .request("/"),
        "shared private root"
    );
    let second = save(
        &alpha["revision"],
        None,
        "alpha.test",
        p[2],
        false,
        Some(&fpm),
    );
    assert!(second["applyError"].is_null(), "{}", second["applyError"]);
    assert!(
        Origin {
            name: "alpha.test",
            port: p[2],
            cert: None
        }
        .request("/info.php?q=actual")
        .contains(":fpm-fcgi:actual")
    );
    let renamed = save(
        &second["revision"],
        Some(alpha_id),
        "renamed.test",
        p[0],
        true,
        None,
    );
    assert!(renamed["applyError"].is_null());
    let mixed = json!({"revision":renamed["revision"],"site":{
        "name":"mixed.test","alias":"","root":project,"httpPort":p[3],
        "httpsPort":p[0],"useSsl":true,"cert":cert,"key":key,"phpBin":null
    }});
    assert_eq!(
        app.request("hosts.ext.saveSite", &mixed.to_string())
            .unwrap_err()
            .code,
        "conflict"
    );
    assert!(
        renamed["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|site| site["id"] == alpha_id && site["name"] == "renamed.test")
    );
    assert_eq!(
        Origin {
            name: "alias.test",
            port: p[1],
            cert: Some(&cert)
        }
        .request("/"),
        "shared private root"
    );

    let shared_listener = save(
        &renamed["revision"],
        None,
        "shared-port.test",
        p[3],
        false,
        None,
    );
    assert!(
        shared_listener["applyError"].is_null(),
        "{}",
        shared_listener["applyError"]
    );
    assert_eq!(
        Origin {
            name: "shared-port.test",
            port: p[3],
            cert: None
        }
        .request("/"),
        "shared private root"
    );
    let reused = shared_listener["items"][0]["id"].as_str().unwrap();
    let renamed = call(
        &app,
        "hosts.ext.removeSite",
        json!({"revision":shared_listener["revision"],"id":reused}),
    );
    let held = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let pid = call(&app, "nginx.status", json!({}))["pid"].clone();
    let blocked = save(
        &renamed["revision"],
        None,
        "blocked.test",
        held.local_addr().unwrap().port(),
        false,
        None,
    );
    assert!(
        blocked["applyError"]
            .as_str()
            .unwrap()
            .contains("Site port")
    );
    assert_eq!(call(&app, "nginx.status", json!({}))["pid"], pid);
    assert_eq!(
        Origin {
            name: "alias.test",
            port: p[1],
            cert: Some(&cert)
        }
        .request("/"),
        "shared private root"
    );
    let blocked_id = blocked["items"][0]["id"].as_str().unwrap();
    let remaining = call(
        &app,
        "hosts.ext.removeSite",
        json!({"revision":blocked["revision"],"id":blocked_id}),
    );
    let removed = call(
        &app,
        "hosts.ext.removeSite",
        json!({"revision":remaining["revision"],"id":alpha_id}),
    );
    assert!(removed["applyError"].is_null());
    assert!(std::net::TcpStream::connect(("127.0.0.1", p[0])).is_err());
    assert!(
        Origin {
            name: "alpha.test",
            port: p[2],
            cert: None
        }
        .request("/info.php?q=actual")
        .contains(":fpm-fcgi:actual")
    );
    assert!(cert.is_file() && key.is_file() && project.join("index.html").is_file());
    call(&app, "nginx.stopVersion", json!({"bin":nginx}));
    call(
        &app,
        "nginxPreferences.save",
        json!({"selected":nginx,"dirs":[],"notes":{}}),
    );
    let bad = root.join("bad.pem");
    fs::write(&bad, b"not a certificate").unwrap();
    let invalid = call(
        &app,
        "hosts.ext.saveSite",
        json!({"revision":removed["revision"],"site":{
            "name":"invalid.test","alias":"","root":project,"httpPort":p[0],
            "httpsPort":p[1],"useSsl":true,"cert":bad,"key":key,"phpBin":null
        }}),
    );
    assert!(
        invalid["applyError"]
            .as_str()
            .unwrap()
            .contains("cannot load certificate")
    );
    let invalid_id = invalid["items"][0]["id"].as_str().unwrap();
    let removed = call(
        &app,
        "hosts.ext.removeSite",
        json!({"revision":invalid["revision"],"id":invalid_id}),
    );
    assert_eq!(removed["items"].as_array().unwrap().len(), 1);
    let sibling = include.with_file_name("leave-this.conf");
    fs::rename(&include, &sibling).unwrap();
    let sibling_bytes = fs::read(&sibling).unwrap();
    std::os::unix::fs::symlink(&sibling, &include).unwrap();
    assert!(
        call(&app, "hosts.ext.applySites", json!({}))["applyError"]
            .as_str()
            .unwrap()
            .contains("assigned file")
    );
    assert_eq!(fs::read(&sibling).unwrap(), sibling_bytes);
    fs::remove_file(&include).unwrap();
    fs::rename(&sibling, &include).unwrap();
    // A user who later removes the include from the main file keeps that decision.
    fs::write(&nginx_path, &factory).unwrap();
    assert!(
        call(&app, "hosts.ext.applySites", json!({}))["applyError"]
            .as_str()
            .unwrap()
            .contains("inside the http block")
    );
    assert_eq!(fs::read(&nginx_path).unwrap(), factory);
    call(&app, "application.shutdown", json!({}));
    drop(app);
    let reopened = AppContext::open(data).unwrap();
    assert_eq!(
        call(&reopened, "hosts.ext.sites", json!({}))["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
#[ignore = "requires real Apache, Nginx, two PHP-FPM installations and OpenSSL"]
fn apache_and_nginx_named_sites_share_roots_with_owned_tls_and_fastcgi() {
    let work = tempfile::tempdir().unwrap();
    let root = work.path().canonicalize().unwrap();
    let data = root.join("data");
    let web = root.join("shared site root");
    fs::create_dir(&web).unwrap();
    fs::write(web.join("index.html"), "two web owners").unwrap();
    fs::write(
        web.join("version.php"),
        r#"<?php echo PHP_VERSION . ':' . PHP_SAPI . ':' . $_GET['site'];"#,
    )
    .unwrap();
    let exe = |name| {
        PathBuf::from(env::var_os(name).unwrap())
            .canonicalize()
            .unwrap()
    };
    let apache = exe("FLYENV_TEST_HTTPD");
    let nginx = exe("FLYENV_TEST_NGINX");
    let a = exe("FLYENV_TEST_FPM");
    let b = exe("FLYENV_TEST_FPM_2");
    let cert = root.join("identity.pem");
    let key = root.join("identity.key");
    let openssl = exe("FLYENV_TEST_OPENSSL");
    let issue = |cert: &Path, key: &Path| {
        assert!(
            Command::new(&openssl)
                .args([
                    "req",
                    "-x509",
                    "-newkey",
                    "rsa:2048",
                    "-nodes",
                    "-days",
                    "1",
                    "-subj",
                    "/CN=alpha.test",
                    "-addext",
                    "subjectAltName=DNS:alpha.test,DNS:beta.test,DNS:alias.test,DNS:renamed.test",
                    "-keyout"
                ])
                .arg(key)
                .arg("-out")
                .arg(cert)
                .output()
                .unwrap()
                .status
                .success()
        )
    };
    issue(&cert, &key);
    let beta_cert = root.join("beta.pem");
    let beta_key = root.join("beta.key");
    issue(&beta_cert, &beta_key);
    let app = AppContext::open(data.clone()).unwrap();
    for (owner, bin) in [
        ("php", &a),
        ("php", &b),
        ("nginx", &nginx),
        ("apache", &apache),
    ] {
        let dirs = if owner == "php" {
            vec![a.parent().unwrap(), b.parent().unwrap()]
        } else {
            vec![bin.parent().unwrap()]
        };
        let rows = call(&app, &format!("{owner}.scan"), json!({"dirs":dirs}));
        assert!(
            rows.as_array()
                .unwrap()
                .iter()
                .any(|row| row["bin"] == json!(bin))
        );
    }
    for bin in [&a, &b] {
        assert_eq!(
            call(&app, "php.startVersion", json!({"bin":bin}))["state"],
            "running"
        );
    }
    call(
        &app,
        "apachePreferences.save",
        json!({"selected":apache,"dirs":[],"notes":{}}),
    );
    let ports: Vec<_> = (0..6).map(|_| port()).collect();
    assert_eq!(
        ports
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        6
    );
    call(&app, "apache.start", json!({"bin":apache}));
    call(&app, "apache.stop", json!({}));
    let cfg = call(&app, "apache.configRead", json!({}));
    call(
        &app,
        "apache.configSave",
        json!({"revision":cfg["revision"],"text":format!("Listen 127.0.0.1:{}\nLogLevel info\n",ports[0])}),
    );
    let payload = |name: &str, fpm: &Path| json!({"name":name,"alias":if name=="alpha.test"{"alias.test"}else{""},"root":web,"httpPort":ports[2],"httpsPort":ports[3],"apachePort":ports[4],"apacheHttpsPort":ports[5],"useSsl":true,"cert":if name == "beta.test" { &beta_cert } else { &cert },"key":if name == "beta.test" { &beta_key } else { &key },"phpBin":fpm});
    let save = |revision: &Value, id: Option<&str>, site: Value| {
        call(
            &app,
            "hosts.ext.saveSite",
            json!({"revision":revision,"id":id,"site":site}),
        )
    };
    let initial = call(&app, "hosts.ext.sites", json!({}));
    let alpha = save(&initial["revision"], None, payload("alpha.test", &a));
    assert!(alpha["applyError"].is_null(), "{}", alpha["applyError"]);
    let cfg = call(&app, "nginx.configRead", json!({}));
    call(
        &app,
        "nginx.configSave",
        json!({"revision":cfg["revision"],"text":with_base_listener(cfg["text"].as_str().unwrap(), ports[1])}),
    );
    let alpha_id = alpha["items"][0]["id"].as_str().unwrap().to_owned();
    let beta = save(&alpha["revision"], None, payload("beta.test", &b));
    assert!(beta["applyError"].is_null(), "{}", beta["applyError"]);
    for (engine, bin) in [("nginx", &nginx), ("apache", &apache)] {
        assert_eq!(
            call(&app, &format!("{engine}.startVersion"), json!({"bin":bin}))["state"],
            "running"
        );
    }
    let request = |name, http, tls: bool, path| {
        Origin {
            name,
            port: http,
            cert: tls.then_some(if name == "beta.test" {
                beta_cert.as_path()
            } else {
                cert.as_path()
            }),
        }
        .request(path)
    };
    for (http, tls) in [(ports[2], ports[3]), (ports[4], ports[5])] {
        assert_eq!(request("alpha.test", http, false, "/"), "two web owners");
        assert_eq!(request("alias.test", tls, true, "/"), "two web owners");
        let alpha = request("alpha.test", tls, true, "/version.php?site=a");
        let beta = request("beta.test", http, false, "/version.php?site=b");
        assert!(alpha.ends_with(":fpm-fcgi:a"), "{alpha}");
        assert!(beta.ends_with(":fpm-fcgi:b"), "{beta}");
        assert_ne!(alpha.split(':').next(), beta.split(':').next());
        let minor = alpha.split('.').take(2).collect::<String>();
        for (kind, include) in [
            ("nginx", format!("include enable-php-{minor}.conf;")),
            ("apache", format!("phpwebstudy-php-cgi-{minor}.sock")),
            ("caddy", format!("import enable-php-select {minor}")),
        ] {
            let file = data.join(format!("hosts/vhost/{kind}/{alpha_id}.conf"));
            assert!(
                fs::read_to_string(&file).unwrap().contains(&include),
                "{} missing {include}",
                file.display()
            );
        }
    }
    for number in [ports[3], ports[5]] {
        assert_eq!(request("beta.test", number, true, "/"), "two web owners");
        assert_eq!(
            Origin {
                name: "beta.test",
                port: number,
                cert: Some(&cert)
            }
            .fetch("/")
            .status
            .code(),
            Some(60)
        );
    }
    call(&app, "php.stopVersion", json!({"bin":a}));
    for (number, status) in [(ports[2], "502"), (ports[4], "503")] {
        let alpha = Origin {
            name: "alpha.test",
            port: number,
            cert: None,
        };
        assert_eq!(alpha.http_status("/version.php?site=stopped"), status);
        assert_eq!(alpha.request("/"), "two web owners");
        assert!(
            request("beta.test", number, false, "/version.php?site=independent")
                .ends_with(":fpm-fcgi:independent")
        );
    }
    call(&app, "php.startVersion", json!({"bin":a}));
    assert!(
        request("alias.test", ports[5], true, "/version.php?site=restarted")
            .ends_with(":fpm-fcgi:restarted")
    );
    use std::os::unix::fs::PermissionsExt;
    let active_runtime = fs::read_dir(data.join("apache/runtime"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let private_key = active_runtime.join(format!("tls-{alpha_id}.key"));
    assert_eq!(
        private_key.metadata().unwrap().permissions().mode() & 0o777,
        0o600
    );
    let unrelated_key = root.join("unrelated.key");
    issue(&root.join("unrelated.pem"), &unrelated_key);
    let before_apache = call(&app, "apache.status", json!({}));
    let mut mismatch = payload("alpha.test", &a);
    mismatch["key"] = json!(unrelated_key);
    let rejected = save(&beta["revision"], Some(&alpha_id), mismatch);
    assert!(
        rejected["applyError"]
            .as_str()
            .unwrap()
            .contains("Apache: The Apache site certificate and key do not match")
    );
    assert_eq!(
        before_apache["pid"],
        call(&app, "apache.status", json!({}))["pid"]
    );
    assert_eq!(request("alpha.test", ports[5], true, "/"), "two web owners");
    let fixed = save(
        &rejected["revision"],
        Some(&alpha_id),
        payload("alpha.test", &a),
    );
    assert!(fixed["applyError"].is_null(), "{}", fixed["applyError"]);
    let old_cert = root.join("old-trust.pem");
    fs::copy(&cert, &old_cert).unwrap();
    fs::rename(root.join("unrelated.pem"), &cert).unwrap();
    fs::rename(&unrelated_key, &key).unwrap();
    let prior = call(&app, "apache.status", json!({}));
    let rotated = call(&app, "hosts.ext.applySites", json!({}));
    assert!(rotated["applyError"].is_null(), "{}", rotated["applyError"]);
    assert_ne!(prior["pid"], call(&app, "apache.status", json!({}))["pid"]);
    for number in [ports[3], ports[5]] {
        assert_eq!(request("alpha.test", number, true, "/"), "two web owners");
        assert_eq!(
            Origin {
                name: "alpha.test",
                port: number,
                cert: Some(&old_cert)
            }
            .fetch("/")
            .status
            .code(),
            Some(60)
        );
    }
    let per_site_log = data
        .join("apache/common/logs")
        .join(format!("{alpha_id}-access_log"));
    assert!(
        fs::read_to_string(&per_site_log)
            .unwrap()
            .contains("version.php?site=a")
    );
    let old_apache = call(&app, "apache.status", json!({}));
    let occupied = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let mut collision = payload("alpha.test", &a);
    collision["apachePort"] = json!(occupied.local_addr().unwrap().port());
    let blocked = save(&fixed["revision"], Some(&alpha_id), collision);
    assert!(blocked["applyError"].as_str().unwrap().contains("Apache:"));
    assert_eq!(
        old_apache["pid"],
        call(&app, "apache.status", json!({}))["pid"]
    );
    assert_eq!(request("beta.test", ports[4], false, "/"), "two web owners");
    assert_eq!(request("beta.test", ports[2], false, "/"), "two web owners");
    let restored = save(
        &blocked["revision"],
        Some(&alpha_id),
        payload("renamed.test", &a),
    );
    assert!(
        restored["applyError"].is_null(),
        "{}",
        restored["applyError"]
    );
    assert_eq!(
        request("renamed.test", ports[5], true, "/"),
        "two web owners"
    );
    let owner = call(&app, "apache.status", json!({}))["pid"].clone();
    let rejected = app.request(
        "hosts.ext.removeSite",
        &json!({"revision":"stale","id":alpha_id}).to_string(),
    );
    assert!(rejected.is_err() && per_site_log.is_file());
    let originals = fs::read(&beta_key).unwrap();
    fs::copy(&key, &beta_key).unwrap();
    let removed_with_error = call(
        &app,
        "hosts.ext.removeSite",
        json!({"revision":restored["revision"],"id":alpha_id}),
    );
    assert!(
        removed_with_error["applyError"]
            .as_str()
            .unwrap()
            .contains("Apache:")
    );
    assert_eq!(removed_with_error["items"].as_array().unwrap().len(), 1);
    assert_eq!(call(&app, "apache.status", json!({}))["pid"], owner);
    assert_eq!(
        request("renamed.test", ports[5], true, "/"),
        "two web owners"
    );
    let log_dir = data.join("apache/common/logs");
    for suffix in ["access_log", "error_log"] {
        assert!(log_dir.join(format!("{alpha_id}-{suffix}")).is_file());
    }
    assert!(
        call(&app, "hosts.ext.sites", json!({}))["applyError"]
            .as_str()
            .unwrap()
            .contains("pending")
    );
    fs::write(&beta_key, originals).unwrap();
    let removed = call(&app, "hosts.ext.applySites", json!({}));
    assert!(removed["applyError"].is_null(), "{}", removed["applyError"]);
    assert_eq!(removed["items"].as_array().unwrap().len(), 1);
    for tls in [ports[3], ports[5]] {
        assert!(
            request("beta.test", tls, true, "/version.php?site=kept").ends_with(":fpm-fcgi:kept")
        );
    }
    let beta_id = removed["items"][0]["id"].as_str().unwrap();
    let removed_logs = ["access_log", "error_log"]
        .map(|suffix| log_dir.join(format!("{alpha_id}-{suffix}")).exists());
    assert_eq!(
        removed_logs,
        [false, false],
        "removed site still has managed Apache access/error logs"
    );
    for suffix in ["access_log", "error_log"] {
        assert!(log_dir.join(format!("{beta_id}-{suffix}")).is_file());
    }
    let mut legacy = payload("beta.test", &b);
    let obj = legacy.as_object_mut().unwrap();
    obj.remove("apachePort");
    obj.remove("apacheHttpsPort");
    obj.insert("phpBin".to_string(), Value::Null);
    let static_site = save(&removed["revision"], Some(beta_id), legacy);
    assert!(
        static_site["applyError"].is_null(),
        "{}",
        static_site["applyError"]
    );
    assert_eq!(static_site["items"][0]["apachePort"], ports[4]);
    assert_eq!(
        Origin {
            name: "beta.test",
            port: ports[4],
            cert: None
        }
        .http_status("/version.php"),
        "403"
    );
    assert!(key.is_file() && cert.is_file() && web.join("version.php").is_file());
    eprintln!(
        "Apache and Nginx both served independent verified TLS and two PHP-FPM versions; listeners {ports:?}"
    );
    app.shutdown().unwrap();
    assert!(
        ports
            .iter()
            .all(|p| std::net::TcpStream::connect(("127.0.0.1", *p)).is_err())
    );
    drop(app);
    let access = log_dir.join(format!("{beta_id}-access_log"));
    let errors = log_dir.join(format!("{beta_id}-error_log"));
    let backup = log_dir.join("saved-error-log");
    let note = log_dir.join("unrelated.txt");
    fs::write(&note, "keep").unwrap();
    fs::rename(&errors, &backup).unwrap();
    fs::create_dir(&errors).unwrap();
    {
        let reopened = AppContext::open(data.clone()).unwrap();
        let failed = call(
            &reopened,
            "hosts.ext.removeSite",
            json!({
                "revision":static_site["revision"], "id":beta_id,
            }),
        );
        assert!(failed["items"].as_array().unwrap().is_empty());
        assert!(failed["applyError"].as_str().unwrap().contains("Apache:"));
        assert!(access.is_file() && errors.is_dir());
        reopened.shutdown().unwrap();
    }
    let reopened = AppContext::open(data).unwrap();
    let list = call(&reopened, "hosts.ext.sites", json!({}));
    assert!(list["items"].as_array().unwrap().is_empty());
    assert!(list["applyError"].as_str().unwrap().contains("pending"));
    fs::remove_dir(&errors).unwrap();
    fs::rename(&backup, &errors).unwrap();
    let retried = call(&reopened, "hosts.ext.applySites", json!({}));
    assert!(retried["applyError"].is_null(), "{}", retried["applyError"]);
    assert!(!access.exists() && !errors.exists());
    assert_eq!(fs::read_to_string(note).unwrap(), "keep");
    assert!(cert.is_file() && key.is_file() && web.join("version.php").is_file());
    reopened.shutdown().unwrap();
}

#[test]
#[ignore = "requires FLYENV_TEST_CADDY_BINS, FLYENV_TEST_FRANKENPHP_BINS and FLYENV_TEST_SITE_FPM_BINS"]
fn caddy_and_frankenphp_serve_their_registered_sites_and_retain_the_other_owner() {
    use std::io::{Read, Write};
    use std::time::Duration;

    let paths = |name| -> Vec<PathBuf> {
        env::split_paths(&env::var_os(name).unwrap())
            .map(|bin| bin.canonicalize().unwrap())
            .collect()
    };
    let caddy_bins = paths("FLYENV_TEST_CADDY_BINS");
    let franken_bins = paths("FLYENV_TEST_FRANKENPHP_BINS");
    let fpm_bins = paths("FLYENV_TEST_SITE_FPM_BINS");
    assert_eq!(
        (caddy_bins.len(), franken_bins.len(), fpm_bins.len()),
        (2, 2, 2)
    );
    for ((caddy, franken), fpm) in caddy_bins.into_iter().zip(franken_bins).zip(fpm_bins) {
        let work = tempfile::tempdir().unwrap();
        let root = work.path().canonicalize().unwrap();
        let data = root.join("data");
        let doc = root.join("same document root");
        fs::create_dir(&doc).unwrap();
        fs::write(doc.join("index.html"), "owned static response").unwrap();
        fs::write(
            doc.join("ready.php"),
            "<?php echo PHP_SAPI . ':' . $_GET['q'];",
        )
        .unwrap();
        let occupied = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let occupied_port = occupied.local_addr().unwrap().port();
        let upstream = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        upstream.set_nonblocking(true).unwrap();
        let upstream_url = format!("http://{}", upstream.local_addr().unwrap());
        let proxy = std::thread::spawn(move || {
            let deadline = std::time::Instant::now() + Duration::from_secs(20);
            let mut found = 0;
            while found < 2 && std::time::Instant::now() < deadline {
                match upstream.accept() {
                    Ok((mut stream, _)) => {
                        stream.set_nonblocking(false).unwrap();
                        stream
                            .set_read_timeout(Some(Duration::from_secs(2)))
                            .unwrap();
                        let mut bytes = [0; 4096];
                        let amount = stream.read(&mut bytes).unwrap();
                        let request = std::str::from_utf8(&bytes[..amount]).unwrap();
                        assert!(request.starts_with("GET /backend?keep=1 "));
                        stream
                            .write_all(b"HTTP/1.0 200 OK\r\nContent-Length: 11\r\n\r\nowned proxy")
                            .unwrap();
                        found += 1;
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(15));
                    }
                    Err(error) => panic!("{error}"),
                }
            }
            assert_eq!(found, 2);
        });

        let held_ports: Vec<_> = (0..6)
            .map(|_| TcpListener::bind(("127.0.0.1", 0)).unwrap())
            .collect();
        let ports: Vec<_> = held_ports
            .iter()
            .map(|socket| socket.local_addr().unwrap().port())
            .collect();
        drop(held_ports);
        let app = AppContext::open(data.clone()).unwrap();
        for (module, bin) in [("caddy", &caddy), ("frankenphp", &franken), ("php", &fpm)] {
            let versions = call(
                &app,
                &format!("{module}.scan"),
                json!({"dirs":[bin.parent().unwrap()]}),
            );
            assert!(
                versions
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|version| version["bin"] == json!(bin))
            );
            let mut prefs = call(&app, &format!("{module}Preferences.get"), json!({}));
            prefs["selected"] = json!(bin);
            call(&app, &format!("{module}Preferences.save"), prefs);
        }
        let _php = call(&app, "php.startVersion", json!({"bin":fpm}));
        for (module, new) in [("caddy", ports[4]), ("frankenphp", ports[5])] {
            let config = call(&app, &format!("{module}.configRead"), json!({}));
            call(
                &app,
                &format!("{module}.configSave"),
                json!({
                    "revision": config["revision"],
                    "text": caddy_fixture::http_site(&config, new),
                }),
            );
        }
        let first = json!({
            "name":"static.test", "alias":"alias.test", "root":doc,
            "httpPort":ports[0], "httpsPort":443, "useSsl":false, "cert":"", "key":"",
            "caddyPort":ports[2], "frankenphpPort":ports[3], "phpBin":null,
            "reverseProxy":[{"path":"/backend*", "url":upstream_url}],
        });
        let list = call(&app, "hosts.ext.sites", json!({}));
        let saved = call(
            &app,
            "hosts.ext.saveSite",
            json!({"revision":list["revision"], "site":first}),
        );
        assert!(saved["applyError"].is_null(), "{saved}");
        let id = saved["items"][0]["id"].clone();
        let saved = call(
            &app,
            "hosts.ext.saveSite",
            json!({"revision":saved["revision"], "site":{
                "name":"fpm.test", "alias":"", "root":doc,
                "httpPort":ports[1], "httpsPort":443, "useSsl":false, "cert":"", "key":"",
                "caddyPort":ports[2], "frankenphpPort":0, "phpBin":fpm,
            }}),
        );
        assert!(saved["applyError"].is_null(), "{saved}");

        let web = call(&app, "caddy.start", json!({"bin":caddy}));
        let embedded = call(&app, "frankenphp.start", json!({"bin":franken}));
        let website = Origin {
            name: "alias.test",
            port: ports[2],
            cert: None,
        };
        let php = Origin {
            name: "fpm.test",
            port: ports[2],
            cert: None,
        };
        let embedded_site = Origin {
            name: "alias.test",
            port: ports[3],
            cert: None,
        };
        assert_eq!(website.request("/"), "owned static response");
        assert_eq!(website.http_status("/ready.php"), "404");
        assert_eq!(php.request("/ready.php?q=fpm"), "fpm-fcgi:fpm");
        assert_eq!(
            embedded_site.request("/ready.php?q=embedded"),
            "frankenphp:embedded"
        );
        for origin in [&website, &embedded_site] {
            assert_eq!(origin.request("/backend?keep=1"), "owned proxy");
        }
        proxy.join().unwrap();
        for module in ["caddy", "frankenphp"] {
            let log = data
                .join(module)
                .join("logs")
                .join(format!("{}.log", id.as_str().unwrap()));
            assert!(fs::read_to_string(log).unwrap().contains("alias.test"));
        }

        let caddy_binding = json!({"protocol":"http","engine":"caddy","id":id,"name":"static.test","port":ports[2]});
        let franken_binding = json!({"protocol":"http","engine":"frankenphp","id":id,"name":"static.test","port":ports[3]});
        let url =
            |app: &AppContext, binding: &Value| call(app, "hosts.ext.siteUrl", binding.clone());
        assert_eq!(
            url(&app, &caddy_binding),
            format!("http://static.test:{}", ports[2])
        );
        assert_eq!(
            url(&app, &franken_binding),
            format!("http://static.test:{}", ports[3])
        );
        let mut wrong_name = caddy_binding.clone();
        wrong_name["name"] = "other.test".into();
        assert!(url(&app, &wrong_name).is_null());
        let mut wrong_scheme = caddy_binding.clone();
        wrong_scheme["protocol"] = "unsupported".into();
        assert!(
            app.request("hosts.ext.siteUrl", &wrong_scheme.to_string())
                .is_err()
        );
        let mut changed = first.clone();
        changed["caddyPort"] = occupied_port.into();
        let blocked = call(
            &app,
            "hosts.ext.saveSite",
            json!({"revision":saved["revision"], "id":id, "site":changed}),
        );
        assert!(
            blocked["applyError"]
                .as_str()
                .is_some_and(|message| message.contains("Caddy: Cannot bind")),
            "{blocked}"
        );
        assert_eq!(call(&app, "caddy.status", json!({}))["pid"], web["pid"]);
        assert_eq!(
            call(&app, "frankenphp.status", json!({}))["pid"],
            embedded["pid"]
        );
        assert_eq!(website.request("/"), "owned static response");
        let mut foreign_binding = caddy_binding.clone();
        foreign_binding["port"] = occupied_port.into();
        let current = call(&app, "hosts.ext.sites", json!({}));
        let edited = current["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == id)
            .unwrap();
        assert_eq!(edited["caddyPort"], occupied_port);
        let active = call(&app, "hosts.ext.siteBindings", json!({}));
        let rows = active.as_array().unwrap();
        assert!(!rows.contains(&caddy_binding) && !rows.contains(&foreign_binding));
        assert!(rows.contains(&franken_binding));
        assert!(url(&app, &foreign_binding).is_null());
        assert!(url(&app, &caddy_binding).is_null());
        assert!(url(&app, &franken_binding).is_string());
        let edit = |list: &Value, draft: &Value| {
            call(
                &app,
                "hosts.ext.saveSite",
                json!({"revision":list["revision"], "id":id, "site":draft}),
            )
        };
        // A second save of the same rejected plan must not lose the
        // identity of the owners still serving the previous plan.
        let repeated = edit(&blocked, &changed);
        assert_eq!(repeated["revision"], blocked["revision"]);
        assert!(repeated["applyError"].is_string());
        let reverted = call(
            &app,
            "hosts.ext.saveSite",
            json!({"revision":blocked["revision"], "id":id, "site":first}),
        );
        assert!(reverted["applyError"].is_null(), "{reverted}");
        assert_eq!(call(&app, "caddy.status", json!({}))["pid"], web["pid"]);
        assert_eq!(
            call(&app, "frankenphp.status", json!({}))["pid"],
            embedded["pid"]
        );
        // Undoing a failed plan leaves the serving processes intact. The
        // very next normal save of those same bytes must restart both.
        let confirmed = call(
            &app,
            "hosts.ext.saveSite",
            json!({"revision":reverted["revision"], "id":id, "site":first}),
        );
        assert!(confirmed["applyError"].is_null(), "{confirmed}");
        for (engine, previous) in [("caddy", &web), ("frankenphp", &embedded)] {
            let current = call(&app, &format!("{engine}.status"), json!({}));
            assert_eq!(current["state"], "running");
            assert_eq!(current["bin"], previous["bin"]);
            assert_ne!(current["pid"], previous["pid"]);
        }
        assert_eq!(website.request("/"), "owned static response");
        assert_eq!(
            embedded_site.request("/ready.php?q=after"),
            "frankenphp:after"
        );
        // A manual restart between rejection and undo replaces only that
        // engine's generation. The replacement has no prior recovery to skip.
        let serving = call(&app, "caddy.status", json!({}));
        let blocked = edit(&confirmed, &changed);
        assert!(blocked["applyError"].is_string());
        call(&app, "frankenphp.stop", json!({}));
        let replacement = call(&app, "frankenphp.start", json!({"bin":franken}));
        let confirmed = edit(&blocked, &first);
        assert!(confirmed["applyError"].is_null(), "{confirmed}");
        assert_eq!(call(&app, "caddy.status", json!({})), serving);
        let current = call(&app, "frankenphp.status", json!({}));
        assert_ne!(current["pid"], replacement["pid"]);
        assert_ne!(current["generation"], replacement["generation"]);
        assert_eq!(current["bin"], replacement["bin"]);
        assert_eq!(embedded_site.request("/"), "owned static response");
        // A rejected Caddy plan cannot cancel an independent, changed
        // FrankenPHP plan. Undo re-applies that change in the reverse direction.
        changed["alias"] = json!("other.test");
        let blocked = edit(&confirmed, &changed);
        assert!(
            blocked["applyError"]
                .as_str()
                .unwrap()
                .contains("Caddy: Cannot bind")
        );
        assert_eq!(call(&app, "caddy.status", json!({})), serving);
        let updated = call(&app, "frankenphp.status", json!({}));
        assert_ne!(updated["pid"], current["pid"]);
        let other = Origin {
            name: "other.test",
            port: ports[3],
            cert: None,
        };
        assert_eq!(other.request("/ready.php?q=other"), "frankenphp:other");
        let confirmed = edit(&blocked, &first);
        assert!(confirmed["applyError"].is_null(), "{confirmed}");
        assert_eq!(call(&app, "caddy.status", json!({})), serving);
        assert_ne!(
            call(&app, "frankenphp.status", json!({}))["pid"],
            updated["pid"]
        );
        assert_eq!(embedded_site.request("/"), "owned static response");
        let log_name = format!("{}.log", id.as_str().unwrap());
        let caddy_log = data.join("caddy/logs").join(&log_name);
        let embedded_log = data.join("frankenphp/logs").join(&log_name);
        let parked = root.join("private alias target");
        fs::rename(&caddy_log, &parked).unwrap();
        std::os::unix::fs::symlink(&parked, &caddy_log).unwrap();
        let removed = call(
            &app,
            "hosts.ext.removeSite",
            json!({
                "revision":confirmed["revision"], "id":id
            }),
        );
        assert!(
            removed["applyError"]
                .as_str()
                .is_some_and(|message| message.contains("Caddy: Cannot remove changed log")),
            "{removed}"
        );
        assert!(parked.is_file());
        assert!(
            !embedded_log.exists(),
            "FrankenPHP log still present after removal: {removed}"
        );
        assert_eq!(php.request("/ready.php?q=sibling"), "fpm-fcgi:sibling");
        assert!(
            call(&app, "hosts.ext.sites", json!({}))["applyError"]
                .as_str()
                .is_some_and(|message| message.contains("Caddy site log removal is pending"))
        );
        fs::remove_file(&caddy_log).unwrap();
        assert!(call(&app, "hosts.ext.applySites", json!({}))["applyError"].is_null());
        assert!(parked.is_file());
        let current = call(&app, "hosts.ext.sites", json!({}));
        let mut remaining = current["items"][0].clone();
        let remaining_id = remaining.as_object_mut().unwrap().remove("id").unwrap();
        remaining["caddyPort"] = occupied_port.into();
        let blocked = call(
            &app,
            "hosts.ext.saveSite",
            json!({
                "revision":current["revision"],"id":remaining_id,"site":remaining
            }),
        );
        assert!(
            blocked["applyError"]
                .as_str()
                .unwrap()
                .contains("Caddy: Cannot bind")
        );
        let reopened_binding = json!({"protocol":"http","engine":"caddy","id":remaining_id,"name":"fpm.test","port":occupied_port});
        assert!(url(&app, &reopened_binding).is_null());
        drop(app);
        let reopened = AppContext::open(data.clone()).unwrap();
        let current = call(&reopened, "hosts.ext.sites", json!({}));
        assert_eq!(current["items"][0]["caddyPort"], occupied_port);
        assert_eq!(
            call(&reopened, "hosts.ext.siteBindings", json!({})),
            json!([])
        );
        assert!(url(&reopened, &reopened_binding).is_null());
        occupied.set_nonblocking(true).unwrap();
        assert_eq!(
            occupied.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        for listener in [ports[2], ports[3], ports[4], ports[5]] {
            assert!(TcpListener::bind(("127.0.0.1", listener)).is_ok());
        }
    }
}

#[test]
#[ignore = "requires a real Nginx executable"]
fn generated_site_certificate_preserves_authority_and_rotates_aliases() {
    let work = tempfile::tempdir().unwrap();
    let root = work.path().canonicalize().unwrap();
    let data = root.join("data");
    let project = root.join("project");
    fs::create_dir(&project).unwrap();
    fs::write(project.join("index.html"), b"certificate fixture").unwrap();
    let first_port = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let http = first_port.local_addr().unwrap().port();
    let second_port = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let https = second_port.local_addr().unwrap().port();
    let base_port = port();
    drop((first_port, second_port));
    let nginx = PathBuf::from(env::var_os("FLYENV_TEST_NGINX").unwrap())
        .canonicalize()
        .unwrap();
    let app = AppContext::open(data.clone()).unwrap();
    call(
        &app,
        "nginx.scan",
        json!({"dirs":[nginx.parent().unwrap()]}),
    );
    // The first site may be created after startup has populated the temp paths.
    #[cfg(target_os = "macos")]
    {
        assert_eq!(
            call(&app, "nginx.startVersion", json!({"bin":nginx}))["state"],
            "running"
        );
        call(&app, "nginx.stopVersion", json!({"bin":nginx}));
        let after = call(&app, "nginx.configRead", json!({}));
        assert_eq!(
            after["text"]
                .as_str()
                .unwrap()
                .matches("_temp_path run/")
                .count(),
            5
        );
    }
    assert!(call(&app, "hosts.ext.siteCertificateAuthority", json!({})).is_null());
    #[cfg(target_os = "macos")]
    assert_eq!(
        call(&app, "hosts.ext.siteCertificateTrust", json!({})),
        "missing"
    );
    #[cfg(target_os = "macos")]
    assert_eq!(
        call(&app, "hosts.ext.siteCertificateStatus", json!({})),
        json!({"trust":"missing","keychain":null})
    );
    let initial = call(&app, "hosts.ext.sites", json!({}));
    let save = |rev: &Value, id: Option<&Value>, alias: &str| {
        json!({
            "revision":rev, "id":id, "site":{
                "name":"private.test", "alias":alias, "root":project,
                "httpPort":http, "httpsPort":https, "useSsl":true,
                "autoSsl":true, "cert":"", "key":"", "phpBin":null
            }
        })
    };
    let first = call(
        &app,
        "hosts.ext.saveSite",
        save(&initial["revision"], None, "one.private.test"),
    );
    assert!(first["applyError"].is_null(), "{first}");
    let site = &first["items"][0];
    let id = &site["id"];
    assert_eq!(site["autoSsl"], true);
    let leaf = PathBuf::from(site["cert"].as_str().unwrap());
    assert!(leaf.starts_with(&data));
    let first_bytes = fs::read(&leaf).unwrap();
    let authority = call(&app, "hosts.ext.siteCertificateAuthority", json!({}));
    let ca = PathBuf::from(authority["certificate"].as_str().unwrap());
    let ca_key = ca.with_file_name("FlyEnv-Root-CA.key");
    #[cfg(target_os = "macos")]
    {
        assert_eq!(
            call(&app, "hosts.ext.siteCertificateTrust", json!({})),
            "untrusted"
        );
        let check = call(&app, "hosts.ext.siteCertificateStatus", json!({}));
        assert_eq!(check["trust"], "untrusted");
        assert!(
            matches!(check["keychain"].as_str(), Some("absent" | "other")),
            "{check}"
        );
        assert!(
            app.request(
                "hosts.ext.siteCertificateStatus",
                r#"{"path":"/tmp/not-a-keychain"}"#
            )
            .is_err()
        );
        let fake = root.join("other-public-file");
        fs::write(&fake, b"unrelated fixture").unwrap();
        let assigned = ca.with_extension("saved");
        fs::rename(&ca, &assigned).unwrap();
        std::os::unix::fs::symlink(&fake, &ca).unwrap();
        assert!(app.request("hosts.ext.siteCertificateTrust", "{}").is_err());
        assert!(
            app.request("hosts.ext.siteCertificateStatus", "{}")
                .is_err()
        );
        assert_eq!(fs::read(&fake).unwrap(), b"unrelated fixture");
        fs::remove_file(&ca).unwrap();
        fs::rename(&assigned, &ca).unwrap();
    }
    for path in [&ca_key, Path::new(site["key"].as_str().unwrap())] {
        use std::os::unix::fs::PermissionsExt;
        assert!(path.starts_with(&data));
        assert_eq!(fs::metadata(path).unwrap().permissions().mode() & 0o077, 0);
    }
    let ca_bytes = fs::read(&ca).unwrap();
    assert!(first.get("certificateError").is_none());
    let request = save(&first["revision"], Some(id), "one.private.test");
    #[cfg(target_os = "macos")]
    let request = {
        let mut ui = request;
        for value in [json!("true"), json!({"path": ca}), json!(null)] {
            ui["trustCertificate"] = value;
            assert!(app.request("hosts.ext.saveSite", &ui.to_string()).is_err());
        }
        ui["trustCertificate"] = json!(true);
        ui
    };
    let stored = call(&app, "hosts.ext.saveSite", request);
    assert!(stored.get("certificateError").is_none());
    assert!(stored.get("automaticLeaf").is_none());
    #[cfg(target_os = "macos")]
    {
        // This new protocol request must leave the isolated profile private.
        let status = call(&app, "hosts.ext.siteCertificateStatus", json!({}));
        assert_eq!(status["trust"], "untrusted");
        assert_ne!(status["keychain"], "present");
    }
    assert_eq!(stored["items"][0]["cert"], site["cert"]);
    assert_eq!(fs::read(&leaf).unwrap(), first_bytes);
    let config = call(&app, "nginx.configRead", json!({}));
    call(
        &app,
        "nginx.configSave",
        json!({
            "revision":config["revision"],
            "text":with_base_listener(config["text"].as_str().unwrap(), base_port)
                .replace("include flyenv-sites.conf;", "include 'flyenv-sites.conf';")
        }),
    );
    assert_eq!(
        call(&app, "nginx.startVersion", json!({"bin":nginx}))["state"],
        "running"
    );
    let fetch = |name| {
        Origin {
            name,
            port: https,
            cert: Some(&ca),
        }
        .request("/")
    };
    assert_eq!(fetch("one.private.test"), "certificate fixture");
    #[cfg(target_os = "macos")]
    {
        let before = call(&app, "nginx.configRead", json!({}));
        let backup =
            Path::new(before["path"].as_str().unwrap()).with_file_name("nginx.conf.default");
        let bytes = fs::read(&backup).unwrap();
        let draft = call(&app, "nginx.configDefault", json!({}));
        assert_eq!(call(&app, "nginx.configRead", json!({})), before);
        let retry = call(&app, "nginx.configDefault", json!({}));
        assert_eq!(draft, retry);
        assert_eq!(
            draft
                .as_str()
                .unwrap()
                .matches("include flyenv-sites.conf;")
                .count(),
            1
        );
        call(
            &app,
            "nginx.configSave",
            json!({"revision":before["revision"], "text":retry}),
        );
        assert_eq!(
            call(&app, "nginx.restart", json!({"bin":nginx}))["state"],
            "running"
        );
        assert_eq!(fetch("one.private.test"), "certificate fixture");
        assert_eq!(fs::read(&backup).unwrap(), bytes);
    }
    let updated = call(
        &app,
        "hosts.ext.saveSite",
        save(&stored["revision"], Some(id), "new.private.test"),
    );
    assert!(updated["applyError"].is_null(), "{updated}");
    assert_eq!(updated["items"][0]["id"], *id);
    let active_leaf = updated["items"][0]["cert"].as_str().unwrap();
    assert_ne!(fs::read(active_leaf).unwrap(), first_bytes);
    assert_eq!(fs::read(&ca).unwrap(), ca_bytes);
    assert_eq!(fetch("new.private.test"), "certificate fixture");

    // Missing material must invalidate the cached pair even without a SAN change.
    let mut updated = updated;
    for missing in ["cert", "key"] {
        let site = &updated["items"][0];
        let old_leaf = fs::read(site["cert"].as_str().unwrap()).unwrap();
        fs::remove_file(site[missing].as_str().unwrap()).unwrap();
        let repaired = call(
            &app,
            "hosts.ext.saveSite",
            save(&updated["revision"], Some(id), "new.private.test"),
        );
        assert!(repaired["applyError"].is_null(), "{repaired}");
        let current = &repaired["items"][0];
        assert_eq!(current["id"], *id);
        assert_ne!(
            fs::read(current["cert"].as_str().unwrap()).unwrap(),
            old_leaf
        );
        assert!(Path::new(current["key"].as_str().unwrap()).is_file());
        assert_eq!(fs::read(&ca).unwrap(), ca_bytes);
        assert_eq!(fetch("new.private.test"), "certificate fixture");
        updated = repaired;
    }
    let active_leaf = updated["items"][0]["cert"].as_str().unwrap();

    let backup_key = ca_key.with_extension("reserved-key");
    let foreign = root.join("unrelated-file");
    fs::write(&foreign, b"unchanged").unwrap();
    fs::rename(&ca_key, &backup_key).unwrap();
    std::os::unix::fs::symlink(&foreign, &ca_key).unwrap();
    let rejected = save(&updated["revision"], Some(id), "pending.private.test");
    assert!(
        app.request("hosts.ext.saveSite", &rejected.to_string())
            .is_err()
    );
    assert_eq!(fs::read(&foreign).unwrap(), b"unchanged");
    assert_eq!(
        call(&app, "hosts.ext.sites", json!({}))["revision"],
        updated["revision"]
    );
    assert_eq!(fetch("new.private.test"), "certificate fixture");
    fs::remove_file(&ca_key).unwrap();
    fs::rename(&backup_key, &ca_key).unwrap();

    drop(app);
    assert!(TcpListener::bind(("127.0.0.1", https)).is_ok());
    let app = AppContext::open(data).unwrap();
    assert_eq!(
        call(&app, "hosts.ext.sites", json!({}))["items"][0]["cert"],
        active_leaf
    );
    assert_eq!(
        call(&app, "hosts.ext.siteCertificateAuthority", json!({})),
        authority
    );
    drop(app);

    let legacy_certificate = root.join("legacy.crt");
    let legacy_key = root.join("legacy.key");
    fs::copy(active_leaf, &legacy_certificate).unwrap();
    fs::copy(updated["items"][0]["key"].as_str().unwrap(), &legacy_key).unwrap();
    let registry = root.join("data/hosts/host.json");
    let mut raw: Value = serde_json::from_slice(&fs::read(&registry).unwrap()).unwrap();
    raw[0]["ssl"]["cert"] = json!(legacy_certificate);
    raw[0]["ssl"]["key"] = json!(legacy_key);
    fs::write(registry, serde_json::to_vec(&raw).unwrap()).unwrap();
    let app = AppContext::open(root.join("data")).unwrap();
    let profile = call(&app, "hosts.ext.sites", json!({}));
    let retained = call(
        &app,
        "hosts.ext.saveSite",
        save(&profile["revision"], Some(id), "new.private.test"),
    );
    assert_eq!(retained["items"][0]["cert"], json!(legacy_certificate));
    assert_eq!(retained["items"][0]["key"], json!(legacy_key));
    assert_eq!(
        fs::read(&legacy_certificate).unwrap(),
        fs::read(active_leaf).unwrap()
    );
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires FLYENV_TEST_NGINX and FLYENV_TEST_FPM"]
fn php_create_rewrite_reaches_front_controller_only_for_its_site() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let project = root.join("project with spaces/public");
    fs::create_dir_all(&project).unwrap();
    fs::write(
        project.join("index.php"),
        br#"<?php echo PHP_SAPI . ":" . $_SERVER["REQUEST_URI"] . ":" . $_GET["q"];"#,
    )
    .unwrap();
    fs::write(project.join("asset.txt"), "asset").unwrap();
    let app = AppContext::open(root.join("data")).unwrap();
    let scan = |module: &str, variable: &str| {
        let bin = PathBuf::from(env::var_os(variable).unwrap())
            .canonicalize()
            .unwrap();
        let rows = call(
            &app,
            &format!("{module}.scan"),
            json!({"dirs":[bin.parent().unwrap()]}),
        );
        assert!(
            rows.as_array()
                .unwrap()
                .iter()
                .any(|row| row["bin"] == json!(bin))
        );
        bin
    };
    let nginx = scan("nginx", "FLYENV_TEST_NGINX");
    let fpm = scan("php", "FLYENV_TEST_FPM");
    assert_eq!(
        call(&app, "php.startVersion", json!({"bin":fpm}))["state"],
        "running"
    );
    let catalog: Value =
        serde_json::from_str(include_str!("../../../contracts/php-templates.json")).unwrap();
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let http = listener.local_addr().unwrap().port();
    let other = port();
    drop(listener);
    let site = Origin {
        name: "project.test",
        port: http,
        cert: None,
    };
    let sibling = Origin {
        name: "plain.test",
        port: http,
        cert: None,
    };
    let mut revision = call(&app, "hosts.ext.sites", json!({}))["revision"].clone();
    let mut save = |name: &str, id: Option<&str>, template: Option<&str>| {
        let mut draft = json!({"name":name,"root":project,"alias":"","httpPort":http,
            "httpsPort":0,"cert":"","key":"","useSsl":false,"phpBin":fpm});
        if let Some(framework) = template {
            draft["nginxRewrite"] = catalog[framework]["rewrite"].clone();
        }
        let saved = call(
            &app,
            "hosts.ext.saveSite",
            json!({"revision":revision,"id":id,"site":draft}),
        );
        assert!(saved["applyError"].is_null(), "{}", saved["applyError"]);
        revision = saved["revision"].clone();
        saved["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["name"] == name)
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let id = save(site.name, None, Some("Laravel"));
    let sibling_id = save(sibling.name, None, None);
    fs::create_dir_all(project.join("vendor/laravel")).unwrap();
    let detected = Origin {
        name: "detected.test",
        port: http,
        cert: None,
    };
    let auto_id = save(detected.name, None, None);
    let config = call(&app, "nginx.configRead", json!({}));
    call(
        &app,
        "nginx.configSave",
        json!({"revision":config["revision"],
        "text":with_base_listener(config["text"].as_str().unwrap(), other)}),
    );
    assert_eq!(
        call(&app, "nginx.startVersion", json!({"bin":nginx}))["state"],
        "running"
    );
    let check = || {
        assert_eq!(
            site.request("/posts/24?q=public"),
            "fpm-fcgi:/posts/24?q=public:public"
        );
        assert_eq!(site.request("/asset.txt"), "asset");
        assert_eq!(sibling.http_status("/posts/24?q=public"), "404");
    };
    check();
    for framework in ["ThinkPHP", "Symfony", "Yii2", "WordPress"] {
        assert_eq!(save(site.name, Some(&id), Some(framework)), id);
        check();
    }
    assert_eq!(site.http_status("/wp-admin"), "301");
    assert_eq!(
        detected.request("/posts/24?q=auto"),
        "fpm-fcgi:/posts/24?q=auto:auto"
    );
    let before = call(&app, "hosts.ext.sites", json!({}));
    let cleared = call(
        &app,
        "hosts.ext.saveSite",
        json!({
            "revision":before["revision"],"id":auto_id,"site":{
                "name":detected.name,"root":project,"alias":"","httpPort":http,
                "httpsPort":0,"cert":"","key":"","useSsl":false,"phpBin":fpm,"nginxRewrite":""
            }
        }),
    );
    assert!(cleared["applyError"].is_null(), "{cleared}");
    assert_eq!(detected.http_status("/posts/24?q=auto"), "404");
    check();
    // Host/Edit templates with prefix or regex locations must never take
    // precedence over the managed PHP handler or private file protection.
    let rules: Value =
        serde_json::from_str(include_str!("../../../contracts/site-rewrites.json")).unwrap();
    for dir in ["livewire", "filament"] {
        let folder = project.join(dir);
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("server.php"), "<?php echo PHP_SAPI;").unwrap();
        fs::write(folder.join("private.phtml"), "private").unwrap();
        fs::write(folder.join(".env"), "private").unwrap();
        fs::write(folder.join("public.txt"), "site asset").unwrap();
    }
    for key in ["laravel-livewire", "laravel-filamentphp"] {
        for (name, id, php) in [
            (site.name, &id, json!(fpm)),
            (sibling.name, &sibling_id, Value::Null),
        ] {
            let old = call(&app, "hosts.ext.sites", json!({}));
            let applied = call(
                &app,
                "hosts.ext.saveSite",
                json!({
                    "revision":old["revision"],"id":id,"site":{
                        "name":name,"root":project,"alias":"","httpPort":http,"httpsPort":0,
                        "cert":"","key":"","useSsl":false,"phpBin":php,"nginxRewrite":rules[key]
                    }
                }),
            );
            assert!(applied["applyError"].is_null(), "{applied}");
        }
        for dir in ["livewire", "filament"] {
            let script = format!("/{dir}/server.php");
            assert_eq!(site.request(&script), "fpm-fcgi");
            assert_eq!(sibling.http_status(&script), "404");
            for host in [&site, &sibling] {
                assert_eq!(host.http_status(&format!("/{dir}/private.phtml")), "404");
                assert_eq!(host.http_status(&format!("/{dir}/.env")), "404");
                assert_eq!(host.request(&format!("/{dir}/public.txt")), "site asset");
            }
            assert_eq!(
                site.request(&format!("/{dir}/article?q=test")),
                format!("fpm-fcgi:/{dir}/article?q=test:test")
            );
        }
        assert_eq!(detected.http_status("/posts/24?q=auto"), "404");
        println!("Verified {key} static, PHP, hidden file and sibling boundaries on {http}");
    }
    call(&app, "application.shutdown", json!({}));
}

#[cfg(target_os = "macos")]
#[path = "support/site_nginx_upgrade.rs"]
mod site_nginx_upgrade;
#[cfg(target_os = "macos")]
#[path = "support/site_vhosts.rs"]
mod site_vhosts;
