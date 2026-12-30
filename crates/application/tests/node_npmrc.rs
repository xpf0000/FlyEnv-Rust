#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::Path,
    process::Command,
};

#[test]
fn node_user_config_is_profile_bound() {
    if let Some(profile) = env::var_os("FLYENV_NPMRC_FIXTURE") {
        let profile = Path::new(&profile);
        assert!(
            profile
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("flyenv-npmrc-")
        );
        assert_eq!(env::var_os("HOME").as_deref(), Some(profile.as_os_str()));
        assert_eq!(fs::read_to_string(profile.join("fixture")).unwrap(), "test");
        exercise(profile);
        return;
    }
    let dir = tempfile::Builder::new()
        .prefix("flyenv-npmrc-")
        .tempdir()
        .unwrap();
    let home = dir.path().canonicalize().unwrap();
    fs::write(home.join("fixture"), "test").unwrap();
    let ok = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "node_user_config_is_profile_bound",
            "--nocapture",
        ])
        .env("FLYENV_NPMRC_FIXTURE", &home)
        .env("HOME", &home)
        .env("ZDOTDIR", &home)
        .env("FLYENV_DATA_ROOT", home.join("legacy"))
        .env("npm_config_userconfig", home.join("override"))
        .env_remove("FLYENV_POC_HOME")
        .status()
        .unwrap();
    assert!(ok.success());
}

fn exercise(home: &Path) {
    let file = home.join(".npmrc");
    let root = home.join("Library/Application Support/FlyEnv");
    // A broken desktop plugin registry must not block built-in configuration
    // routes or be replaced while those routes save unrelated preferences.
    let catalog = home.join("legacy/plugins.json");
    fs::create_dir_all(catalog.parent().unwrap()).unwrap();
    fs::write(&catalog, "{invalid").unwrap();
    let app = AppContext::open(root).unwrap();
    assert_eq!(
        app.request("plugins.catalog", "{}").unwrap_err().code,
        "plugin_state"
    );
    let target = r#"{"target":"npmrc"}"#;
    let read = || app.request("node.configRead", target);
    let current = || serde_json::from_str::<Value>(&read().unwrap()).unwrap();
    let save = |text: &str, rev: &Value| {
        app.request(
            "node.configSave",
            &json!({"text":text,"revision":rev}).to_string(),
        )
    };
    assert_eq!(read().unwrap_err().code, "missing");
    assert!(!file.exists());
    fs::write(&file, "").unwrap();
    assert_eq!(current()["text"], "");
    assert_eq!(
        app.config_file_for_reveal_target("node", Some("npmrc"))
            .unwrap(),
        file
    );
    assert!(app.request("node.configRead", "{}").is_err());
    assert!(
        app.request("node.configRead", r#"{"target":"../.npmrc"}"#)
            .is_err()
    );
    fs::write(&file, "audit=false\r\n").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    let original = current();
    let isolated = AppContext::open(home.join("other-profile")).unwrap();
    assert!(isolated.request("node.configRead", target).is_err());
    assert!(
        isolated
            .request(
                "node.configSave",
                &json!({"text":"wrong profile","revision": original["revision"]}).to_string()
            )
            .is_err()
    );
    isolated.shutdown().unwrap();
    assert_eq!(current(), original);
    let saved = save("audit=true\n", &original["revision"]).unwrap();
    assert_eq!(fs::read(&file).unwrap(), b"audit=true\r\n");
    assert_eq!(fs::read_to_string(catalog).unwrap(), "{invalid");
    assert_eq!(
        fs::metadata(&file).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(serde_json::from_str::<Value>(&saved).unwrap(), current());
    assert_eq!(
        save("stale", &original["revision"]).unwrap_err().code,
        "conflict"
    );
    let doc = current();
    fs::write(&file, "external").unwrap();
    assert_eq!(
        save("stale", &doc["revision"]).unwrap_err().code,
        "conflict"
    );
    let doc = current();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o400)).unwrap();
    assert!(save("bad", &doc["revision"]).is_err());
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    let other = home.join("override");
    fs::rename(&file, &other).unwrap();
    symlink(&other, &file).unwrap();
    assert!(read().is_err());
    assert!(save("bad", &doc["revision"]).is_err());
    fs::remove_file(&file).unwrap();
    fs::hard_link(&other, &file).unwrap();
    assert!(read().is_err());
    assert!(save("bad", &doc["revision"]).is_err());
    assert_eq!(fs::read_to_string(&other).unwrap(), "external");
    app.shutdown().unwrap();
}
