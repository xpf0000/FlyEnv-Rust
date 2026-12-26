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

fn call(app: &AppContext, route: &str, body: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &body.to_string())
            .unwrap_or_else(|error| panic!("{route}: {error}")),
    )
    .unwrap()
}

fn request(host: &str, port: u16, ca: &Path) -> String {
    let reply = Command::new("/usr/bin/curl")
        .args([
            "-q",
            "--noproxy",
            "*",
            "-fsS",
            "--max-time",
            "5",
            "--cacert",
        ])
        .arg(ca)
        .arg("--resolve")
        .arg(format!("{host}:{port}:127.0.0.1"))
        .arg(format!("https://{host}:{port}/proof.php"))
        .output()
        .unwrap();
    assert!(
        reply.status.success(),
        "{host}:{port} : {}",
        String::from_utf8_lossy(&reply.stderr)
    );
    String::from_utf8(reply.stdout).unwrap()
}

#[test]
#[ignore = "requires two known Caddy executables, two FrankenPHP executables, and OpenSSL"]
fn caddy_family_issues_private_tls_and_loads_named_certificates() {
    let releases = |key| -> Vec<PathBuf> {
        env::split_paths(&env::var_os(key).unwrap())
            .map(|bin| bin.canonicalize().unwrap())
            .collect()
    };
    let caddys = releases("FLYENV_TEST_CADDY_BINS");
    let frankens = releases("FLYENV_TEST_FRANKENPHP_BINS");
    assert_eq!((caddys.len(), frankens.len()), (2, 2));
    let ssl = env::var_os("FLYENV_TEST_OPENSSL").unwrap();
    for (caddy, frankenphp) in caddys.into_iter().zip(frankens) {
        let sandbox = tempfile::tempdir().unwrap();
        let root = sandbox.path().canonicalize().unwrap();
        let data = root.join("data");
        let document = root.join("local files");
        fs::create_dir(&document).unwrap();
        fs::write(document.join("proof.php"), "<?php echo PHP_SAPI;").unwrap();
        let cert = root.join("provided.crt");
        let key = root.join("provided.key");
        let ssl_config = root.join("provided.conf");
        let issue = |names: &str| {
            fs::write(
                &ssl_config,
                format!(
                    "[req]\ndistinguished_name=dn\nprompt=no\nx509_extensions=extensions\n\
                 [dn]\nCN=provided.test\n[extensions]\nsubjectAltName=@names\n[names]\n{names}\n"
                ),
            )
            .unwrap();
            let generated = Command::new(&ssl)
                .args([
                    "req", "-x509", "-nodes", "-days", "1", "-newkey", "rsa:2048", "-config",
                ])
                .arg(&ssl_config)
                .arg("-out")
                .arg(&cert)
                .arg("-keyout")
                .arg(&key)
                .output()
                .unwrap();
            assert!(
                generated.status.success(),
                "{}",
                String::from_utf8_lossy(&generated.stderr)
            );
        };
        issue("DNS.1=provided.test\nDNS.2=alias.test");
        let original_certificate = fs::read(&cert).unwrap();
        let original_key = fs::read(&key).unwrap();
        let held: Vec<_> = (0..10)
            .map(|_| TcpListener::bind(("127.0.0.1", 0)).unwrap())
            .collect();
        let ports: Vec<_> = held
            .iter()
            .map(|listener| listener.local_addr().unwrap().port())
            .collect();
        drop(held);
        let app = AppContext::open(data.clone()).unwrap();
        for (engine, bin, port) in [
            ("caddy", &caddy, ports[0]),
            ("frankenphp", &frankenphp, ports[1]),
        ] {
            call(
                &app,
                &format!("{engine}.scan"),
                json!({"dirs":[bin.parent().unwrap()]}),
            );
            let mut selected = call(&app, &format!("{engine}Preferences.get"), json!({}));
            selected["selected"] = json!(bin);
            call(&app, &format!("{engine}Preferences.save"), selected);
            let file = call(&app, &format!("{engine}.configRead"), json!({}));
            call(
                &app,
                &format!("{engine}.configSave"),
                json!({
                    "revision":file["revision"], "text": caddy_fixture::http_site(&file,port)
                }),
            );
        }
        let base = call(&app, "hosts.ext.sites", json!({}));
        let explicit = call(
            &app,
            "hosts.ext.saveSite",
            json!({"revision":base["revision"],"site":{
                "name":"provided.test", "alias":"alias.test", "root":document,
                "httpPort":ports[2], "httpsPort":ports[3], "apachePort":0, "apacheHttpsPort":0,
                "useSsl":true, "cert":cert, "key":key, "phpBin":null,
                "caddyPort":ports[4], "caddyHttpsPort":ports[5],
                "frankenphpPort":ports[6], "frankenphpHttpsPort":ports[7]
            }}),
        );
        assert!(explicit["applyError"].is_null(), "{explicit}");
        let certificate_site = explicit["items"][0]["id"].clone();
        let local = call(
            &app,
            "hosts.ext.saveSite",
            json!({"revision":explicit["revision"],"site":{
                "name":"internal.test", "alias":"", "root":document,
                "httpPort":ports[8], "httpsPort":0, "apachePort":0, "apacheHttpsPort":0,
                "useSsl":true, "cert":"", "key":"", "phpBin":null,
                "caddyPort":0, "caddyHttpsPort":ports[5], "frankenphpPort":0, "frankenphpHttpsPort":ports[7]
            }}),
        );
        assert!(local["applyError"].is_null(), "{local}");
        let web = call(&app, "caddy.start", json!({"bin":caddy}));
        let php = call(&app, "frankenphp.start", json!({"bin":frankenphp}));
        for (engine, port, expected) in [
            ("caddy", ports[5], "Caddy test document"),
            ("frankenphp", ports[7], "frankenphp"),
        ] {
            if engine == "caddy" {
                fs::write(document.join("proof.php"), "<?php echo PHP_SAPI;").unwrap();
                let result = Command::new("/usr/bin/curl")
                    .args([
                        "-q",
                        "--noproxy",
                        "*",
                        "-sS",
                        "-o",
                        "/dev/null",
                        "-w",
                        "%{http_code}",
                        "--max-time",
                        "5",
                        "--cacert",
                    ])
                    .arg(&cert)
                    .arg("--resolve")
                    .arg(format!("alias.test:{port}:127.0.0.1"))
                    .arg(format!("https://alias.test:{port}/proof.php"))
                    .output()
                    .unwrap();
                assert_eq!(result.stdout, b"404");
            } else {
                assert_eq!(request("alias.test", port, &cert), expected);
            }
            let private_ca = data
                .join(engine)
                .join(if engine == "caddy" { "ssl" } else { "storage" })
                .join("pki/authorities/local/root.crt");
            assert!(private_ca.is_file());
            fs::write(document.join("index.html"), expected).unwrap();
            let result = Command::new("/usr/bin/curl")
                .args([
                    "-q",
                    "--noproxy",
                    "*",
                    "-fsS",
                    "--max-time",
                    "5",
                    "--cacert",
                ])
                .arg(private_ca)
                .arg("--resolve")
                .arg(format!("internal.test:{port}:127.0.0.1"))
                .arg(format!("https://internal.test:{port}/"))
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            assert_eq!(result.stdout, expected.as_bytes());
        }
        let bindings = call(&app, "hosts.ext.siteBindings", json!({}));
        assert_eq!(bindings.as_array().unwrap().len(), 6);
        for (engine, port) in [("caddy", ports[5]), ("frankenphp", ports[7])] {
            let binding = json!({
                "engine":engine, "protocol":"https", "id":certificate_site,
                "name":"provided.test", "port":port
            });
            assert_eq!(
                call(&app, "hosts.ext.siteUrl", binding.clone()),
                format!("https://provided.test:{port}")
            );
            let mut wrong_scheme = binding;
            wrong_scheme["protocol"] = json!("http");
            assert!(call(&app, "hosts.ext.siteUrl", wrong_scheme).is_null());
        }
        fs::write(&key, "altered private test file").unwrap();
        let retry = call(&app, "hosts.ext.applySites", json!({}));
        assert!(
            retry["applyError"]
                .as_str()
                .is_some_and(|message| message.contains("private key")),
            "{retry}"
        );
        assert_eq!(call(&app, "caddy.status", json!({}))["pid"], web["pid"]);
        assert_eq!(
            call(&app, "frankenphp.status", json!({}))["pid"],
            php["pid"]
        );
        assert_eq!(request("alias.test", ports[7], &cert), "frankenphp");
        assert!(
            retry["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|site| site["id"] == certificate_site)
        );
        issue("DNS.1=provided.test\nURI.1=https://provided.test/?note=other,DNS:alias.test");
        let uncovered = call(&app, "hosts.ext.applySites", json!({}));
        assert!(
            uncovered["applyError"]
                .as_str()
                .is_some_and(|message| message.contains("certificate does not cover alias.test")),
            "{uncovered}"
        );
        assert_eq!(call(&app, "caddy.status", json!({}))["pid"], web["pid"]);
        assert_eq!(
            call(&app, "frankenphp.status", json!({}))["pid"],
            php["pid"]
        );
        fs::write(&cert, original_certificate).unwrap();
        fs::write(&key, original_key).unwrap();
        let storage = data.join("caddy/ssl");
        let authority = storage.join("pki");
        let temporarily_retained = storage.join("pki-retained");
        let unrelated = root.join("unrelated-pki");
        fs::create_dir(&unrelated).unwrap();
        fs::write(unrelated.join("fixture"), b"untouched").unwrap();
        fs::rename(&authority, &temporarily_retained).unwrap();
        std::os::unix::fs::symlink(&unrelated, &authority).unwrap();
        let linked = call(&app, "hosts.ext.applySites", json!({}));
        assert!(
            linked["applyError"].as_str().is_some_and(
                |message| message.contains("Caddy: Caddy TLS storage contains a linked")
            ),
            "{linked}"
        );
        assert_eq!(fs::read_dir(&unrelated).unwrap().count(), 1);
        assert_eq!(fs::read(unrelated.join("fixture")).unwrap(), b"untouched");
        fs::remove_file(&authority).unwrap();
        fs::rename(&temporarily_retained, &authority).unwrap();
        let recovered = call(&app, "hosts.ext.applySites", json!({}));
        assert!(recovered["applyError"].is_null(), "{recovered}");
        assert_eq!(call(&app, "caddy.status", json!({}))["pid"], web["pid"]);
        assert_eq!(
            call(&app, "frankenphp.status", json!({}))["pid"],
            php["pid"]
        );
        assert_eq!(request("alias.test", ports[7], &cert), "frankenphp");
        // Disabling one site's TLS must not shut down a different name sharing
        // the listener, and a previously enabled link must cease to be usable.
        let current = call(&app, "hosts.ext.sites", json!({}));
        let plain = call(
            &app,
            "hosts.ext.saveSite",
            json!({"revision":current["revision"],"id":certificate_site,"site":{
                "name":"provided.test", "alias":"alias.test", "root":document,
                "httpPort":ports[2], "httpsPort":ports[3], "apachePort":0, "apacheHttpsPort":0,
                "useSsl":false, "cert":cert, "key":key, "phpBin":null,
                "caddyPort":ports[4], "caddyHttpsPort":ports[5],
                "frankenphpPort":ports[6], "frankenphpHttpsPort":ports[7]
            }}),
        );
        assert!(plain["applyError"].is_null(), "{plain}");
        assert_eq!(
            call(&app, "hosts.ext.siteBindings", json!({}))
                .as_array()
                .unwrap()
                .len(),
            4
        );
        fs::write(document.join("status.txt"), "shared proof").unwrap();
        for (engine, http, https, storage) in [
            ("caddy", ports[4], ports[5], "ssl"),
            ("frankenphp", ports[6], ports[7], "storage"),
        ] {
            let previous = json!({"engine":engine,"protocol":"https","id":certificate_site,
                "name":"provided.test","port":https});
            assert!(call(&app, "hosts.ext.siteUrl", previous).is_null());
            let get = |scheme, name, port, ca: &Path| {
                Command::new("/usr/bin/curl")
                    .args([
                        "-q",
                        "--noproxy",
                        "*",
                        "-fsS",
                        "--max-time",
                        "5",
                        "--cacert",
                    ])
                    .arg(ca)
                    .arg("--resolve")
                    .arg(format!("{name}:{port}:127.0.0.1"))
                    .arg(format!("{scheme}://{name}:{port}/status.txt"))
                    .output()
                    .unwrap()
            };
            let ca = data
                .join(engine)
                .join(storage)
                .join("pki/authorities/local/root.crt");
            let http_reply = get("http", "alias.test", http, &cert);
            let https_reply = get("https", "internal.test", https, &ca);
            for reply in [http_reply, https_reply] {
                assert!(reply.status.success(), "{engine}: {reply:?}");
                assert_eq!(reply.stdout, b"shared proof");
            }
            assert!(!get("https", "alias.test", https, &cert).status.success());
        }
        drop(app);
        for port in [ports[0], ports[1], ports[4], ports[5], ports[6], ports[7]] {
            assert!(TcpListener::bind(("127.0.0.1", port)).is_ok());
        }
    }
}
