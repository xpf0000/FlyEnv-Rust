//! Real servers, a real systemd service and the ordinary application routes.
//! These ignored tests may only touch the disposable offline guest.
use super::AppContext;
use serde_json::{Value, json};
use std::{
    fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    time::Duration,
};

fn guest() -> AppContext {
    assert_eq!(
        fs::read_to_string("/run/flyenv-isolated").unwrap(),
        "VIRTUAL_ONLY\n"
    );
    assert_eq!(
        fs::read_to_string("/etc/hostname").unwrap(),
        "helper-test\n"
    );
    assert!(
        fs::read_to_string("/proc/self/status")
            .unwrap()
            .contains("Uid:\t1000\t1000\t1000\t1000")
    );
    AppContext::open("/home/fly/Data".into()).unwrap()
}

fn call(app: &AppContext, route: &str, args: Value) -> Value {
    let output = app
        .request(route, &args.to_string())
        .unwrap_or_else(|e| panic!("{route} {e:?}"));
    serde_json::from_str(&output).unwrap()
}

fn select(app: &AppContext, engine: &str, bin: &str) {
    let dir = Path::new(bin).parent().unwrap();
    let dirs = json!([if engine == "tomcat" {
        dir.parent().unwrap()
    } else {
        dir
    }]);
    let list = call(
        app,
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":engine,"dirs":dirs}]}),
    );
    assert!(
        list[0]["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["bin"] == bin),
        "{list}"
    );
    call(
        app,
        &format!("{engine}Preferences.save"),
        json!({"selected":bin,"dirs":dirs,"notes":{}}),
    );
}

#[test]
#[ignore = "runs before enrollment in the offline guest only"]
fn linux_before_install_preserves_ordinary_and_failed_start() {
    let app = guest();
    // A manual edit goes through the same installation prompt as the original
    // host.readHosts even when local file permissions would allow a read.
    let route = "hosts.ext.systemHostsPreview";
    assert!(fs::read("/etc/hosts").is_ok());
    let read = app.request(route, r#"{"manual":true}"#).unwrap_err();
    assert_eq!(read.code, "helperUnavailable");
    assert_eq!(read.cause_code, Some("helper_key_missing"));
    assert_eq!(
        app.request(route, r#"{"manual":true,"path":"/etc/profile"}"#)
            .unwrap_err()
            .code,
        "argument"
    );
    assert_eq!(
        app.request("settings.helperCheck", "{}").unwrap_err().code,
        "helper_key_missing"
    );
    assert_eq!(
        app.request("hosts.ext.syncSiteHosts", "{}")
            .unwrap_err()
            .code,
        "helperUnavailable"
    );
    for (port, code) in [("81", "helperUnavailable"), ("65536", "argument")] {
        assert_eq!(
            app.request("tools.ext.getPortPids", &json!({"port":port}).to_string())
                .unwrap_err()
                .code,
            code
        );
    }
    assert!(
        fs::read_to_string("/etc/hosts")
            .unwrap()
            .lines()
            .eq(["127.0.0.1 localhost"])
    );
    let bin = "/usr/sbin/nginx";
    select(&app, "nginx", bin);
    for port in [81, 18088] {
        let config = call(&app, "nginx.configRead", json!({}));
        let text = include_str!("../../../modules/nginx/src/nginx.conf")
            .replace(":18088", &format!(":{port}"));
        call(
            &app,
            "nginx.configSave",
            json!({"text":text,"revision":config["revision"]}),
        );
        let result = app.request("nginx.start", &json!({"bin":bin}).to_string());
        if port == 81 {
            assert_eq!(result.unwrap_err().code, "helperUnavailable");
            assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
            let current = call(&app, "nginx.status", json!({}));
            assert!(
                current["pid"].is_null() && current["state"] != "starting",
                "{current}"
            );
        } else {
            assert_eq!(
                serde_json::from_str::<Value>(&result.unwrap()).unwrap()["state"],
                "running"
            );
            call(&app, "nginx.stop", json!({}));
        }
        assert!(!Path::new("/etc/flyenv-helper/policy.json").exists());
    }
    app.shutdown().unwrap();
}

#[test]
#[ignore = "isolated RAM guest with root-only hosts and a signed Helper"]
fn linux_private_manual_hosts() {
    let app = guest();
    let route = "hosts.ext.systemHostsPreview";
    assert_eq!(
        fs::read("/etc/hosts").unwrap_err().kind(),
        std::io::ErrorKind::PermissionDenied
    );
    assert_eq!(app.request(route, "{}").unwrap_err().code, "permission");
    let read = || call(&app, route, json!({"manual":true}));
    let initial = read();
    let bytes = "127.0.0.1 localhost\n";
    assert_eq!(initial["content"], bytes);
    let prepare = |before: &Value, text: &str| {
        call(
            &app,
            "hosts.ext.prepareSystemHosts",
            json!({"action":"replace","digest":before["digest"],"content":text}),
        )
    };
    let apply = |plan: &Value| {
        call(
            &app,
            "hosts.ext.commitSystemHosts",
            json!({"id":plan["id"]}),
        )
    };
    let edit = "127.0.0.1 localhost\n# manual guest\n";
    let plan = prepare(&initial, edit);
    assert_eq!(plan["path"], "/etc/hosts");
    assert_eq!(apply(&plan)["changed"], true);
    assert!(
        app.request(
            "hosts.ext.commitSystemHosts",
            &json!({"id":plan["id"]}).to_string()
        )
        .is_err()
    );
    let saved = read();
    assert_eq!(saved["content"], edit);
    assert_ne!(saved["digest"], initial["digest"]);
    assert_eq!(apply(&prepare(&saved, edit))["changed"], false);
    let stale = app
        .request(
            "hosts.ext.prepareSystemHosts",
            &json!({"action":"replace","digest":initial["digest"],"content":bytes}).to_string(),
        )
        .unwrap_err();
    assert_eq!(stale.code, "hostsChanged");
    assert_eq!(stale.message, "hosts changed; reload before saving");
    assert_eq!(apply(&prepare(&saved, bytes))["changed"], true);
    assert_eq!(read()["digest"], initial["digest"]);
    assert!(fs::read("/etc/hosts").is_err());
    assert!(!Path::new("/home/fly/Data/hosts/host.json").exists());
    app.shutdown().unwrap();
    println!("Root-only hosts signed read, replace, unchanged, stale and restored");
}

fn http(port: u16) -> String {
    let mut client = TcpStream::connect(("127.0.0.1", port)).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    client
        .write_all(b"GET / HTTP/1.0\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
        .unwrap();
    let mut bytes = Vec::new();
    client.read_to_end(&mut bytes).unwrap();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn run(engine: &str, bin: &str, port: u16) {
    let app = guest();
    select(&app, engine, bin);
    if engine == "apache" {
        // The provider writes its private initial documents on first use.
        let occupied = TcpListener::bind(("127.0.0.1", 18089)).unwrap();
        let error = app
            .request("apache.start", &json!({"bin":bin}).to_string())
            .unwrap_err();
        assert_eq!(error.code, "listen", "{error:?}");
        drop(occupied);
    }
    let config = call(&app, &format!("{engine}.configRead"), json!({}));
    if engine == "tomcat" {
        let profile = Path::new(config["path"].as_str().unwrap())
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        assert!(profile.starts_with("/home/fly/Data/tomcat"));
        let site = profile.join("webapps/ROOT");
        fs::create_dir_all(&site).unwrap();
        fs::write(site.join("index.html"), "hello from tomcat").unwrap();
    }
    let options = if engine == "frankenphp" {
        "admin off\n\tfrankenphp"
    } else {
        "admin off\n\tauto_https off"
    };
    let text = match engine {
        "apache" => format!("Listen 127.0.0.1:{port}\nLogLevel info\n"),
        "tomcat" => config["text"]
            .as_str()
            .unwrap()
            .replace("port=\"8080\"", &format!("port=\"{port}\"")),
        _ => format!(
            "{{\n\t{options}\n}}\nhttp://127.0.0.1:{port} {{\n\tbind 127.0.0.1\n\trespond \"hello from {engine}\"\n}}\n"
        ),
    };
    call(
        &app,
        &format!("{engine}.configSave"),
        json!({"text":text,"revision":config["revision"]}),
    );
    let state = call(&app, &format!("{engine}.start"), json!({"bin":bin}));
    assert_eq!(state["state"], "running", "{state}");
    let pid = state["pid"].as_u64().unwrap();
    let info = fs::read_to_string(format!("/proc/{pid}/status")).unwrap();
    assert!(info.contains("Uid:\t1000\t1000\t1000\t1000\n"), "{info}");
    assert!(info.contains("CapEff:\t0000000000000400\n"), "{info}");
    let response = http(port);
    super::port_includes(&app, port, pid);
    assert!(
        response
            .lines()
            .next()
            .is_some_and(|s| s.starts_with("HTTP/") && s.contains(" 200 ")),
        "{response}"
    );
    match engine {
        "caddy" | "frankenphp" => assert!(
            response.contains(&format!("hello from {engine}")),
            "{response}"
        ),
        "apache" => assert!(response.contains("FlyEnv Apache"), "{response}"),
        "tomcat" => assert!(response.contains("hello from tomcat"), "{response}"),
        _ => unreachable!(),
    }
    println!(
        "{engine} uid=1000 CapEff=0400 port={port} {}",
        response.lines().next().unwrap()
    );
    assert_eq!(
        call(&app, &format!("{engine}.stop"), json!({}))["state"],
        "stopped"
    );
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
    app.shutdown().unwrap();
}

#[test]
#[ignore = "requires Debian Apache in the private guest"]
fn linux_guest_apache_http() {
    run("apache", "/usr/sbin/apache2", 83);
}
#[test]
#[ignore = "requires official Caddy in the private guest"]
fn linux_guest_caddy_http() {
    run("caddy", "/usr/local/bin/caddy", 84);
}
#[test]
#[ignore = "requires the official FrankenPHP build in the private guest"]
fn linux_guest_frankenphp_http() {
    run("frankenphp", "/usr/local/bin/frankenphp", 85);
}
#[test]
#[ignore = "requires Debian Tomcat and OpenJDK in the private guest"]
fn linux_guest_tomcat_http() {
    run("tomcat", "/usr/share/tomcat10/bin/catalina.sh", 86);
}

#[test]
#[ignore = "exercises the real startup, post-install and preference commands only in the disposable guest"]
fn linux_guest_hosts_startup_and_switches() {
    let initial = guest();
    let home = Path::new("/home/fly/Data");
    let registry = home.join("hosts/host.json");
    let prefs = home.join("site-network.json");
    assert!(!registry.exists() && !prefs.exists());
    let current = || fs::read_to_string("/etc/hosts").unwrap();
    let base = current();
    let row = json!([{"id":1,"name":"switches.test","alias":"localhost alias.switches.test"}]);
    fs::write(&registry, row.to_string()).unwrap();
    initial.shutdown().unwrap();
    drop(initial);
    let app = guest();
    let status = || call(&app, "hosts.ext.siteDnsStatus", json!({}));
    let ready = status();
    assert_eq!(current(), base, "opening and reading must not publish");
    assert_eq!(ready["writeHosts"], true);
    assert_eq!(ready["ipv6"], true);
    assert_eq!(ready["enabled"], false);
    assert!(
        app.request("hosts.ext.syncSiteHosts", r#"{"path":"/tmp/other"}"#)
            .is_err()
    );
    assert_eq!(call(&app, "hosts.ext.syncSiteHosts", json!({})), true);
    let published = current();
    assert!(published.contains("127.0.0.1     switches.test"));
    assert!(published.contains("::1     alias.switches.test"));
    assert!(!published.contains("::1     localhost"));
    let settings = |state: &Value, write: bool, ipv6: bool| json!({"revision":state["revision"],"enabled":false,"writeHosts":write,"ipv6":ipv6});
    let route = "hosts.ext.configureSiteDns";
    let ipv4 = call(&app, route, settings(&ready, true, false));
    assert_eq!(ipv4["ipv6"], false);
    assert!(current().contains("127.0.0.1     switches.test"));
    assert!(!current().contains("::1     switches.test"));
    assert!(
        app.request(route, &settings(&ready, false, false).to_string())
            .is_err()
    );
    let off = call(&app, route, settings(&ipv4, false, false));
    assert_eq!(off["writeHosts"], false);
    assert_eq!(current(), base);
    assert_eq!(call(&app, "hosts.ext.syncAfterHelper", json!({})), true);
    assert_eq!(current(), base);
    app.shutdown().unwrap();
    drop(app);
    let app = guest();
    let state = call(&app, "hosts.ext.siteDnsStatus", json!({}));
    assert_eq!(state["writeHosts"], false);
    assert_eq!(state["ipv6"], false);
    let on = call(&app, route, settings(&state, true, true));
    assert_eq!(on["writeHosts"], true);
    assert_eq!(current(), published);
    app.shutdown().unwrap();
    assert_eq!(current(), base);
    fs::remove_file(registry).unwrap();
    fs::remove_file(prefs).unwrap();
}

#[test]
#[ignore = "requires a fresh CA store after the ordinary site test in the disposable Debian guest"]
fn linux_isolated_tomcat_certificate() {
    tomcat_certificate("save");
}

#[test]
#[ignore = "requires an empty CA store in the disposable Debian guest"]
fn linux_isolated_tomcat_sibling() {
    tomcat_certificate("sibling");
}

#[test]
#[ignore = "requires an empty CA store in the disposable Debian guest"]
fn linux_isolated_tomcat_launch() {
    tomcat_certificate("launch");
}

fn tomcat_certificate(origin: &str) {
    use std::{os::unix::fs::MetadataExt, process::Command};
    let app = guest();
    let root = Path::new("/home/fly/Data");
    let anchor = Path::new("/usr/local/share/ca-certificates/FlyEnv-Root-CA.crt");
    let original = fs::read("/run/flyenv-public-ca-fixture").unwrap();
    assert!(!anchor.try_exists().unwrap());
    let bin = "/usr/share/tomcat10/bin/catalina.sh";
    select(&app, "tomcat", bin);
    let project = root.join("tomcat-auto-test");
    fs::create_dir_all(project.join("ROOT")).unwrap();
    fs::write(project.join("ROOT/index.html"), "tomcat tls fixture").unwrap();
    let before = call(&app, "tomcat.ext.sites", json!({}));
    let mut site = json!({"id":9241,"name":"helper-tomcat.test","useSSL":true,"autoSSL":true,
        "root":project,"port":{"tomcat":18881,"tomcat_ssl":18447}});
    let save = |before: &Value, op: &str, site: &Value, trust: bool| {
        call(
            &app,
            "tomcat.ext.saveSite",
            json!({"action":op,"trustCertificate":trust,"site":site,"revision":before["revision"]}),
        )
    };
    let private = save(&before, "add", &site, false);
    assert!(!anchor.exists());
    let same = save(&private, "edit", &site, true);
    assert_eq!(same["items"], private["items"]);
    assert!(!anchor.exists());
    site["name"] = json!("tomcat-trust.test");
    let saved = save(&same, "edit", &site, origin == "save");
    assert_eq!(saved["certificateError"], Value::Null, "{saved}");
    if origin == "save" {
        assert_eq!(fs::read(anchor).unwrap(), original);
    } else {
        assert!(!anchor.exists());
    }
    let imported = anchor.metadata().ok().map(|m| m.ino());
    let again = save(&saved, "edit", &site, true);
    assert_eq!(saved["items"], again["items"]);
    let find = |catalog: &Value| {
        catalog["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == 9241)
            .unwrap()
            .clone()
    };
    let key = find(&again)["ssl"]["key"].as_str().unwrap().to_owned();
    assert!(Path::new(&key).starts_with(root.join("hosts/certificates/sites/9241")));
    if origin == "sibling" {
        let mut other = site.clone();
        other["name"] = json!("tomcat-sibling.test");
        other["id"] = json!(9242);
        other["root"] = json!(root.join("tomcat-sibling-test"));
        fs::create_dir_all(root.join("tomcat-sibling-test/ROOT")).unwrap();
        let added = save(&again, "add", &other, false);
        fs::remove_file(&key).unwrap();
        assert!(!anchor.exists());
        let deleted = call(
            &app,
            "tomcat.ext.saveSite",
            json!({"action":"del",
            "revision":added["revision"],"site":other,"trustRepairs":true}),
        );
        assert_eq!(deleted["certificateError"], Value::Null, "{deleted}");
        assert_ne!(find(&deleted)["ssl"]["key"], key);
        assert_eq!(fs::read(anchor).unwrap(), original);
    } else {
        fs::remove_file(&key).unwrap();
    }
    let live = call(&app, "tomcat.start", json!({"bin":bin}));
    let confirm = |generation: Value| {
        call(
            &app,
            "tomcat.ext.trustDeployment",
            json!({"generation":generation}),
        )
    };
    assert_eq!(confirm(json!(0)), json!({}));
    if origin == "launch" {
        assert!(!anchor.exists());
    }
    assert_eq!(confirm(live["generation"].clone()), json!({}));
    assert_eq!(fs::read(anchor).unwrap(), original);
    let inode = anchor.metadata().unwrap().ino();
    if let Some(first) = imported {
        assert_eq!(inode, first);
    }
    assert_eq!(confirm(live["generation"].clone()), json!({}));
    let repaired = call(&app, "tomcat.ext.sites", json!({}));
    assert_ne!(find(&repaired)["ssl"]["key"], key);
    let response = Command::new("/usr/bin/curl")
        .args([
            "--disable",
            "--noproxy",
            "*",
            "--silent",
            "--show-error",
            "--fail",
            "--max-time",
            "20",
            "--resolve",
            "tomcat-trust.test:18447:127.0.0.1",
            "https://tomcat-trust.test:18447/index.html",
        ])
        .output()
        .unwrap();
    call(&app, "tomcat.stop", json!({}));
    assert!(
        response.status.success(),
        "{}",
        String::from_utf8_lossy(&response.stderr)
    );
    assert_eq!(response.stdout, b"tomcat tls fixture");
    assert_eq!(anchor.metadata().unwrap().ino(), inode);
    save(&repaired, "del", &site, false);
    app.shutdown().unwrap();
    println!("Tomcat SNI verified with system trust after automatic repair ({origin})");
}
