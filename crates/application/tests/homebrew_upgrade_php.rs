//! Two real PHP-FPM pools in a private Cellar, a scripted brew and the managed PTY.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    process::Command,
    thread,
    time::{Duration, Instant},
};

const BREW: &str = r#"#!/bin/sh
set -eu
root=${0%/bin/brew}
case "$*" in
    --prefix) echo "$root" ;;
    --cellar) echo "$root/Cellar" ;;
    'info --json --formula nginx') cat "$root/catalog" ;;
    'info --json=v2 --formula homebrew/core/nginx') cat "$root/one" ;;
    'outdated --json=v2 --formula homebrew/core/nginx') echo '{"formulae":[{"name":"nginx"}]}' ;;
    'info --json=v2 --installed --formula') cat "$root/installed" ;;
    'upgrade --formula --verbose homebrew/core/nginx')
        echo "$*" >> "$root/submissions"
        test -t 0 && test -t 1 || exit 11
        test "$HOMEBREW_NO_INSTALL_CLEANUP" = 1
        if /bin/ps -p "$(cat "$root/target")" >/dev/null; then exit 12; fi
        /bin/ps -p "$(cat "$root/other")" >/dev/null
        echo 'Continue?'
        touch "$root/ready"
        IFS= read -r answer
        test "$answer" = y ;;
    *) echo "Unexpected brew arguments: $*" >&2; exit 13 ;;
esac
"#;

#[test]
#[ignore = "Set FLYENV_TEST_PHP_FPM to a local PHP-FPM executable"]
fn upgrade_stops_only_the_confirmed_reverse_dependent_pool() {
    const CHILD: &str = "FLYENV_BREW_UPGRADE_PHP_CHILD";
    let Some(root) = env::var_os(CHILD) else {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        fs::create_dir(root.join("bin")).unwrap();
        let brew = root.join("bin/brew");
        fs::write(&brew, BREW).unwrap();
        fs::set_permissions(&brew, fs::Permissions::from_mode(0o700)).unwrap();
        let status = Command::new(env::current_exe().unwrap())
            .args([
                "--ignored",
                "--nocapture",
                "--exact",
                "upgrade_stops_only_the_confirmed_reverse_dependent_pool",
            ])
            .env(CHILD, &root)
            .env("HOME", &root)
            .env("TMPDIR", &root)
            .env("FLYENV_POC_HOME", root.join("data"))
            .env("FLYENV_DATA_ROOT", root.join("legacy"))
            .env("HOMEBREW_PREFIX", &root)
            .env("HOMEBREW_CELLAR", root.join("Cellar"))
            .env("PHPRC", "/dev/null")
            .env("PHP_INI_SCAN_DIR", "")
            .env("PATH", format!("{}/bin:/usr/bin:/bin", root.display()))
            .status()
            .unwrap();
        assert!(status.success());
        return;
    };
    let root = PathBuf::from(root);
    let brew = root.join("bin/brew");
    assert_eq!(fs::read_to_string(&brew).unwrap(), BREW);
    let source = PathBuf::from(env::var_os("FLYENV_TEST_PHP_FPM").unwrap());
    let banner = Command::new(&source).args(["-n", "-v"]).output().unwrap();
    assert!(banner.status.success());
    let text = String::from_utf8(banner.stdout).unwrap();
    assert!(text.contains("(fpm-fcgi)"));
    let version = text.split_whitespace().nth(1).unwrap();
    assert!(version.bytes().all(|b| b.is_ascii_digit() || b == b'.'));
    let cellar = root.join("Cellar");
    let keg = |name: &str, release: &str| {
        let dir = cellar.join(name).join(release);
        fs::create_dir_all(dir.join("sbin")).unwrap();
        fs::write(
            dir.join("INSTALL_RECEIPT.json"),
            r#"{"source":{"tap":"homebrew/core"}}"#,
        )
        .unwrap();
        dir
    };
    keg("nginx", "1.27.5");
    let php = keg("php", version).join("sbin/php-fpm");
    let other = keg("php@8", version).join("sbin/php-fpm");
    for bin in [&php, &other] {
        fs::copy(&source, bin).unwrap();
    }
    // A synthetic reverse dependency exercises automatic stops for a non-PHP update.
    let nginx = json!({"name":"nginx","full_name":"nginx","tap":"homebrew/core","versions":{"stable":"1.28.0"},
        "outdated":true,"installed":[{"version":"1.27.5"}]});
    fs::write(root.join("catalog"), json!([nginx]).to_string()).unwrap();
    fs::write(root.join("one"), json!({"formulae":[nginx]}).to_string()).unwrap();
    fs::write(root.join("installed"),json!({"formulae":[nginx,
        {"name":"php","full_name":"php","tap":"homebrew/core","installed":[{"version":version}],"dependencies":["nginx"]},
        {"name":"php@8","full_name":"php@8","tap":"homebrew/core","installed":[{"version":version}]}
    ]}).to_string()).unwrap();

    let app = AppContext::open(root.join("data")).unwrap();
    let call = |route: &str, args: Value| {
        app.request(route, &args.to_string())
            .map(|s| serde_json::from_str::<Value>(&s).unwrap())
    };
    call("php.scan", json!({"dirs":[php.parent(),other.parent()]})).unwrap();
    let start = |bin: &PathBuf| call("php.startVersion", json!({"bin":bin}));
    let status = |bin: &PathBuf| {
        let items = call("php.ext.serviceStatuses", json!({})).unwrap();
        items
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["bin"] == json!(bin))
            .unwrap()
            .clone()
    };
    let first = start(&php).unwrap();
    let second = start(&other).unwrap();
    for (key, item) in [("target", &first), ("other", &second)] {
        assert_eq!(item["state"], "running");
        fs::write(root.join(key), item["pid"].as_u64().unwrap().to_string()).unwrap();
    }
    let updates = call(
        "nginx.brewUpdates",
        json!({"managerPath":brew,"names":["nginx"]}),
    )
    .unwrap();
    assert_eq!(updates["failures"], json!([]));
    let selection = json!({"managerPath":brew,"name":"nginx","version":"1.28.0","fingerprint":updates["rows"][0]["fingerprint"]});
    let prepare = || {
        let preview = call("nginx.brewPrepare", selection.clone()).unwrap();
        assert_eq!(
            preview["snapshot"]["affectedRacks"],
            json!([cellar.join("nginx"), cellar.join("php")])
        );
        assert_eq!(preview["targets"].as_array().unwrap().len(), 1);
        let target = &preview["targets"][0];
        assert_eq!(target["module"], "php");
        assert_eq!(target["bin"], json!(php));
        assert_eq!(target["pid"], first["pid"]);
        assert_eq!(target["generation"], status(&php)["generation"]);
        preview["previewId"].clone()
    };
    let upgrade = |preview: &Value, cols: u16, keep: bool| {
        call(
            "nginx.brewUpgrade",
            json!({
                "session":{"key":"brew:upgrade:nginx","confirmed":true,"resumeOnly":false,"cols":cols,"rows":24},
                "previewId":preview,"keepOldVersions":keep
            }),
        )
    };
    let size = upgrade(&prepare(), 0, true).unwrap_err();
    assert_eq!(size.message, "terminal.invalid_size");
    assert_eq!(status(&php)["pid"], first["pid"]);
    let expanded = upgrade(&prepare(), 80, false).unwrap_err();
    assert_eq!(expanded.code, "otherServices");
    assert_eq!(status(&php)["pid"], first["pid"]);
    assert_eq!(status(&other)["pid"], second["pid"]);

    // A duplicate start changes the intent generation without replacing the master.
    let stale = prepare();
    assert_eq!(start(&php).unwrap_err().code, "running");
    assert_ne!(status(&php)["generation"], first["generation"]);
    assert_eq!(
        upgrade(&stale, 80, true).unwrap_err().code,
        "catalogChanged"
    );
    assert_eq!(status(&php)["pid"], first["pid"]);
    assert!(!root.join("submissions").exists());

    let preview = prepare();
    let opened = upgrade(&preview, 80, true).unwrap();
    let id = &opened["id"];
    let until = Instant::now() + Duration::from_secs(20);
    while !root.join("ready").exists() {
        let poll = call("terminal.read", json!({"id":id})).unwrap();
        assert!(
            poll["finished"] == false && Instant::now() < until,
            "{poll}"
        );
        thread::sleep(Duration::from_millis(25));
    }
    assert_eq!(status(&php)["state"], "stopped");
    assert_eq!(start(&php).unwrap_err().code, "packageInUse");
    assert_eq!(upgrade(&preview, 80, true).unwrap()["id"], *id);
    call("terminal.write", json!({"id":id,"data":"y\r"})).unwrap();
    loop {
        let poll = call("terminal.read", json!({"id":id})).unwrap();
        if poll["finished"] == true {
            assert_eq!(poll["code"], 0, "{poll}");
            assert_eq!(poll["canceled"], false);
            break;
        }
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(25));
    }
    call("terminal.close", json!({"id":id})).unwrap();
    assert_eq!(
        upgrade(&preview, 80, true).unwrap_err().code,
        "catalogChanged"
    );
    assert_eq!(
        fs::read_to_string(root.join("submissions")).unwrap(),
        "upgrade --formula --verbose homebrew/core/nginx\n"
    );
    assert_eq!(status(&php)["state"], "stopped");
    assert_eq!(status(&other)["pid"], second["pid"]);
    eprintln!(
        "NGINX upgrade used PTY {id}, stopped PHP {version} master {}, preserved independent master {}",
        first["pid"], second["pid"]
    );
    app.shutdown().unwrap();
}
