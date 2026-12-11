#![cfg(unix)]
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
    fn request(&self, path: &str) -> String {
        let mut command = Command::new("/usr/bin/curl");
        command
            .args(["--noproxy", "*", "-fsS", "--max-time", "5", "--resolve"])
            .arg(format!("{}:{}:127.0.0.1", self.name, self.port));
        if let Some(cert) = self.cert {
            command.arg("--cacert").arg(cert);
        }
        let scheme = if self.cert.is_some() { "https" } else { "http" };
        let output = command
            .arg(format!("{scheme}://{}:{}{path}", self.name, self.port))
            .output()
            .unwrap();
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
    assert!(prepared["applyError"].is_null());
    assert_eq!(prepared["staged"], true);
    let alpha_id = alpha["items"][0]["id"].as_str().unwrap();
    let config = call(&app, "nginx.configRead", json!({}));
    let text = config["text"].as_str().unwrap();
    assert!(text.contains("include flyenv-sites.conf;"));
    call(
        &app,
        "nginx.configSave",
        json!({"revision":config["revision"],"text":text.replace("18088",&p[3].to_string())}),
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
