//! Query the normal installer registry in a disposable child, without PHP on PATH.
#![cfg(target_os = "macos")]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::Path,
    process::Command,
};

fn phar(path: &Path, version: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        path,
        format!("#!/bin/sh\ntouch \"$HOME/executed\"\nexit 0\npublic const VERSION = '{version}';"),
    )
    .unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}

#[test]
fn reads_real_files_without_execution_and_invalidates_changed_releases() {
    const CHILD: &str = "FLYENV_TEST_COMPOSER_DISCOVERY";
    if env::var_os(CHILD).is_none() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().canonicalize().unwrap();
        fs::write(home.join(".fixture"), b"phar discovery").unwrap();
        let status = Command::new(env::current_exe().unwrap())
            .args(["--exact", std::thread::current().name().unwrap()])
            .env_clear()
            .env(CHILD, "1")
            .env("HOME", &home)
            .env("TMPDIR", &home)
            .env("PATH", format!("{}/external:/usr/bin:/bin", home.display()))
            .env("FLYENV_DATA_ROOT", home.join("legacy"))
            .current_dir(&home)
            .status()
            .unwrap();
        assert!(status.success());
        assert_eq!(fs::read(home.join(".passed")).unwrap(), b"ok");
        return;
    }
    let home = env::current_dir().unwrap();
    assert_eq!(env::var_os("HOME").as_deref(), Some(home.as_os_str()));
    assert_eq!(fs::read(home.join(".fixture")).unwrap(), b"phar discovery");
    let custom = home.join("custom");
    let cli = custom.join("composer-9.9/bin/composer");
    let bad = custom.join("bad/sbin/composer");
    phar(&cli, "2.9.8");
    phar(&bad, "not-a-release");
    phar(&home.join("legacy/app/composer-2.7.9/composer"), "2.7.9");
    phar(&home.join("external/composer"), "2.10.3");
    symlink(cli.parent().unwrap(), custom.join("duplicate")).unwrap();
    let query = |app: &AppContext, mode: &str| {
        let args = json!({"mode":mode,"targets":[{"module":"composer","dirs":[custom]}]});
        let data: Value = serde_json::from_str(
            &app.request("application.installed", &args.to_string())
                .unwrap(),
        )
        .unwrap();
        assert_eq!(data[0]["state"], "ready");
        data[0].clone()
    };
    let versions = |list: &Value| {
        list["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| Path::new(r["bin"].as_str().unwrap()).starts_with(&home))
            .map(|r| r["version"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let open = || AppContext::open(home.join("data")).unwrap();
    {
        let app = open();
        let first = query(&app, "load");
        assert_eq!(versions(&first), ["2.10.3", "2.9.8", "2.7.9"]);
        assert!(
            first["issues"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["bin"] == json!(bad))
        );
        assert_eq!(first, query(&app, "cached"));
    }
    // A bogus managed symlink must not override the real external source.
    let forged = home.join("data/composer/packages/composer-2.10.3");
    fs::create_dir_all(&forged).unwrap();
    symlink(home.join("external/composer"), forged.join("composer")).unwrap();
    let app = open();
    assert_eq!(versions(&query(&app, "load")), ["2.10.3", "2.9.8", "2.7.9"]);
    assert!(
        query(&app, "cached")["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["bin"] == json!(home.join("external/composer"))
                && row["source"] == "PATH")
    );
    phar(&cli, "2.11.4");
    phar(&bad, "2.8.7");
    assert_eq!(
        versions(&query(&app, "refresh")),
        ["2.11.4", "2.10.3", "2.8.7", "2.7.9"]
    );
    fs::set_permissions(&cli, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(versions(&query(&app, "refresh")).contains(&"2.11.4".to_owned()));
    let revision: Value =
        serde_json::from_str(&app.request("application.commandEnvironment", "{}").unwrap())
            .unwrap();
    assert!(
        app.request(
            "application.changeAlias",
            &json!({"module":"composer","bin":cli,
        "name":"not-executable","revision":revision["revision"],"confirmed":false})
            .to_string()
        )
        .is_err()
    );
    assert!(!home.join("executed").exists());
    fs::write(home.join(".passed"), b"ok").unwrap();
}
