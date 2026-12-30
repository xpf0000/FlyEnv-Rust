//! Use only a disposable distribution. The profile cannot change OS trust.
#![cfg(any(windows, unix))]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[path = "wire/tomcat.rs"]
mod tomcat_wire;

#[test]
fn standalone_document_rejection_and_trust_contract() {
    let temp = tempfile::tempdir().unwrap();
    let app = AppContext::open(temp.path().join("profile")).unwrap();
    let samples = tomcat_wire::samples(&app);
    assert_eq!(samples["documentState"]["result"]["exists"], false);
    assert_eq!(samples["trustDeployment"]["result"], json!({}));
    assert_eq!(samples["saveSite"]["args"]["trustRepairs"], false);
    app.shutdown().unwrap();
}

fn call(app: &AppContext, route: &str, args: Value) -> Value {
    let text = app
        .request(route, &args.to_string())
        .unwrap_or_else(|e| panic!("{route}: {e}"));
    serde_json::from_str(&text).unwrap()
}

fn local_http(port: u16) -> bool {
    let Ok(mut request) = TcpStream::connect(("127.0.0.1", port)) else {
        return false;
    };
    let _ = request.set_read_timeout(Some(Duration::from_secs(1)));
    if request
        .write_all(b"GET /index.html HTTP/1.0\r\nHost: repair.test\r\nConnection: close\r\n\r\n")
        .is_err()
    {
        return false;
    }
    let mut result = String::new();
    let _ = request.take(256 * 1024).read_to_string(&mut result);
    result.contains(" 200 ") && result.ends_with("first deployment")
}

fn key_of(catalog: &Value, id: u64) -> PathBuf {
    let row = catalog["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == id)
        .unwrap();
    PathBuf::from(row["ssl"]["key"].as_str().unwrap())
}

#[test]
#[ignore = "requires a disposable FLYENV_TEST_TOMCAT and a matching JDK"]
fn interactive_save_sibling_repair_and_foreground_ownership() {
    let home = PathBuf::from(env::var_os("FLYENV_TEST_TOMCAT").unwrap())
        .canonicalize()
        .unwrap();
    let bin = home.join(if cfg!(windows) {
        "bin/startup.bat"
    } else {
        "bin/catalina.sh"
    });
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let profile = root.join("private data");
    let app = AppContext::open(profile.clone()).unwrap();
    let launcher = fs::read(&bin).unwrap();
    let classes = home.join(if cfg!(windows) {
        "bin/setclasspath.bat"
    } else {
        "bin/setclasspath.sh"
    });
    let setup = fs::read(&classes).unwrap();
    // A second verified installation remains selected in preferences while
    // the original JVM receives a save and an exact-generation restart.
    let alternate = root.join("another installation");
    for dirname in ["bin", "conf", "lib"] {
        let destination = alternate.join(dirname);
        fs::create_dir_all(&destination).unwrap();
        for entry in fs::read_dir(home.join(dirname)).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_file() {
                fs::copy(entry.path(), destination.join(entry.file_name())).unwrap();
            }
        }
    }
    let other_bin = alternate.join(bin.strip_prefix(&home).unwrap());
    call(&app, "tomcat.scan", json!({"dirs":[home,alternate]}));
    call(
        &app,
        "tomcatPreferences.save",
        json!({"selected":bin,"dirs":[home,alternate],"notes":{}}),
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
    let doc = call(&app, "tomcat.ext.documentTarget", json!({"bin":bin}));
    let server = Path::new(doc["directory"].as_str().unwrap()).join("conf/server.xml");
    let make = |id: u64, name: &str| {
        let base = root.join("站点 A & B").join(name);
        fs::create_dir_all(base.join("ROOT")).unwrap();
        fs::write(base.join("ROOT/index.html"), "first deployment").unwrap();
        json!({"id":id,"name":name,"root":base,"useSSL":true,"autoSSL":true,
            "port":{"tomcat":http,"tomcat_ssl":tls},"ssl":{"cert":"","key":""}})
    };
    let auto = make(1, "repair.test");
    let other = make(2, "sibling.test");
    let read = || call(&app, "tomcat.ext.sites", json!({}));
    let save = |catalog: &Value, action: &str, site: &Value| {
        call(
            &app,
            "tomcat.ext.saveSite",
            json!({"revision":catalog["revision"],"action":action,"site":site}),
        )
    };
    // The inline editor does an exact-case check. Site.ts then checks trimmed,
    // case-insensitive Tomcat names, before signing or stat-ing manual keys.
    let mut a = auto.clone();
    let mut b = other.clone();
    a["useSSL"] = json!(false);
    b["useSSL"] = json!(false);
    let first_plain = save(&read(), "add", &a);
    let both_plain = save(&first_plain, "add", &b);
    let prior = fs::read(&server).unwrap();
    let certs = profile.join("hosts/certificates");
    assert!(!certs.exists());
    for action in ["edit", "add"] {
        for auto_ssl in [true, false] {
            let mut conflict = other.clone();
            conflict["name"] = json!(" REPAIR.test ");
            conflict["autoSSL"] = json!(auto_ssl);
            if action == "add" {
                conflict["id"] = json!(3);
            }
            let err = app
                .request(
                    "tomcat.ext.saveSite",
                    &json!({
                        "revision":both_plain["revision"],"action":action,"site":conflict,
                        "trustCertificate":auto_ssl,"trustRepairs":true
                    })
                    .to_string(),
                )
                .unwrap_err();
            assert!(
                !certs.exists(),
                "duplicate {action} must not create a signing root"
            );
            assert!(
                err.message.contains(
                    "Tomcat hostname already belongs to another Tomcat site: repair.test"
                ),
                "{err}"
            );
            assert_eq!(read()["revision"], both_plain["revision"]);
            assert_eq!(fs::read(&server).unwrap(), prior);
        }
    }
    let removed = save(&both_plain, "del", &b);
    let before = save(&removed, "del", &a);
    let added = save(&before, "add", &auto);
    assert!(added["certificateRequest"].is_null() && added["certificateError"].is_null());
    let first = key_of(&added, 1);
    assert!(first.is_file());
    let same = save(&added, "edit", &auto);
    assert_eq!(key_of(&same, 1), first);
    let second = save(&same, "add", &other);
    let second_key = key_of(&second, 2);
    fs::remove_file(&first).unwrap();
    assert_eq!(read()["items"], second["items"]);
    assert!(!first.exists());
    let xml = fs::read(&server).unwrap();
    assert!(
        app.request(
            "tomcat.ext.saveSite",
            &json!({"revision":added["revision"],"action":"del","site":other}).to_string()
        )
        .is_err()
    );
    assert_eq!(fs::read(&server).unwrap(), xml);
    assert!(second_key.is_file());
    let deleted = save(&second, "del", &other);
    let repaired = key_of(&deleted, 1);
    assert!(!second_key.exists());
    assert!(repaired.is_file() && repaired != first);
    assert!(deleted["certificateRequest"].is_null() && deleted["certificateError"].is_null());
    assert!(
        !fs::read_to_string(&server)
            .unwrap()
            .contains("sibling.test")
    );
    fs::remove_file(&repaired).unwrap();
    assert_eq!(read()["revision"], deleted["revision"]);
    drop(sockets);
    let live = call(&app, "tomcat.start", json!({"bin":bin}));
    assert_eq!(live["state"], "running");
    assert!(live["pid"].as_u64().unwrap() > 1);
    let latest = read();
    let live_key = key_of(&latest, 1);
    assert_ne!(live_key, repaired);
    assert!(live_key.is_file());
    let until = Instant::now() + Duration::from_secs(20);
    while !local_http(http) {
        assert!(Instant::now() < until, "JVM did not serve repair.test");
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(
        call(&app, "tomcat.ext.trustDeployment", json!({"generation":0})),
        json!({})
    );
    #[cfg(windows)]
    {
        let confirm = || {
            call(
                &app,
                "tomcat.ext.trustDeployment",
                json!({"generation":live["generation"]}),
            )
        };
        let rejected = confirm();
        assert!(rejected["certificateRequest"].is_null());
        assert!(rejected["certificateError"].is_string(), "{rejected}");
        assert_eq!(confirm(), json!({}));
    }
    call(
        &app,
        "tomcatPreferences.save",
        json!({"selected":other_bin,"dirs":[home,alternate],"notes":{}}),
    );
    let reapply = save(&latest, "edit", &auto);
    assert_eq!(
        reapply["restart"],
        json!({"bin":bin,"generation":live["generation"]})
    );
    let next = call(&app, "tomcat.restartSaved", reapply["restart"].clone());
    assert_eq!(next["state"], "running");
    assert_eq!(next["bin"], live["bin"]);
    assert_ne!(next["generation"], live["generation"]);
    assert!(
        app.request("tomcat.restartSaved", &reapply["restart"].to_string())
            .is_err()
    );
    assert_eq!(
        call(&app, "tomcatPreferences.get", json!({}))["selected"],
        json!(other_bin)
    );
    assert!(local_http(http));
    let retired = save(&reapply, "del", &auto);
    assert!(retired["items"].as_array().unwrap().is_empty());
    assert_eq!(retired["restart"]["generation"], next["generation"]);
    assert!(live_key.is_file());
    let stopped = call(&app, "tomcat.stop", json!({}));
    assert_eq!(stopped["state"], "stopped");
    assert!(!live_key.exists());
    assert!(
        profile
            .join("hosts/certificates/authority/FlyEnv-Root-CA.crt")
            .is_file()
    );
    assert_eq!(fs::read(&classes).unwrap(), setup);
    assert_eq!(fs::read(&bin).unwrap(), launcher);
}
