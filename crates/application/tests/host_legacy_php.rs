#![cfg(unix)]

#[path = "support/caddy.rs"]
mod caddy_fixture;
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{env, fs, net::TcpListener, path::PathBuf, process::Command};

fn call(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}

#[test]
#[ignore = "requires FLYENV_TEST_SITE_FPM and FLYENV_TEST_SITE_CADDY"]
fn inherited_php_uses_one_verified_minor_and_preserves_the_registration() {
    let work = tempfile::tempdir().unwrap();
    let root = work.path().canonicalize().unwrap();
    let data = root.join("data");
    let site = root.join("site");
    fs::create_dir(&site).unwrap();
    fs::write(
        site.join("probe.php"),
        "<?php echo PHP_VERSION . ':' . PHP_SAPI;",
    )
    .unwrap();
    let reservations: Vec<_> = (0..3)
        .map(|_| TcpListener::bind(("127.0.0.1", 0)).unwrap())
        .collect();
    let ports: Vec<_> = reservations
        .iter()
        .map(|l| l.local_addr().unwrap().port())
        .collect();
    drop(reservations);
    let fpm = PathBuf::from(env::var_os("FLYENV_TEST_SITE_FPM").unwrap())
        .canonicalize()
        .unwrap();
    let caddy = PathBuf::from(env::var_os("FLYENV_TEST_SITE_CADDY").unwrap())
        .canonicalize()
        .unwrap();
    let version = String::from_utf8(
        Command::new(&fpm)
            .args(["-n", "-v"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let version = version
        .lines()
        .find(|l| l.starts_with("PHP "))
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap();
    let minor: u32 = version
        .split('.')
        .take(2)
        .collect::<String>()
        .parse()
        .unwrap();
    let original = json!([{"id":231,"type":"php","name":"legacy.test","alias":"","root":site,
        "port":{"nginx":ports[0],"nginx_ssl":443,"caddy":ports[1]},
        "useSSL":false, "phpVersion":minor, "phpVersionFull":version,"mark":"unchanged"}]);
    let app = AppContext::open(data.clone()).unwrap();
    assert_eq!(call(&app, "hosts.ext.sites", json!({}))["items"], json!([]));
    call(
        &app,
        "caddy.scan",
        json!({"dirs":[caddy.parent().unwrap()]}),
    );
    let mut prefs = call(&app, "caddyPreferences.get", json!({}));
    prefs["selected"] = json!(caddy);
    call(&app, "caddyPreferences.save", prefs);
    let ports_config = call(&app, "caddy.configRead", json!({}));
    call(
        &app,
        "caddy.configSave",
        json!({"revision":ports_config["revision"],
        "text":caddy_fixture::http_site(&ports_config,ports[2])}),
    );
    let file = data.join("hosts/host.json");
    let bytes = serde_json::to_vec_pretty(&original).unwrap();
    fs::write(&file, &bytes).unwrap();

    let saved = call(&app, "hosts.ext.sites", json!({}));
    assert_eq!(saved["items"][0]["phpVersion"], minor);
    assert!(saved["items"][0]["phpBin"].is_null());
    assert!(saved["items"][0].get("frankenphpPort").is_none());
    assert_eq!(fs::read(&file).unwrap(), bytes);
    let mut php_dirs = vec![fpm.parent().unwrap().to_owned()];
    let list = |mode: &str, dirs: &[PathBuf]| {
        call(
            &app,
            "application.installed",
            json!({"mode":mode,"targets":[{"module":"php","dirs":dirs}]}),
        )
    };
    assert_eq!(list("cached", &php_dirs)[0]["state"], "unscanned");
    let update_dirs = |dirs: &[PathBuf]| {
        let mut prefs = call(&app, "phpPreferences.get", json!({}));
        prefs["dirs"] = json!(dirs);
        call(&app, "phpPreferences.save", prefs);
    };
    update_dirs(&php_dirs);
    let cold = app
        .request("caddy.start", &json!({"bin":caddy}).to_string())
        .unwrap_err();
    assert!(cold.message.contains("Refresh the PHP-FPM list"), "{cold}");
    assert_eq!(list("cached", &php_dirs)[0]["state"], "unscanned");
    assert!(
        call(&app, "php.ext.serviceStatuses", json!({}))
            .as_array()
            .unwrap()
            .is_empty()
    );

    assert_eq!(list("load", &php_dirs)[0]["state"], "ready");
    let mut missing = original.clone();
    missing[0]["phpVersion"] = 999.into();
    fs::write(&file, serde_json::to_vec(&missing).unwrap()).unwrap();
    let unavailable = app
        .request("caddy.check", &json!({"bin":caddy}).to_string())
        .unwrap_err();
    assert!(
        unavailable
            .message
            .contains("No verified PHP-FPM installation matches legacy PHP 999"),
        "{unavailable}"
    );
    fs::write(&file, &bytes).unwrap();
    call(&app, "php.startVersion", json!({"bin":fpm}));
    let started = call(&app, "caddy.start", json!({"bin":caddy}));
    let request = || {
        let out = Command::new("/usr/bin/curl")
            .args([
                "--noproxy",
                "*",
                "--max-time",
                "5",
                "--resolve",
                &format!("legacy.test:{}:127.0.0.1", ports[1]),
                "-sS",
                &format!("http://legacy.test:{}/probe.php", ports[1]),
            ])
            .output()
            .unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap()
    };
    assert_eq!(request(), format!("{version}:fpm-fcgi"));
    assert_eq!(fs::read(&file).unwrap(), bytes);

    let second = root.join("other-php/sbin");
    fs::create_dir_all(&second).unwrap();
    fs::copy(&fpm, second.join("php-fpm")).unwrap();
    php_dirs.push(second);
    update_dirs(&php_dirs);
    assert_eq!(list("refresh", &php_dirs)[0]["state"], "ready");
    let ambiguous = call(&app, "hosts.ext.applySites", json!({}));
    assert!(
        ambiguous["applyError"]
            .as_str()
            .unwrap()
            .contains("Multiple verified PHP-FPM installations"),
        "{ambiguous}"
    );
    assert_eq!(call(&app, "caddy.status", json!({}))["pid"], started["pid"]);
    assert_eq!(request(), format!("{version}:fpm-fcgi"));
    assert_eq!(fs::read(&file).unwrap(), bytes);

    // An older editor omits the new field when saving an unrelated change.
    let mut draft = saved["items"][0].clone();
    let id = draft.as_object_mut().unwrap().remove("id").unwrap();
    draft.as_object_mut().unwrap().remove("phpVersion");
    draft["alias"] = "alias.legacy.test".into();
    let edit = |revision: &Value, draft: &Value| {
        call(
            &app,
            "hosts.ext.saveSite",
            json!({"revision":revision,"id":id,"site":draft}),
        )
    };
    let changed = edit(&saved["revision"], &draft);
    let disk: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(disk[0]["phpVersion"], minor);
    assert_eq!(disk[0]["phpVersionFull"], version);
    assert_eq!(disk[0]["mark"], "unchanged");
    assert!(disk[0]["port"].get("frankenphp").is_none());
    draft["phpBin"] = json!(fpm);
    let pinned = edit(&changed["revision"], &draft);
    assert!(pinned["applyError"].is_null(), "{pinned}");
    assert_eq!(request(), format!("{version}:fpm-fcgi"));
    draft["phpBin"] = Value::Null;
    draft["phpVersion"] = 0.into();
    let static_site = edit(&pinned["revision"], &draft);
    assert!(static_site["applyError"].is_null(), "{static_site}");
    let disk: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert!(disk[0].get("phpVersion").is_none() && disk[0].get("phpVersionFull").is_none());
    assert!(disk[0]["phpBin"].is_null());
    let response = Command::new("/usr/bin/curl")
        .args([
            "--noproxy",
            "*",
            "--max-time",
            "5",
            "--resolve",
            &format!("legacy.test:{}:127.0.0.1", ports[1]),
            "-sS",
            "-o",
            "/dev/null",
            "-w",
            "%{http_code}",
            &format!("http://legacy.test:{}/probe.php", ports[1]),
        ])
        .output()
        .unwrap();
    assert_eq!(response.stdout, b"404");
}
