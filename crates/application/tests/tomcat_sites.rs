//! Only isolated application data, loopback ports and locally generated test keys.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    net::TcpListener,
    path::{Path, PathBuf},
    process::Command,
};

fn call(app: &AppContext, route: &str, args: Value) -> Value {
    let text = app
        .request(route, &args.to_string())
        .unwrap_or_else(|e| panic!("{route}: {e}"));
    serde_json::from_str(&text).unwrap()
}

fn request(host: &str, port: u16, path: &str, tls: Option<&Path>) -> String {
    let mut cmd = Command::new("/usr/bin/curl");
    cmd.args([
        "--disable",
        "--noproxy",
        "*",
        "--silent",
        "--show-error",
        "--fail",
        "--max-time",
        "20",
        "--resolve",
    ])
    .arg(format!("{host}:{port}:127.0.0.1"));
    let scheme = if let Some(ca) = tls {
        cmd.arg("--cacert").arg(ca);
        "https"
    } else {
        "http"
    };
    let res = cmd
        .arg(format!("{scheme}://{host}:{port}/{path}"))
        .output()
        .unwrap();
    assert!(
        res.status.success(),
        "{}",
        String::from_utf8_lossy(&res.stderr)
    );
    String::from_utf8(res.stdout).unwrap()
}

#[test]
#[ignore = "requires FLYENV_TEST_TOMCAT pointing at a disposable distribution and JAVA_HOME"]
fn registered_hosts_share_http_and_sni_without_changing_manual_files() {
    let home = PathBuf::from(env::var_os("FLYENV_TEST_TOMCAT").unwrap())
        .canonicalize()
        .unwrap();
    let bin = home.join("bin/catalina.sh");
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let data = root.join("data");
    let app = AppContext::open(data.clone()).unwrap();
    call(&app, "tomcat.scan", json!({"dirs":[home]}));
    call(
        &app,
        "tomcatPreferences.save",
        json!({"selected":bin,"dirs":[home],"notes":{}}),
    );
    let config = call(&app, "tomcat.configRead", json!({}));
    let sockets = [0, 1].map(|_| TcpListener::bind("127.0.0.1:0").unwrap());
    let [http, tls] = sockets.each_ref().map(|s| s.local_addr().unwrap().port());
    let text = config["text"]
        .as_str()
        .unwrap()
        .replace("port=\"8080\"", &format!("port=\"{http}\""));
    call(
        &app,
        "tomcat.configSave",
        json!({"text":text,"revision":config["revision"]}),
    );
    let mut rows = vec![
        json!({"type":"tomcat","id":4,"legacyReview":true,"name":"bad.host"}),
        json!({"type":"php","id":3,"name":"other.test"}),
    ];
    let outside = root.join("external & mapped");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("index.jsp"), "External").unwrap();
    for (id, name) in [(1, "beta.test"), (2, "alpha.test")] {
        let folder = root.join(name);
        fs::create_dir_all(folder.join("ROOT")).unwrap();
        fs::write(folder.join("ROOT/index.jsp"), name).unwrap();
        let cert = root.join(format!("{name}.pem"));
        let key = root.join(format!("{name}.key"));
        assert!(
            Command::new("/usr/bin/openssl")
                .args([
                    "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "1", "-subj"
                ])
                .arg(format!("/CN={name}"))
                .arg("-keyout")
                .arg(&key)
                .arg("-out")
                .arg(&cert)
                .output()
                .unwrap()
                .status
                .success()
        );
        rows.push(json!({"type":"tomcat","id":id,"name":name,"root":folder,"port":{"tomcat":http,"tomcat_ssl":tls},
            "useSSL":true,"ssl":{"cert":cert,"key":key},"tomcat":{"contexts":[{"id":"A","path":"/","docBase":folder.join("ROOT")},{"id":"B","path":"/mapped","docBase":outside}],
            "rewrite":{"enabled":true,"content":"RewriteRule ^/pretty$ /mapped/index.jsp [L]"}}}));
    }
    let hosts = flyenv_hosts::Sites::open(&data).unwrap();
    drop(hosts);
    let registry = data.join("hosts/host.json");
    let mut site = rows.pop().unwrap();
    fs::write(&registry, serde_json::to_vec(&rows).unwrap()).unwrap();
    let initial = call(&app, "tomcat.ext.sites", json!({}));
    let change = |action: &str, catalog: &Value, item: &Value| json!({"revision":catalog["revision"],"site":item,"action":action});
    let save = "tomcat.ext.saveSite";
    assert_eq!(initial["otherNames"], json!(["other.test"]));
    assert_eq!(initial["items"].as_array().unwrap().len(), 1);
    assert_eq!(
        app.request(save, &change("add", &initial, &site).to_string())
            .unwrap_err()
            .code,
        "license"
    );
    assert_eq!(
        fs::read(&registry).unwrap(),
        serde_json::to_vec(&rows).unwrap()
    );
    rows.remove(0);
    fs::write(&registry, serde_json::to_vec(&rows).unwrap()).unwrap();
    let initial = call(&app, "tomcat.ext.sites", json!({}));
    let added = call(&app, save, change("add", &initial, &site));
    assert_eq!(added["otherNames"], json!(["other.test"]));
    assert_eq!(added["items"].as_array().unwrap().len(), 2);
    assert!(
        app.request(save, &change("del", &initial, &site).to_string())
            .is_err()
    );
    let xml = PathBuf::from(config["path"].as_str().unwrap());
    let descriptors = xml.parent().unwrap().join("Catalina/alpha.test");
    assert!(fs::read_to_string(&xml).unwrap().contains("alpha.test"));
    assert!(descriptors.join("mapped.xml").is_file());
    assert!(descriptors.join("rewrite.config").is_file());
    assert!(!descriptors.join("ROOT.xml").exists());
    let removed = call(&app, save, change("del", &added, &site));
    assert_eq!(removed["items"], initial["items"]);
    assert!(!fs::read_to_string(&xml).unwrap().contains("alpha.test"));
    assert!(!descriptors.join("mapped.xml").exists());
    assert!(!descriptors.join("rewrite.config").exists());
    let mut auto = site.clone();
    auto["autoSSL"] = json!(true);
    let mut requested = change("add", &removed, &auto);
    for illegal in [json!({"path":"other.crt"}), json!("true"), json!(null)] {
        requested["trustCertificate"] = illegal;
        assert!(app.request(save, &requested.to_string()).is_err());
    }
    requested["trustCertificate"] = json!(true);
    let issued = call(&app, save, requested);
    assert!(issued.get("certificateError").is_none());
    let cert = PathBuf::from(issued["items"][0]["ssl"]["cert"].as_str().unwrap());
    assert!(cert.is_file());
    let reused = call(&app, save, change("edit", &issued, &auto));
    assert_eq!(issued["items"], reused["items"]);
    // A rejected switch must leave the previous registry, XML and generated pair intact.
    let before = fs::read(&registry).unwrap();
    let before_xml = fs::read(&xml).unwrap();
    let mut manual = site.clone();
    manual["autoSSL"] = json!(false);
    let mut incomplete = manual.clone();
    incomplete["ssl"]["key"] = json!("");
    assert!(
        app.request(save, &change("edit", &reused, &incomplete).to_string())
            .is_err()
    );
    assert_eq!(fs::read(&registry).unwrap(), before);
    assert_eq!(fs::read(&xml).unwrap(), before_xml);
    assert!(cert.is_file());
    let manual_cert = Path::new(manual["ssl"]["cert"].as_str().unwrap());
    let manual_key = Path::new(manual["ssl"]["key"].as_str().unwrap());
    let pair = [manual_cert, manual_key].map(|p| fs::read(p).unwrap());
    let changed = call(&app, save, change("edit", &reused, &manual));
    assert_eq!(changed["items"][0]["ssl"], manual["ssl"]);
    assert!(
        fs::read_to_string(&xml)
            .unwrap()
            .contains(manual_cert.to_str().unwrap())
    );
    assert!(cert.is_file());
    let restored = call(&app, save, change("edit", &changed, &auto));
    let new_cert = PathBuf::from(restored["items"][0]["ssl"]["cert"].as_str().unwrap());
    assert_ne!(new_cert, manual_cert);
    assert!(new_cert.is_file());
    assert!(
        fs::read_to_string(&xml)
            .unwrap()
            .contains(new_cert.to_str().unwrap())
    );
    assert_eq!(
        [manual_cert, manual_key].map(|p| fs::read(p).unwrap()),
        pair
    );
    println!("rejected missing key; automatic -> manual -> automatic, manual pair unchanged");
    let sentinel = new_cert.with_file_name("user.txt");
    fs::write(&sentinel, b"user").unwrap();
    let retired = call(&app, save, change("del", &restored, &auto));
    assert!(!new_cert.exists() && !new_cert.with_file_name("site.key").exists());
    let issued = call(&app, save, change("add", &retired, &auto));
    let live_key = PathBuf::from(issued["items"][0]["ssl"]["key"].as_str().unwrap());
    fs::remove_file(&live_key).unwrap();
    // Listing and preparing a launch do not reissue or write a registry.
    assert_eq!(
        call(&app, "tomcat.ext.sites", json!({}))["items"],
        issued["items"]
    );
    assert!(!live_key.exists());
    drop(sockets);
    call(&app, "tomcat.start", json!({"bin":bin}));
    let repaired = call(&app, "tomcat.ext.sites", json!({}));
    let renewed = PathBuf::from(repaired["items"][0]["ssl"]["key"].as_str().unwrap());
    assert!(renewed.is_file() && renewed != live_key);
    let live_key = renewed;
    assert_ne!(issued["revision"], repaired["revision"]);
    let root_ca = data.join("hosts/certificates/authority/FlyEnv-Root-CA.crt");
    assert_eq!(
        request("alpha.test", tls, "index.jsp", Some(&root_ca)),
        "alpha.test"
    );
    let retired = call(&app, save, change("del", &repaired, &auto));
    assert!(live_key.is_file());
    assert_eq!(request("alpha.test", http, "index.jsp", None), "alpha.test");
    call(&app, "tomcat.stop", json!({}));
    assert!(!live_key.exists());
    let log = call(&app, "tomcat.logs", json!({"kind":"site:1:beta.test"}));
    assert!(
        log["path"]
            .as_str()
            .unwrap()
            .contains("beta.test-tomcat_access_log")
    );
    assert!(
        app.request("tomcat.logs", r#"{"kind":"site:2:alpha.test"}"#)
            .is_err()
    );
    assert_eq!(fs::read(sentinel).unwrap(), b"user");
    let saved = call(&app, save, change("add", &retired, &site));
    for export in [false, true] {
        let qr = call(
            &app,
            "tomcat.ext.siteQr",
            json!({"id":2,"revision":saved["revision"],"export":export}),
        );
        use base64::{Engine, engine::general_purpose::STANDARD};
        let png = STANDARD
            .decode(
                qr.as_str()
                    .unwrap()
                    .strip_prefix("data:image/png;base64,")
                    .unwrap(),
            )
            .unwrap();
        let side = if export { 300_u32 } else { 240 };
        assert_eq!(&png[16..24], side.to_be_bytes().repeat(2));
        assert!(
            qr.as_str()
                .unwrap()
                .starts_with("data:image/png;base64,iVBORw0KG")
        );
    }
    assert!(
        app.request(
            "tomcat.ext.siteQr",
            &json!({"id":2,"revision":retired["revision"],"export":false}).to_string()
        )
        .is_err()
    );
    let war = outside.join("sample.war");
    assert!(
        Command::new("/usr/bin/jar")
            .arg("cf")
            .arg(&war)
            .arg("-C")
            .arg(&outside)
            .arg("index.jsp")
            .status()
            .unwrap()
            .success()
    );
    assert!(saved["restart"].is_null());
    // No UI service page or cached toggle exists for this programmatic launch.
    #[cfg(target_os = "macos")]
    let servers = || {
        call(
            &app,
            "hosts.ext.siteServices",
            json!({"revision":saved["revision"]}),
        )
    };
    #[cfg(target_os = "macos")]
    assert_eq!(
        servers(),
        json!({"firstSiteReady":false,"tomcatRunning":false})
    );
    let running = call(&app, "tomcat.start", json!({"bin":bin}));
    #[cfg(target_os = "macos")]
    assert_eq!(
        servers(),
        json!({"firstSiteReady":false,"tomcatRunning":true})
    );
    site["tomcat"]["contexts"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"C","path":"/war","docBase":war}));
    let edited = call(&app, save, change("edit", &saved, &site));
    assert!(edited["warning"].is_null(), "{edited}");
    assert_eq!(edited["restart"]["generation"], running["generation"]);
    assert_eq!(edited["restart"]["bin"], json!(bin));
    assert_eq!(
        call(&app, "tomcat.status", json!({}))["pid"],
        running["pid"]
    );
    // Exercise the continuation independently. No system hosts write here.
    call(&app, "tomcat.restartSaved", edited["restart"].clone());
    assert_eq!(
        request("alpha.test", http, "war/index.jsp", None),
        "External"
    );
    let before = fs::read(&registry).unwrap();
    let after: Vec<Value> = serde_json::from_slice(&before).unwrap();
    assert_eq!(after[1..], rows);
    for host in ["alpha.test", "beta.test"] {
        assert_eq!(request(host, http, "index.jsp", None), host);
        assert_eq!(
            request(
                host,
                tls,
                "index.jsp",
                Some(&root.join(format!("{host}.pem")))
            ),
            host
        );
        assert_eq!(request(host, http, "mapped/index.jsp", None), "External");
        assert_eq!(request(host, http, "pretty", None), "External");
    }
    let conf = PathBuf::from(config["path"].as_str().unwrap());
    let manual = conf
        .parent()
        .unwrap()
        .join("Catalina/alpha.test/mapped.xml");
    fs::create_dir_all(manual.parent().unwrap()).unwrap();
    fs::write(&manual, "<!-- user -->").unwrap();
    assert!(
        app.request("tomcat.restart", &json!({"bin":bin}).to_string())
            .is_err()
    );
    assert_eq!(request("alpha.test", http, "index.jsp", None), "alpha.test");
    assert_eq!(fs::read_to_string(manual).unwrap(), "<!-- user -->");
    assert_eq!(fs::read(&registry).unwrap(), before);
    call(&app, "tomcat.stop", json!({}));
    let first = PathBuf::from(log["path"].as_str().unwrap());
    let logs = first.parent().unwrap();
    assert!(logs.ends_with("site-logs/1"));
    fs::write(
        logs.join("alpha.test-tomcat_access_log.9999-12-31.log"),
        "other site",
    )
    .unwrap();
    fs::write(
        logs.parent()
            .unwrap()
            .join("2/alpha.test-tomcat_access_log.9999999999.log"),
        "bad date",
    )
    .unwrap();
    let log = call(&app, "tomcat.logs", json!({"kind":"site:2:alpha.test"}));
    assert!(log["path"].as_str().unwrap().contains("/site-logs/2/"));
    assert!(log["text"].as_str().unwrap().contains("/war/index.jsp"));
    let path = PathBuf::from(log["path"].as_str().unwrap());
    let future = path.with_file_name("alpha.test-tomcat_access_log.9998-12-31.log");
    fs::write(&future, b"next day").unwrap();
    fs::write(
        path.with_file_name("alpha.test-tomcat_access_log.9999-02-29.log"),
        b"invalid date",
    )
    .unwrap();
    let rotated = call(
        &app,
        "tomcat.logs",
        json!({"kind":"site:2:alpha.test","cursor":log["cursor"]}),
    );
    assert_eq!(rotated["reset"], true);
    assert_eq!(rotated["text"], "next day");
    let clear = |cursor: &Value| {
        app.request(
            "tomcat.logClear",
            &json!({"kind":"site:2:alpha.test","expectedId":cursor["id"]}).to_string(),
        )
    };
    assert!(clear(&log["cursor"]).is_err());
    assert_eq!(fs::read(&future).unwrap(), b"next day");
    clear(&rotated["cursor"]).unwrap();
    assert!(fs::read(&future).unwrap().is_empty());
    assert!(fs::read_to_string(path).unwrap().contains("/war/index.jsp"));
    let position = json!({"revision":edited["revision"],"id":1,"index":0,"isTop":true});
    let sorted = call(&app, "tomcat.ext.positionSite", position.clone());
    assert_eq!(sorted["items"][0]["id"], 1);
    assert_eq!(sorted["items"][0]["isTop"], true);
    assert!(
        app.request("tomcat.ext.positionSite", &position.to_string())
            .is_err()
    );
    let rows_after: Vec<Value> = serde_json::from_slice(&fs::read(registry).unwrap()).unwrap();
    assert_eq!(rows_after[1], rows[0]);
    app.shutdown().unwrap();
}

#[test]
fn tomcat_export_preserves_managed_files_and_rejects_collisions() {
    use std::os::unix::fs::symlink;
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let data = root.join("data");
    let app = AppContext::open(data.clone()).unwrap();
    let conf = data.join("tomcat/profiles/tomcat10/conf");
    fs::create_dir_all(&conf).unwrap();
    let source = conf.join("server.xml");
    fs::write(&source, "managed").unwrap();
    let draft = "<Server><!-- 测试 --></Server>";
    for path in [&source, &conf.join("export.xml")] {
        assert!(app.export_config_snapshot(path, draft).is_err());
    }
    assert_eq!(fs::read_dir(&conf).unwrap().count(), 1);
    let dest = root.join("chosen");
    fs::create_dir(&dest).unwrap();
    let out = dest.join("custom.xml");
    let alias = dest.join("target.xml");
    symlink(&source, &alias).unwrap();
    assert!(app.export_config_snapshot(&alias, draft).is_err());
    assert!(app.export_config_snapshot(&dest, draft).is_err());
    assert_eq!(fs::read_dir(&dest).unwrap().count(), 1);
    app.export_config_snapshot(&out, draft).unwrap();
    app.export_config_snapshot(&out, "<Server />").unwrap();
    assert_eq!(fs::read_to_string(out).unwrap(), "<Server />");
    assert_eq!(fs::read_to_string(alias).unwrap(), "managed");
    assert_eq!(fs::read_dir(dest).unwrap().count(), 2);
    app.shutdown().unwrap();
}
