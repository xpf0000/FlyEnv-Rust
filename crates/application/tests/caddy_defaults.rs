#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

fn call(app: &AppContext, method: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(&format!("caddy.{method}"), &args.to_string())
            .unwrap(),
    )
    .unwrap()
}
fn expected(root: &Path) -> String {
    include_str!("../../modules/caddy/src/Caddyfile")
        .replace("##SSL_ROOT##", root.join("caddy/ssl").to_str().unwrap())
        .replace(
            "##LOG_FILE##",
            root.join("caddy/caddy.log").to_str().unwrap(),
        )
        .replace("##VHOST-DIR##", root.join("vhost/caddy").to_str().unwrap())
}
#[test]
fn only_missing_main_initializes_the_pair() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap().join("data with 空格");
    let app = AppContext::open(root.clone()).unwrap();
    let dir = root.join("caddy");
    let main = dir.join("Caddyfile");
    let backup = dir.join("Caddyfile.default");
    call(&app, "status", json!({}));
    assert!(!main.exists() && !backup.exists() && !dir.join("ssl").exists());
    fs::write(&backup, "obsolete").unwrap();
    std::thread::scope(|s| {
        let task = s.spawn(|| call(&app, "configDefault", json!({})));
        assert_eq!(call(&app, "configRead", json!({}))["text"], expected(&root));
        assert_eq!(task.join().unwrap(), expected(&root));
    });
    assert!(dir.join("ssl").is_dir() && !dir.join("www").exists());
    assert_eq!(fs::read(&backup).unwrap(), fs::read(&main).unwrap());
    fs::remove_file(&backup).unwrap();
    fs::write(&main, "").unwrap();
    assert_eq!(call(&app, "configRead", json!({}))["text"], "");
    assert!(call(&app, "configDefault", json!({})).is_null());
    assert!(!backup.exists());
    fs::write(&backup, "custom default").unwrap();
    assert_eq!(call(&app, "configDefault", json!({})), "custom default");
    let read = call(&app, "configRead", json!({}));
    call(
        &app,
        "configSave",
        json!({"text":"# manual","revision":read["revision"]}),
    );
    assert_eq!(fs::read_to_string(&backup).unwrap(), "custom default");
    fs::remove_file(&main).unwrap();
    fs::remove_file(&backup).unwrap();
    let outside = root.join("protected");
    fs::write(&outside, "protected").unwrap();
    std::os::unix::fs::symlink(&outside, &backup).unwrap();
    assert!(app.request("caddy.configRead", "{}").is_err());
    assert!(!main.exists());
    assert_eq!(fs::read_to_string(outside).unwrap(), "protected");
    fs::remove_file(&backup).unwrap();
    // Force rename of the second staged file to fail after publishing the main.
    fs::write(&backup, "old").unwrap();
    let flags = |flag| {
        Command::new("chflags")
            .arg(flag)
            .arg(&backup)
            .status()
            .unwrap()
            .success()
    };
    assert!(flags("uchg"));
    let result = app.request("caddy.configRead", "{}");
    assert!(flags("nouchg"));
    assert!(result.is_err());
    assert_eq!(fs::read_to_string(&main).unwrap(), expected(&root));
    drop(app);
    let app = AppContext::open(root.clone()).unwrap();
    assert_eq!(call(&app, "configDefault", json!({})), "old");
    fs::write(
        dir.join("preferences.json"),
        json!({"selected":root.join("missing/caddy"),"dirs":[],"notes":{}}).to_string(),
    )
    .unwrap();
    let current = call(&app, "configRead", json!({}));
    call(
        &app,
        "configSave",
        json!({"text":"# stale selection","revision":current["revision"]}),
    );
    assert_eq!(fs::read_to_string(&main).unwrap(), "# stale selection");
    fs::remove_file(&main).unwrap();
    assert_eq!(call(&app, "configRead", json!({}))["text"], expected(&root));
}

#[test]
#[ignore = "requires real Caddy binaries in FLYENV_TEST_CADDY_BINS"]
fn start_without_visiting_config_and_import_a_real_site() {
    for bin in std::env::split_paths(&std::env::var_os("FLYENV_TEST_CADDY_BINS").unwrap()) {
        let bin = bin.canonicalize().unwrap();
        let temp = tempfile::tempdir().unwrap();
        let root = temp
            .path()
            .canonicalize()
            .unwrap()
            .join("private root 空格");
        let app = AppContext::open(root.clone()).unwrap();
        let dir = root.join("caddy");
        let main = dir.join("Caddyfile");
        call(&app, "scan", json!({"dirs":[bin.parent().unwrap()]}));
        assert!(!main.exists());
        let start = || call(&app, "startVersion", json!({"bin":bin}));
        let live = start();
        assert_eq!(live["state"], "running");
        let pid = live["pid"].as_u64().unwrap().to_string();
        assert_eq!(fs::read_to_string(&main).unwrap(), expected(&root));
        assert!(root.join("vhost/caddy").is_dir());
        let run = fs::read_dir(dir.join("runtime"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(
            fs::read_to_string(run.join("engine.pid")).unwrap().trim(),
            pid
        );
        let config: Value =
            serde_json::from_slice(&fs::read(run.join("caddy.json")).unwrap()).unwrap();
        assert_eq!(config["admin"]["disabled"], true);
        assert!(config.pointer("/apps/http").is_none());
        assert!(
            Command::new("ps")
                .args(["-p", &pid, "-o", "command="])
                .output()
                .unwrap()
                .stdout
                .windows(10)
                .any(|s| s == b"caddy.json")
        );
        assert!(
            Command::new("lsof")
                .args(["-anP", "-p", &pid, "-iTCP", "-sTCP:LISTEN"])
                .output()
                .unwrap()
                .stdout
                .is_empty()
        );
        println!(
            "empty template {} pid={pid}, no TCP listener",
            bin.display()
        );
        call(&app, "stop", json!({}));
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        fs::write(
            root.join("vhost/caddy/proof.conf"),
            format!("http://custom.test:{port} {{\n bind 127.0.0.1\n respond imported\n}}\n"),
        )
        .unwrap();
        let docs = root.join("public");
        fs::create_dir_all(&docs).unwrap();
        fs::write(docs.join("index.html"), "managed").unwrap();
        let hosts = |method: &str, args: Value| -> Value {
            serde_json::from_str(
                &app.request(&format!("hosts.ext.{method}"), &args.to_string())
                    .unwrap(),
            )
            .unwrap()
        };
        let saved = hosts(
            "saveSite",
            json!({"revision":hosts("sites",json!({}))["revision"], "site":{
                "name":"chosen.test","alias":"","root":docs,"httpPort":19234,"httpsPort":443,
                "useSsl":false,"cert":"","key":"","caddyPort":port,"phpBin":null
            }}),
        );
        let id = saved["items"][0]["id"].as_str().unwrap();
        let managed = || {
            Command::new("curl")
                .args([
                    "--noproxy",
                    "*",
                    "-fsS",
                    "--max-time",
                    "3",
                    "-H",
                    "Host: chosen.test",
                    &format!("http://127.0.0.1:{port}"),
                ])
                .output()
                .unwrap()
                .stdout
        };
        let next = start();
        assert_ne!(next["pid"], live["pid"]);
        let reply = Command::new("curl")
            .args([
                "--noproxy",
                "*",
                "-fsS",
                "-H",
                "Host: custom.test",
                "--max-time",
                "3",
                &format!("http://127.0.0.1:{port}"),
            ])
            .output()
            .unwrap();
        assert_eq!(reply.stdout, b"imported");
        assert_eq!(managed(), b"managed");
        call(&app, "stop", json!({}));
        assert_eq!(fs::read_to_string(&main).unwrap(), expected(&root));
        assert_eq!(
            fs::read(&main).unwrap(),
            fs::read(dir.join("Caddyfile.default")).unwrap()
        );
        let override_file = root.join(format!("vhost/caddy/{id}.conf"));
        fs::write(
            &override_file,
            format!("http://chosen.test:{port} {{\n bind 127.0.0.1\n respond existing\n}}\n"),
        )
        .unwrap();
        start();
        assert_eq!(managed(), b"existing");
        call(&app, "stop", json!({}));
        fs::remove_file(override_file).unwrap();
        let disabled = expected(&root).replace("import ", "# import ");
        fs::write(&main, &disabled).unwrap();
        assert_eq!(start()["state"], "running");
        assert!(managed().is_empty());
        assert!(std::net::TcpListener::bind(("127.0.0.1", port)).is_ok());
        call(&app, "stop", json!({}));
        assert_eq!(fs::read_to_string(&main).unwrap(), disabled);
        println!(
            "custom and managed sites on {port}, existing ID wins, commented import disabled both"
        );
    }
}
