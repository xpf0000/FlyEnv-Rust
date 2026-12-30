//! Normal AppContext routes and real PTYs, with a disposable Homebrew prefix.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use flyenv_shared::Result;
use serde_json::{Value, json};
use std::{
    env, fs,
    io::Read,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

const XDEBUG: &str = "shivammathur/extensions/xdebug@8.4";
const HTTP: &str = "shivammathur/extensions/pecl_http@8.4";
const YAML: &str = "shivammathur/extensions/yaml@8.4";

fn seed(root: &Path) -> Result<()> {
    for marker in ["php-test", "extensions-tap", "extensions-updates"] {
        fs::write(root.join(marker), "")?;
    }
    let brew = root.join("brew");
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/server-catalog/php.py"),
        &brew,
    )?;
    fs::set_permissions(brew, fs::Permissions::from_mode(0o700))?;
    for path in ["xdebug@8.4/1.0", "xdebug@8.4/1.1", "pecl_http@8.4/1.1"] {
        let dir = root.join("Cellar").join(path);
        fs::create_dir_all(&dir)?;
        fs::write(
            dir.join("INSTALL_RECEIPT.json"),
            r#"{"source":{"tap":"shivammathur/extensions"}}"#,
        )?;
    }
    let keg = root.join("Cellar/php@8.4/8.4.22");
    for folder in ["sbin", "bin", "extensions"] {
        fs::create_dir_all(keg.join(folder))?;
    }
    for (name, script) in [
        (
            "sbin/php-fpm",
            r#"test "$1 $2" = "-n -v" || exit 1
echo 'PHP 8.4.22 (fpm-fcgi)'"#,
        ),
        (
            "bin/php-config",
            r#"test "$1" = --extension-dir || exit 1
echo "${0%/*}/../extensions""#,
        ),
    ] {
        let path = keg.join(name);
        fs::write(&path, format!("#!/bin/sh\n{script}\n"))?;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    }
    fs::write(keg.join("extensions/xdebug.so"), "initial")?;
    fs::write(keg.join("php.ini"), "[PHP]\n")?;
    Ok(())
}

fn session(key: &str) -> Value {
    json!({"key":key,"cols":80,"rows":24,"confirmed":true,"resumeOnly":false})
}

struct Fixture {
    app: AppContext,
    brew: PathBuf,
    bin: PathBuf,
}

impl Fixture {
    fn call(&self, route: &str, args: Value) -> Result<Value> {
        let response = self.app.request(route, &args.to_string())?;
        Ok(serde_json::from_str(&response).unwrap())
    }

    fn finish(&self, opened: Value, code: u32) -> Result<Value> {
        let args = json!({"id":opened["id"]});
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let state = self.call("terminal.read", args.clone())?;
            if state["finished"] == true {
                assert_eq!(state["code"], code, "{state}");
                assert!(state["error"].is_null(), "{state}");
                assert_eq!(state["canceled"], false);
                let closed = self.call("terminal.close", args)?;
                assert_eq!(closed["code"], code);
                assert_eq!(closed["postprocessError"], state["postprocessError"]);
                return Ok(state);
            }
            assert!(Instant::now() < deadline, "{state}");
            thread::sleep(Duration::from_millis(25));
        }
    }

    fn updates(&self) -> Result<Value> {
        let catalog = self.call(
            "php.brewUpdates",
            json!({
                "managerPath":self.brew,"relatedBin":self.bin,"names":[YAML,XDEBUG,HTTP]
            }),
        )?;
        assert_eq!(catalog["failures"], json!([]), "{catalog}");
        Ok(catalog["rows"].clone())
    }

    fn selection(&self, row: &Value) -> Value {
        json!({"managerPath":self.brew,"relatedBin":self.bin,"name":row["formula"],
               "version":row["availableVersion"],"fingerprint":row["fingerprint"]})
    }

    fn install(&self, name: &str) -> Value {
        json!({"session":session("extension-install"),"source":"brew",
               "name":name,"managerPath":self.brew,"bin":self.bin})
    }

    fn upgrade(&self, preview: &Value) -> Result<()> {
        assert_eq!(preview["targets"], json!([]));
        let args = json!({"session":session("extension-upgrade"),
            "previewId":preview["previewId"],"keepOldVersions":true});
        let opened = self.call("php.brewUpgrade", args.clone())?;
        let state = self.finish(opened, 0)?;
        assert!(state["postprocessError"].is_null(), "{state}");
        assert!(self.call("php.brewUpgrade", args).is_err());
        Ok(())
    }
}

fn check_admission(f: &Fixture, rows: &Value) {
    assert_eq!(rows[0]["availableVersion"], "2.0_1");
    let mut wrong = f.selection(&rows[0]);
    wrong["version"] = json!("2.0");
    assert_eq!(
        f.call("php.brewPrepare", wrong).unwrap_err().code,
        "catalogChanged"
    );
    let mut direct = f.selection(&rows[0]);
    direct.as_object_mut().unwrap().remove("relatedBin");
    assert_eq!(
        f.call("php.brewPrepare", direct.clone()).unwrap_err().code,
        "unsupported_capability"
    );
    assert!(
        f.call(
            "php.brewCleanup",
            json!({"session":session("bad"),"selection":direct})
        )
        .is_err()
    );
    assert!(f.call("nginx.brewPrepare", f.selection(&rows[0])).is_err());
    assert!(f.call("nginx.relatedInstall", f.install(YAML)).is_err());
    assert!(
        f.call(
            "php.brewUpdates",
            json!({"managerPath":f.brew,"names":[XDEBUG]})
        )
        .is_err()
    );
    let mut unconfirmed = f.install(YAML);
    unconfirmed["session"]["confirmed"] = json!(false);
    assert!(f.call("php.relatedInstall", unconfirmed).is_err());
    for name in [
        XDEBUG,
        "shivammathur/extensions/redis@8.3",
        "shivammathur/extensions/absent@8.4",
        "bad/repo/xdebug@8.4",
    ] {
        assert!(
            f.call("php.relatedInstall", f.install(name)).is_err(),
            "{name}"
        );
    }
}

fn check_install(f: &Fixture, root: &Path, dir: &Path) -> Result<()> {
    let install = || f.call("php.relatedInstall", f.install(YAML));
    let library = dir.join("yaml.so");
    fs::write(root.join("fail-extension-trust"), "")?;
    let denied = f.finish(install()?, 9)?;
    let brew = f.brew.display();
    let line = format!(
        "{brew} trust shivammathur/extensions && {brew} install --formula --verbose {YAML}"
    );
    assert_eq!(
        denied["data"].as_str().unwrap().lines().next(),
        Some(line.as_str())
    );
    assert_eq!(
        fs::read_to_string(root.join("mutations"))?.trim(),
        "brew trust shivammathur/extensions"
    );
    assert!(denied["postprocessError"].is_null() && !library.exists());
    fs::remove_file(root.join("fail-extension-trust"))?;
    fs::write(root.join("fail-extension-install"), "")?;
    let failed = f.finish(install()?, 7)?;
    assert!(failed["postprocessError"].is_null());
    assert!(!library.exists() && !root.join("opt/yaml@8.4").exists());
    fs::remove_file(root.join("fail-extension-install"))?;

    fs::write(root.join("extensions-no-library"), "")?;
    let partial = f.finish(install()?, 0)?;
    assert!(
        partial["postprocessError"]
            .as_str()
            .unwrap()
            .contains("no extension library"),
        "{partial}"
    );
    assert!(root.join("opt/yaml@8.4/INSTALL_RECEIPT.json").is_file());
    assert!(!library.exists());
    assert_eq!(
        fs::read_to_string(root.join("mutations"))?.lines().count(),
        5
    );

    // The user explicitly asks for a new install. An installed formula alone
    // does not mean the library is present in this PHP's extension directory.
    fs::remove_file(root.join("extensions-no-library"))?;
    let complete = f.finish(install()?, 0)?;
    assert!(complete["postprocessError"].is_null(), "{complete}");
    assert_eq!(fs::read_to_string(library)?, "yaml@8.4 2.0");
    assert!(!dir.join("first.so").exists());
    assert!(install().is_err());
    Ok(())
}

fn check_removals(f: &Fixture, dir: &Path) -> Result<()> {
    let library = dir.join("yaml.so");
    let other = dir.join("xdebug.so");
    let state = || -> Result<Value> {
        let files = f.call("php.ext.extensionFiles", json!({"bin":f.bin}))?;
        Ok(
            json!({"confirmed":true, "source":"brew", "name":YAML, "bin":f.bin,
            "managerPath":f.brew, "revision":files["revision"]}),
        )
    };
    let remove = |args| f.call("php.relatedRemove", args);
    let original = state()?;
    for (key, value) in [
        ("confirmed", json!(false)),
        ("source", json!("port")),
        ("name", json!("not-a-formula")),
        ("bin", json!(other)),
        ("managerPath", json!(other)),
        ("path", json!(other)),
    ] {
        let mut wrong = original.clone();
        wrong[key] = value;
        assert!(remove(wrong).is_err(), "{key}");
    }
    assert_eq!(fs::read_to_string(&library)?, "yaml@8.4 2.0");
    fs::rename(&library, dir.join("saved"))?;
    std::os::unix::fs::symlink(&other, &library)?;
    assert!(remove(state()?).is_err());
    assert!(library.is_symlink());
    fs::remove_file(&library)?;
    fs::hard_link(&other, &library)?;
    assert!(remove(state()?).is_err());
    fs::remove_file(&library)?;
    fs::write(&library, "replacement")?;
    assert!(remove(original).is_err());
    assert_eq!(fs::read_to_string(&library)?, "replacement");
    let new = state()?;
    assert_eq!(remove(new.clone())?, true);
    assert!(!library.exists());
    assert!(remove(new).is_err());
    assert_eq!(fs::read_to_string(other)?, "preserve during cleanup");
    Ok(())
}

fn check_upgrades(f: &Fixture, rows: &Value, dir: &Path) -> Result<()> {
    let xdebug = dir.join("xdebug.so");
    let mut mapped = fs::File::open(&xdebug)?;
    let preview = f.call("php.brewPrepare", f.selection(&rows[0]))?;
    f.upgrade(&preview)?;
    assert_eq!(fs::read_to_string(&xdebug)?, "xdebug@8.4 2.0");
    let mut old = String::new();
    mapped.read_to_string(&mut old)?;
    assert_eq!(old, "initial");

    let http = dir.join("http.so");
    assert!(!http.exists());
    let preview = f.call("php.brewPrepare", f.selection(&rows[1]))?;
    // The decision comes from the preview, not a later filesystem check.
    fs::write(&http, "added after preview")?;
    f.upgrade(&preview)?;
    assert_eq!(fs::read_to_string(http)?, "added after preview");

    let refreshed = f.updates()?;
    let row = &refreshed[1];
    assert_eq!(row["formula"], XDEBUG);
    assert_eq!(row["eligible"], false);
    assert_eq!(row["installedVersions"], json!(["1.0", "1.1", "2.0"]));
    fs::write(&xdebug, "preserve during cleanup")?;
    let cleanup = |row: &Value| {
        f.call(
            "php.brewCleanup",
            json!({
                "session":session("extension-cleanup"),"selection":f.selection(row)
            }),
        )
    };
    assert!(cleanup(&rows[0]).is_err());
    let result = f.finish(cleanup(row)?, 0)?;
    assert!(result["postprocessError"].is_null());
    assert_eq!(fs::read_to_string(xdebug)?, "preserve during cleanup");
    assert_eq!(f.updates()?[1]["installedVersions"], json!(["2.0"]));
    Ok(())
}

#[test]
fn php_extension_operations_use_one_confirmed_pty_and_preserve_copy_receipts() -> Result<()> {
    const CHILD: &str = "FLYENV_TEST_PHP_EXTENSION_PREFIX";
    let Some(prefix) = env::var_os(CHILD) else {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        seed(&root)?;
        let status = Command::new(env::current_exe()?)
            .args([
                "--exact",
                "php_extension_operations_use_one_confirmed_pty_and_preserve_copy_receipts",
            ])
            .env(CHILD, &root)
            .env("HOME", &root)
            .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
            .status()?;
        assert!(status.success());
        let changes = fs::read_to_string(root.join("mutations"))?;
        let trust = "brew trust shivammathur/extensions";
        let install = format!("brew install --formula --verbose {YAML}");
        assert_eq!(
            changes.lines().collect::<Vec<_>>(),
            [
                trust,
                trust,
                &install,
                trust,
                &install,
                trust,
                &install,
                &format!("brew upgrade --formula --verbose {XDEBUG}"),
                &format!("brew upgrade --formula --verbose {HTTP}"),
                &format!("brew cleanup --verbose {XDEBUG}"),
            ]
        );
        return Ok(());
    };
    let root = Path::new(&prefix);
    assert!(root.join("php-test").is_file());
    assert_eq!(
        fs::read(root.join("brew"))?,
        include_bytes!("../../../tests/fixtures/server-catalog/php.py")
    );
    let keg = root.join("Cellar/php@8.4/8.4.22");
    let dir = keg.join("extensions");
    let f = Fixture {
        app: AppContext::open(root.join("data"))?,
        brew: root.join("brew"),
        bin: keg.join("sbin/php-fpm"),
    };
    let scanned = f.call("php.scan", json!({"dirs":[]}))?;
    assert!(
        scanned
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["bin"] == json!(f.bin) && row["source"] == "Homebrew"),
        "{scanned}"
    );
    let rows = f.updates()?;
    assert_eq!(rows.as_array().unwrap().len(), 2);
    assert_eq!(rows[0]["formula"], XDEBUG);
    assert_eq!(rows[1]["formula"], HTTP);
    assert!(
        rows.as_array()
            .unwrap()
            .iter()
            .all(|row| row["eligible"] == true)
    );
    let calls = fs::read_to_string(root.join("calls"))?;
    assert!(calls.contains("brew info --json=v2 --installed --formula"));
    assert!(!calls.contains(YAML), "{calls}");
    check_admission(&f, &rows);
    assert!(!root.join("mutations").exists());
    check_install(&f, root, &dir)?;
    check_upgrades(&f, &rows, &dir)?;
    check_removals(&f, &dir)?;
    assert_eq!(fs::read_to_string(keg.join("php.ini"))?, "[PHP]\n");
    Ok(())
}
