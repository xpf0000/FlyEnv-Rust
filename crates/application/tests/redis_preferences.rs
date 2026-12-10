#![cfg(unix)]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::Path,
    process::Command,
};

fn call(app: &AppContext, route: &str, args: &Value) -> Value {
    serde_json::from_str(&app.request(route, &args.to_string()).unwrap()).unwrap()
}

#[test]
fn redis_current_is_explicit_persistent_and_separate_from_execution_authority() {
    const ROOT: &str = "FLYENV_TEST_REDIS_PREFERENCES_ROOT";
    let Some(directory) = std::env::var_os(ROOT) else {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let custom = root.join("custom");
        fs::create_dir_all(custom.join("bin")).unwrap();
        let bin = custom.join("bin/redis-server");
        fs::write(&bin, "#!/bin/sh\necho 'Redis server v=70.2.1'\n").unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        let result = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "redis_current_is_explicit_persistent_and_separate_from_execution_authority",
            ])
            .env(ROOT, &root)
            .env("FLYENV_ARCH_REDIS", "1")
            .env("FLYENV_DATA_ROOT", root.join("legacy"))
            .env("HOMEBREW_CELLAR", root.join("cellar"))
            .env("HOME", &root)
            .env("PATH", &custom)
            .status()
            .unwrap();
        assert!(result.success());
        return;
    };
    let root = Path::new(&directory);
    let data = root.join("data");
    let custom = root.join("custom");
    let bin = custom.join("bin/redis-server");
    let empty = json!({"dirs":[], "notes":{}, "selected":""});
    let target = json!({"bin":bin});
    let scan = json!({"dirs":[custom]});
    let profile =
        json!({"dirs":[custom], "notes":{(bin.to_str().unwrap()):"local"}, "selected":bin});
    let app = AppContext::open(data.clone()).unwrap();
    assert_eq!(call(&app, "redisPreferences.get", &json!({})), empty);
    assert_eq!(
        app.request("redisPreferences.save", &profile.to_string())
            .unwrap_err()
            .code,
        "selection"
    );
    let found = call(&app, "redis.scan", &scan);
    assert!(
        found
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["bin"] == target["bin"])
    );
    assert_eq!(call(&app, "redisPreferences.get", &json!({})), empty);
    assert_eq!(call(&app, "redisPreferences.save", &profile), profile);
    assert_eq!(call(&app, "nginxPreferences.get", &json!({})), empty);
    app.shutdown().unwrap();
    assert_eq!(
        app.request("redisPreferences.save", &empty.to_string())
            .unwrap_err()
            .code,
        "closed"
    );
    drop(app);

    let app = AppContext::open(data.clone()).unwrap();
    assert_eq!(call(&app, "redisPreferences.get", &json!({})), profile);
    assert_eq!(
        app.request("redis.start", &target.to_string())
            .unwrap_err()
            .code,
        "selection"
    );
    let mut invalid = profile.clone();
    invalid["dirs"] = json!(["relative"]);
    assert_eq!(
        app.request("redisPreferences.save", &invalid.to_string())
            .unwrap_err()
            .code,
        "preferences"
    );
    invalid["dirs"] = json!([custom]);
    invalid["selected"] = json!(root.join("unverified"));
    assert_eq!(
        app.request("redisPreferences.save", &invalid.to_string())
            .unwrap_err()
            .code,
        "selection"
    );

    fs::write(&bin, "#!/bin/sh\necho unrelated\n").unwrap();
    let refreshed = call(&app, "redis.scan", &scan);
    assert!(
        !refreshed
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["bin"] == target["bin"])
    );
    assert_eq!(
        app.request("redis.start", &target.to_string())
            .unwrap_err()
            .code,
        "selection"
    );
    assert_eq!(call(&app, "redisPreferences.get", &json!({})), profile);
    let mut edited = profile.clone();
    edited["notes"] = json!({});
    assert_eq!(call(&app, "redisPreferences.save", &edited), edited);

    let file = data.join("redis/preferences.json");
    let backup = root.join("saved.json");
    fs::rename(&file, &backup).unwrap();
    symlink(&backup, &file).unwrap();
    assert!(app.request("redisPreferences.get", "{}").is_err());
    assert!(
        app.request("redisPreferences.save", &empty.to_string())
            .is_err()
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&backup).unwrap()).unwrap(),
        edited
    );
    fs::remove_file(&file).unwrap();
    fs::rename(&backup, &file).unwrap();
    assert_eq!(call(&app, "redisPreferences.save", &empty), empty);
    drop(app);
    let app = AppContext::open(data).unwrap();
    assert_eq!(call(&app, "redisPreferences.get", &json!({})), empty);
}
