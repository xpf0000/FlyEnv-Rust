//! Composer wrappers must bind the selected PHP installation's CLI, never FPM.
#![cfg(target_os = "macos")]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

fn program(dir: &Path, relative: &str, contents: &str) -> PathBuf {
    let path = dir.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, format!("#!/bin/sh\n{contents}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    path
}

fn request(app: &AppContext, route: &str, args: Value) -> flyenv_shared::Result<Value> {
    Ok(serde_json::from_str(&app.request(route, &args.to_string())?).unwrap())
}

fn scan(app: &AppContext, dir: &Path, module: &str, bin: &Path) -> Value {
    let list = request(
        app,
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":module,"dirs":[dir]}]}),
    )
    .unwrap();
    assert_eq!(list[0]["state"], "ready");
    list[0]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["bin"] == json!(bin))
        .unwrap()
        .clone()
}

fn run(home: &Path, alias: &str, expected: &str) {
    for (shell, profile) in [("/bin/bash", ".bashrc"), ("/bin/zsh", ".zshrc")] {
        let output = Command::new(shell)
            .env_clear()
            .env("HOME", home)
            .env("ZDOTDIR", home)
            .env("PATH", "/usr/bin:/bin")
            .args(["-fc", r#"source "$1"; "$2" "" "a b" "*" "#, "test"])
            .arg(home.join("app/command-env/profiles").join(profile))
            .arg(alias)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            format!("{expected}<>\n<a b>\n<*>\n")
        );
    }
}

#[test]
fn composer_alias_uses_a_verified_cli_or_executes_the_phar_directly() {
    // Isolate discovery, profiles and installations in a disposable child.
    const CHILD: &str = "FLYENV_TEST_COMPOSER_ALIASES";
    if env::var_os(CHILD).is_none() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().canonicalize().unwrap();
        fs::write(home.join(".fixture"), b"composer aliases").unwrap();
        let status = Command::new(env::current_exe().unwrap())
            .args(["--exact", std::thread::current().name().unwrap()])
            .env_clear()
            .env(CHILD, "1")
            .env("HOME", &home)
            .env("ZDOTDIR", &home)
            .env("TMPDIR", &home)
            .env("PATH", "/usr/bin:/bin")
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
    assert_eq!(
        fs::read(home.join(".fixture")).unwrap(),
        b"composer aliases"
    );
    let dir = home.join("custom ' tools");
    let phar = program(
        &dir,
        "composer",
        r#"# public const VERSION = '2.8.7';
printf '<%s>\n' direct "$@""#,
    );
    let banner = "echo 'PHP 8.4.23 (fpm-fcgi)'";
    let first = program(&dir, "one/sbin/php-fpm", banner);
    let second = program(&dir, "two/sbin/php-fpm", banner);
    let cli1 = program(&dir, "one/bin/php", "exit 99");
    let cli_target = program(&dir, "two/bin/php84", r#"printf '<%s>\n' two "$@""#);
    let cli2 = dir.join("two/bin/php");
    std::os::unix::fs::symlink(&cli_target, &cli2).unwrap();
    let app = AppContext::open(home.join("app")).unwrap();
    assert_eq!(scan(&app, &dir, "composer", &phar)["version"], "2.8.7");
    assert_eq!(scan(&app, &dir, "php", &first)["phpBin"], json!(cli1));
    assert_eq!(scan(&app, &dir, "php", &second)["phpBin"], json!(cli2));
    let state =
        |app: &AppContext| request(app, "application.commandEnvironment", json!({})).unwrap();
    let change = |app: &AppContext, name: &str, id: Option<&str>, row: Option<&Path>| {
        request(
            app,
            "application.changeAlias",
            json!({
                "module":"composer", "bin":phar, "name":name, "id":id, "interpreter":row,
                "revision":state(app)["revision"], "confirmed":false
            }),
        )
    };
    // A raw CLI, a Composer row or another program cannot supply an interpreter.
    for invalid in [&cli1, &phar, Path::new("/bin/sh")] {
        assert!(change(&app, "invalid", None, Some(invalid)).is_err());
    }
    assert!(
        request(
            &app,
            "application.changeAlias",
            json!({
                "module":"php", "bin":first, "name":"noncomposer", "interpreter":second,
                "revision":state(&app)["revision"], "confirmed":false
            })
        )
        .is_err()
    );
    assert_eq!(state(&app)["aliases"], json!([]));
    let saved = change(&app, "composer84", None, Some(&second)).unwrap();
    let alias = &saved["aliases"][0];
    let id = alias["id"].as_str().unwrap();
    assert_eq!(alias["interpreter"], json!({"bin":cli2,"version":"8.4.23"}));
    assert_eq!(app.alias_interpreter_for_reveal(id).unwrap(), cli2);
    assert_eq!(
        app.alias_for_reveal(id).unwrap(),
        Path::new(alias["path"].as_str().unwrap())
    );
    run(
        &home,
        "composer84",
        &format!("<two>\n<{}>\n", phar.display()),
    );
    change(&app, "direct", None, None).unwrap();
    run(&home, "direct", "<direct>\n");
    let disk = state(&app);
    drop(app);
    let app = AppContext::open(home.join("app")).unwrap();
    assert_eq!(state(&app), disk);
    assert_eq!(app.alias_interpreter_for_reveal(id).unwrap(), cli2);
    scan(&app, &dir, "composer", &phar);
    scan(&app, &dir, "php", &second);
    fs::remove_file(&cli2).unwrap();
    std::os::unix::fs::symlink(&cli1, &cli2).unwrap();
    assert!(app.alias_interpreter_for_reveal(id).is_err());
    let blocked = Command::new(alias["path"].as_str().unwrap())
        .env_clear()
        .env("HOME", &home)
        .status()
        .unwrap();
    assert_eq!(blocked.code(), Some(126));
    assert_eq!(
        change(&app, "renamed", Some(id), Some(&second))
            .unwrap_err()
            .code,
        "selection"
    );
    assert_eq!(state(&app), disk);
    // Even a freshly scanned CLI link to FPM cannot be used as a command.
    fs::remove_file(&cli2).unwrap();
    fs::hard_link(&second, &cli2).unwrap();
    scan(&app, &dir, "php", &second);
    assert_eq!(
        change(&app, "renamed", Some(id), Some(&second))
            .unwrap_err()
            .code,
        "selection"
    );
    assert_eq!(state(&app), disk);
    fs::remove_file(&cli2).unwrap();
    assert!(app.alias_interpreter_for_reveal(id).is_err());
    let current = change(&app, "renamed", Some(id), None).unwrap();
    assert_eq!(current["aliases"][0]["id"], id);
    assert_eq!(current["aliases"][0]["name"], "renamed");
    assert_eq!(current["aliases"][1]["name"], "direct");
    assert!(current["aliases"][0]["interpreter"].is_null());
    assert!(!Path::new(alias["path"].as_str().unwrap()).exists());
    assert!(app.alias_interpreter_for_reveal(id).is_err());
    run(&home, "renamed", "<direct>\n");
    assert!(!home.join(".bashrc").exists() && !home.join(".zshrc").exists());
    fs::write(home.join(".passed"), b"ok").unwrap();
}
