//! The normal PHP routes with a disposable manager prefix and real PTY.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

#[test]
fn php_sources_recheck_the_selected_row_before_pty() {
    const CHILD: &str = "FLYENV_TEST_PHP_PACKAGE_PREFIX";
    if env::var_os(CHILD).is_none() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        fs::write(root.join("php-test"), "").unwrap();
        for tool in ["brew", "port"] {
            let target = root.join(tool);
            fs::copy(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../tests/fixtures/server-catalog/php.py"),
                &target,
            )
            .unwrap();
            fs::set_permissions(target, fs::Permissions::from_mode(0o700)).unwrap();
        }
        assert!(
            Command::new(env::current_exe().unwrap())
                .env(CHILD, &root)
                .env("HOME", &root)
                .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
                .args(["--exact", "php_sources_recheck_the_selected_row_before_pty"])
                .status()
                .unwrap()
                .success()
        );
        return;
    }
    let prefix = env::var_os(CHILD).unwrap();
    let root = Path::new(&prefix);
    let core = "homebrew/core";
    let tap = "shivammathur/php";
    for (folder, source) in [
        ("php/8.4.1", core),
        ("php/8.4.2", core),
        ("php@8.4/8.4.22", tap),
    ] {
        let dir = root.join("Cellar").join(folder);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("INSTALL_RECEIPT.json"),
            json!({"source":{"tap":source}}).to_string(),
        )
        .unwrap();
    }
    let app = AppContext::open(root.join("data")).unwrap();
    let call = |route: &str, args: Value| {
        app.request(route, &args.to_string())
            .map(|v| serde_json::from_str::<Value>(&v).unwrap())
    };
    let catalog = |source: &str| call("php.packageCatalog", json!({"source":source})).unwrap();
    let open = |source: &str, action: &str, name: &str, version: &str, confirmed: bool| {
        call(
            "terminal.catalogOpen",
            json!({"module":"php","key":format!("{source}:{action}:{name}:{version}"),
            "target":{"source":source,"name":name,"version":version,"action":action,"managerPath":root.join(source)},
            "confirmed":confirmed,"cols":80,"rows":24,"resumeOnly":false}),
        )
    };
    let finish = |session: Value| {
        let id = &session["id"];
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let state = call("terminal.read", json!({"id":id})).unwrap();
            if let Some(code) = state["code"].as_u64() {
                call("terminal.close", json!({"id":id})).unwrap();
                return code;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(25));
        }
    };
    let initial = catalog("brew");
    assert_eq!(initial["missingTap"], tap);
    assert_eq!(initial["rows"][0]["name"], "php");
    // The tap's active keg survives even when the tap is not listed.
    assert_eq!(initial["rows"][1]["name"], "php@8.4");
    assert_eq!(
        initial["rows"][1]["conflictingFormula"],
        "shivammathur/php/php@8.4"
    );
    assert_eq!(
        open("brew", "install", "php@8.4", "8.4.23", true)
            .unwrap_err()
            .code,
        "catalogChanged"
    );
    assert!(open("brew", "tap", tap, "", false).is_err());
    assert!(!root.join("mutations").exists());
    assert_eq!(finish(open("brew", "tap", tap, "", true).unwrap()), 0);
    let brew = catalog("brew");
    assert!(brew.get("missingTap").is_none());
    let rows = brew["rows"].as_array().unwrap();
    let conflict = rows.iter().find(|r| r["name"] == "php@8.4").unwrap();
    assert_eq!(conflict["conflictingFormula"], "shivammathur/php/php@8.4");
    assert_eq!(
        open("brew", "install", "php@8.4", "8.4.23", true)
            .unwrap_err()
            .code,
        "catalogChanged"
    );
    assert_eq!(
        open("brew", "install", "shivammathur/php/php", "8.5.11", true)
            .unwrap_err()
            .code,
        "catalogChanged"
    );
    let restricted = "shivammathur/php/php";
    fs::write(root.join("restricted-php"), "").unwrap();
    fs::write(root.join("restricted-php@8.4"), "").unwrap();
    let brew = catalog("brew");
    let rows = brew["rows"].as_array().unwrap();
    assert!(
        rows.iter()
            .any(|row| row["name"] == "php" && row["installationKnown"] == true)
    );
    for name in [restricted, "shivammathur/php/php@8.4"] {
        let row = rows.iter().find(|row| row["name"] == name).unwrap();
        assert_eq!(row["installationKnown"], false);
        assert_eq!(row["trustRequired"], true);
        assert_eq!(row["version"], "");
        assert!(row.get("conflictingFormula").is_none());
    }
    assert!(open("brew", "trust", restricted, "", false).is_err());
    assert!(open("brew", "install", restricted, "", true).is_err());
    for name in ["php", tap, "other/php/php", "shivammathur/php/php-zts"] {
        assert_eq!(
            open("brew", "trust", name, "", true).unwrap_err().code,
            "argument"
        );
    }
    assert_eq!(
        fs::read_to_string(root.join("mutations")).unwrap(),
        "brew tap shivammathur/php\n"
    );
    fs::write(root.join("fail"), "").unwrap();
    let before_trust = fs::read_to_string(root.join("calls")).unwrap();
    assert_eq!(
        finish(open("brew", "trust", restricted, "", true).unwrap()),
        7
    );
    let after_trust = fs::read_to_string(root.join("calls")).unwrap();
    assert_eq!(
        after_trust.strip_prefix(&before_trust),
        Some("brew trust --formula shivammathur/php/php\n")
    );
    assert!(root.join("restricted-php").exists());
    fs::remove_file(root.join("fail")).unwrap();
    assert_eq!(
        finish(open("brew", "trust", restricted, "", true).unwrap()),
        0
    );
    assert!(root.join("restricted-php@8.4").exists());
    let after_first_repair = fs::read_to_string(root.join("calls")).unwrap();
    assert_eq!(
        finish(open("brew", "trust", restricted, "", true).unwrap()),
        0
    );
    assert_eq!(
        fs::read_to_string(root.join("calls"))
            .unwrap()
            .strip_prefix(&after_first_repair),
        Some("brew trust --formula shivammathur/php/php\n")
    );
    let brew = catalog("brew");
    let row = brew["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == restricted)
        .unwrap();
    assert_eq!(row["installationKnown"], true);
    assert_eq!(row["conflictingFormula"], "php");
    let versioned = "shivammathur/php/php@8.4";
    assert_eq!(
        finish(open("brew", "trust", versioned, "", true).unwrap()),
        0
    );
    assert!(!root.join("restricted-php@8.4").exists());

    let port = catalog("port");
    let rows = port["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    for (row, name) in rows.iter().zip(["php84", "php83", "php56"]) {
        assert_eq!(row["name"], name);
        assert_eq!(row["installationKnown"], true);
        assert_eq!(
            row["installed"].as_array().unwrap().is_empty(),
            !Path::new("/opt/local/bin").join(name).exists()
        );
        assert_eq!(row.get("portInstallOption").is_some(), name == "php56");
        let action = if row["installed"].as_array().unwrap().is_empty() {
            "install"
        } else {
            "uninstall"
        };
        let version = row["version"].as_str().unwrap();
        assert_eq!(
            finish(open("port", action, name, version, true).unwrap()),
            0
        );
        let libs =
            ["", "-fpm", "-mysql", "-apache2handler", "-iconv"].map(|s| format!("{name}{s}"));
        let group = libs.join(" ");
        let mut expected = vec![format!("port clean -v {group}")];
        match (name, action) {
            ("php56", "install") => expected.extend(
                libs.map(|n| format!("port install -v {n} configure.compiler=macports-clang-10")),
            ),
            (_, "install") => expected.push(format!("port install -v {group}")),
            _ => expected.push(format!("port uninstall --follow-dependents -v {group}")),
        }
        let log = fs::read_to_string(root.join("mutations")).unwrap();
        assert!(log.ends_with(&(expected.join("\n") + "\n")), "{log}");
    }
    fs::write(root.join("fail"), "").unwrap();
    let action = if rows[0]["installed"] == json!([]) {
        "install"
    } else {
        "uninstall"
    };
    assert_eq!(
        finish(open("port", action, "php84", "8.4.23", true).unwrap()),
        7
    );
    let log = fs::read_to_string(root.join("mutations")).unwrap();
    assert!(log.lines().last().unwrap().starts_with("port clean "));
    assert_eq!(
        log.lines()
            .filter(|s| s.starts_with("brew "))
            .collect::<Vec<_>>(),
        [
            "brew tap shivammathur/php",
            "brew trust --formula shivammathur/php/php",
            "brew trust --formula shivammathur/php/php",
            "brew trust --formula shivammathur/php/php",
            "brew trust --formula shivammathur/php/php@8.4",
        ]
    );

    // The secondary tap grants no rights to use its formulae as PHP runtimes.
    let ext_tap = "shivammathur/extensions";
    let keg = root.join("Cellar/php@8.4/8.4.22");
    let bin = keg.join("sbin/php-fpm");
    fs::create_dir(keg.join("sbin")).unwrap();
    fs::create_dir(keg.join("bin")).unwrap();
    fs::create_dir(keg.join("extensions")).unwrap();
    fs::write(keg.join("extensions/http.so"), "").unwrap();
    for (name, script) in [
        (
            "sbin/php-fpm",
            r#"#!/bin/sh
test "$1 $2" = "-n -v" || exit 1
echo 'PHP 8.4.22 (fpm-fcgi)'
"#,
        ),
        (
            "bin/php-config",
            r#"#!/bin/sh
test "$1" = --extension-dir || exit 1
echo "$(dirname "$0")/../extensions"
"#,
        ),
    ] {
        let path = keg.join(name);
        fs::write(&path, script).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let scanned = call("php.scan", json!({"dirs":[]})).unwrap();
    assert!(
        scanned
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["bin"] == json!(bin) && s["source"] == "Homebrew"),
        "{scanned}"
    );
    let search =
        |list: bool| call("php.ext.extensionCatalog", json!({"bin":bin,"list":list})).unwrap();
    let info = search(false);
    assert_eq!(info["source"], "brew");
    assert_eq!(info["rows"], json!([]));
    assert_eq!(search(true)["missingTap"], ext_tap);
    assert!(!root.join("extensions-tap").exists());
    assert!(open("brew", "tap", ext_tap, "", false).is_err());
    assert!(open("brew", "tap", "other/extensions", "", true).is_err());
    assert!(open("brew", "tap", ext_tap, "8.4", true).is_err());
    assert!(open("port", "tap", ext_tap, "", true).is_err());
    assert_eq!(finish(open("brew", "tap", ext_tap, "", true).unwrap()), 7);
    assert_eq!(search(true)["missingTap"], ext_tap);
    fs::remove_file(root.join("fail")).unwrap();
    assert_eq!(finish(open("brew", "tap", ext_tap, "", true).unwrap()), 0);
    assert!(open("brew", "tap", ext_tap, "", true).is_err());
    assert!(
        open(
            "brew",
            "install",
            "shivammathur/extensions/yaml@8.4",
            "8.4",
            true
        )
        .is_err()
    );
    let first = search(true);
    assert_eq!(first["missingTap"], "");
    assert_eq!(first["managerPath"], json!(root.join("brew")));
    assert_eq!(first["rows"].as_array().unwrap().len(), 3);
    assert_eq!(first["rows"][1]["name"], "pecl_http");
    let files = || call("php.ext.extensionFiles", json!({"bin":bin})).unwrap();
    assert_eq!(files()["files"], json!(["http.so"]));
    fs::write(keg.join("extensions/yaml.so"), "").unwrap();
    assert_eq!(files()["files"], json!(["http.so", "yaml.so"]));
    let log = fs::read_to_string(root.join("mutations")).unwrap();
    assert_eq!(
        log.lines()
            .filter(|s| s.contains("extensions"))
            .collect::<Vec<_>>(),
        ["brew tap shivammathur/extensions"; 2]
    );
}
