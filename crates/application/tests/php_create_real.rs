//! Optional macOS test with a real PHP CLI and a pinned Composer PHAR.
//! The system composer shim skips self-update and supplies a local-only path
//! repository. The package named laravel/laravel is a small offline fixture,
//! not the framework distribution. Composer creates it and generates autoload.
#![cfg(target_os = "macos")]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

const CHILD: &str = "FLYENV_TEST_PHP_CREATE_PHAR_ROOT";
const TEST: &str = "real_composer_creates_and_publishes_local_project";
const INDEX: &str = r#"<?php
require __DIR__ . '/../vendor/autoload.php';
echo class_exists('Composer\Autoload\ClassLoader') ? 'autoload ready' : 'missing';
"#;
const SHIM: &str = r#"#!/bin/sh
set -eu
[ "$0" = "$HOME/tools/composer" ] && [ "$(pwd -P)" = "$HOME/new project" ] || exit 70
[ -t 0 ] && [ -t 1 ] && [ "$COMPOSER_DISABLE_NETWORK" = 1 ] || exit 71
[ "$(command -v php)" = "$HOME/private php/bin/php" ] || exit 72
case "$1" in
    self-update)
        [ "$#" = 1 ] || exit 73
        echo "offline: skipping self-update"
        exit 0
        ;;
    create-project)
        [ "$#" = 5 ] && [ "$2" = --prefer-dist ] && [ "$3" = laravel/laravel ] &&
            [ "$4" = flyenv-create-project ] && [ "$5" = '12.*' ] || exit 74
        ;;
    *) exit 75 ;;
esac
php -n "$HOME/composer.phar" --no-ansi --version
exec php -n "$HOME/composer.phar" "$@" --repository="$LOCAL_REPOSITORY" \
    --no-ansi --no-progress --no-interaction --no-plugins --no-scripts --no-audit
"#;

fn clone_file(source: &Path, to: &Path) {
    fs::create_dir_all(to.parent().unwrap()).unwrap();
    assert!(source.is_absolute() && source.is_file() && !to.exists());
    assert!(
        Command::new("/bin/cp")
            .arg("-c")
            .arg(source.canonicalize().unwrap())
            .arg(to)
            .status()
            .unwrap()
            .success()
    );
}

// Use the same signed fixture digests as tests/ui/verify-composer.py.
fn composer_version(file: &Path) -> &'static str {
    let hash = format!("{:x}", Sha256::digest(fs::read(file).unwrap()));
    match hash.as_str() {
        "2528507840901565fe6cecd19c7e9f8983b8d91b5eb4bab1599b14254401e675" => "2.8.7",
        "b6de5e65c199d80ba11897fbe1364e063e858d483f6a81a176c4d60f2b1d6347" => "2.7.9",
        _ => panic!("Supply a verified Composer 2.8.7 or 2.7.9 PHAR"),
    }
}

fn prepare(root: &Path) {
    let phar = PathBuf::from(env::var_os("FLYENV_TEST_COMPOSER").unwrap());
    let fpm = PathBuf::from(env::var_os("FLYENV_TEST_FPM").unwrap());
    assert!(fpm.is_absolute() && fpm.ends_with("sbin/php-fpm"));
    let prefix = fpm.parent().unwrap().parent().unwrap();
    for name in ["sbin/php-fpm", "bin/php"] {
        clone_file(&prefix.join(name), &root.join("private php").join(name));
    }
    clone_file(&phar, &root.join("composer.phar"));
    composer_version(&root.join("composer.phar"));
    for name in ["new project", "package/public", "tools", "composer-home"] {
        fs::create_dir_all(root.join(name)).unwrap();
    }
    let script = root.join("tools/composer");
    fs::write(&script, SHIM).unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(
        root.join("composer-home/config.json"),
        r#"{"repositories":{"packagist.org":false}}"#,
    )
    .unwrap();
    let package = root.join("package");
    fs::write(
        package.join("composer.json"),
        json!({
            "name":"laravel/laravel", "version":"12.0.1", "type":"project", "license":"MIT",
            "require":{}, "repositories":[{"packagist.org":false}]
        })
        .to_string(),
    )
    .unwrap();
    fs::write(package.join("public/index.php"), INDEX).unwrap();
    fs::write(package.join(".fixture"), "private").unwrap();
}

fn exercise(root: &Path) {
    let phar = root.join("composer.phar");
    let version = composer_version(&phar);
    let app = AppContext::open(root.join("data")).unwrap();
    let call = |route: &str, body: Value| -> Value {
        let response = app
            .request(route, &body.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}"));
        serde_json::from_str(&response).unwrap()
    };
    let prefix = root.join("private php");
    let php = prefix.join("bin/php");
    let installed = call(
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"php","dirs":[prefix]}]}),
    );
    let row = installed[0]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["phpBin"] == json!(php))
        .unwrap_or_else(|| panic!("Private CLI missing in {installed}"));
    let runtime = row["version"].as_str().unwrap();
    let dest = root.join("new project");
    assert_eq!(app.picked_creation_directory("php", &dest).unwrap(), dest);
    let opened = call(
        "php.ext.createProject",
        json!({
            "dir":dest,"framework":"Laravel","version":"12.*","php":php,"composer":"",
            "rows":24,"cols":100,"confirmed":true,"resumeOnly":false
        }),
    );
    assert_eq!(opened["resumed"], false);
    let session = json!({"id":opened["id"]});
    let deadline = Instant::now() + Duration::from_secs(40);
    let end = loop {
        let batch = call("terminal.read", session.clone());
        if batch["finished"] == true {
            break batch;
        }
        assert!(Instant::now() < deadline, "{batch}");
        thread::sleep(Duration::from_millis(50));
    };
    assert_eq!(end["code"], 0, "{end}");
    assert!(
        end["error"].is_null() && end["postprocessError"].is_null() && end["canceled"] == false,
        "{end}"
    );
    assert_eq!(call("terminal.close", session)["code"], 0);
    let data = end["data"].as_str().unwrap();
    for marker in [
        "offline: skipping self-update",
        &format!("Composer version {version}"),
        &format!("PHP version {runtime}"),
        "Installing laravel/laravel (12.0.1)",
        "Mirroring from",
        "Generating autoload files",
    ] {
        assert!(data.contains(marker), "Missing {marker}: {data}");
    }
    assert_eq!(data.matches("offline: skipping self-update").count(), 1);
    assert_eq!(composer_version(&phar), version);
    assert!(!dest.join("flyenv-create-project").exists());
    assert_eq!(
        fs::read_to_string(dest.join(".fixture")).unwrap(),
        "private"
    );
    assert_eq!(
        fs::read_to_string(dest.join("public/index.php")).unwrap(),
        INDEX
    );
    assert!(dest.join("composer.lock").is_file());
    assert!(dest.join("vendor/autoload.php").is_file());
    let dotenv = fs::read_to_string(dest.join(".env")).unwrap();
    let key = dotenv.strip_prefix("APP_DEBUG=true\nAPP_KEY=").unwrap();
    assert!(key.len() == 32 && key.bytes().all(|b| b.is_ascii_hexdigit()));
    assert!(!root.join("package/.env").exists());
    let output = Command::new(&php)
        .current_dir(&dest)
        .args(["-n", "public/index.php"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"autoload ready");
    app.shutdown().unwrap();
    println!(
        "Composer {version}, PHP {runtime}, offline laravel/laravel 12.0.1 fixture published and autoloaded, self-update skipped"
    );
}

#[test]
#[ignore = "set FLYENV_TEST_FPM and FLYENV_TEST_COMPOSER to a PHP-FPM pair and a signed Composer 2.8.7 or 2.7.9 PHAR"]
fn real_composer_creates_and_publishes_local_project() {
    if let Some(value) = env::var_os(CHILD) {
        let root = Path::new(&value);
        assert_eq!(root.parent(), Some(Path::new("/private/tmp")));
        assert!(
            root.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("flyenv-php-create-real-")
        );
        assert_eq!(env::current_dir().unwrap(), root);
        assert_eq!(env::var_os("HOME").as_deref(), Some(root.as_os_str()));
        assert_eq!(
            env::var_os("PATH"),
            Some(root.join("tools").into_os_string())
        );
        assert_eq!(env::var("COMPOSER_DISABLE_NETWORK").unwrap(), "1");
        assert_eq!(
            fs::read_to_string(root.join("tools/composer")).unwrap(),
            SHIM
        );
        exercise(root);
        return;
    }
    let temp = tempfile::Builder::new()
        .prefix("flyenv-php-create-real-")
        .tempdir_in("/tmp")
        .unwrap();
    let root = temp.path().canonicalize().unwrap();
    prepare(&root);
    let repository = json!({"type":"path","url":root.join("package"),"options":{"symlink":false}});
    let status = Command::new(env::current_exe().unwrap())
        .args(["--ignored", "--exact", TEST, "--nocapture"])
        .env_clear()
        .current_dir(&root)
        .env(CHILD, &root)
        .env("HOME", &root)
        .env("ZDOTDIR", &root)
        .env("TMPDIR", &root)
        .env("PHPRC", "/dev/null")
        .env("PHP_INI_SCAN_DIR", "")
        .env("COMPOSER_HOME", root.join("composer-home"))
        .env("COMPOSER_CACHE_DIR", root.join("cache"))
        .env("COMPOSER_DISABLE_NETWORK", "1")
        .env("LOCAL_REPOSITORY", repository.to_string())
        .env("PATH", root.join("tools"))
        .env("FLYENV_POC_HOME", root.join("data"))
        .env("FLYENV_DATA_ROOT", root.join("data"))
        .status()
        .unwrap();
    assert!(status.success());
}
