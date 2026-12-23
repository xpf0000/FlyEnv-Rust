#![cfg(target_os = "macos")]

use flyenv_application::AppContext;
use flyenv_frp::FrpModule;
use flyenv_kafka::KafkaModule;
use flyenv_module_api::module::VersionProvider;
use flyenv_platform::{paths::macos_default_root, version_cache::VersionCache};
use serde_json::{Value, json};
use std::{
    env, fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::Path,
    process::Command,
    sync::Arc,
};

fn binary(path: &Path) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn remove(module: &dyn VersionProvider, dir: &Path) {
    let row = module.catalog().unwrap().remove(0);
    assert!(row.installed && row.managed);
    assert!(!dir.join(".flyenv-install.json").exists());
    module
        .uninstall_confirmed(&row.version, row.removal_identity.as_deref())
        .unwrap();
    assert!(!dir.exists());
}

#[test]
fn original_installations_in_the_selected_profile() {
    if env::var_os("FLYENV_ORIGINAL_VERSION_FIXTURE").is_none() {
        let temp = tempfile::Builder::new()
            .prefix("flyenv-original-versions-")
            .tempdir()
            .unwrap();
        let home = temp.path().canonicalize().unwrap();
        let status = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "original_installations_in_the_selected_profile",
                "--nocapture",
            ])
            .current_dir(&home)
            .env("HOME", &home)
            .env("FLYENV_ORIGINAL_VERSION_FIXTURE", "1")
            .env_remove("FLYENV_DATA_ROOT")
            .env_remove("FLYENV_POC_HOME")
            .status()
            .unwrap();
        assert!(status.success() && home.join("passed").exists());
        return;
    }
    let home = env::current_dir().unwrap();
    assert_eq!(env::var_os("HOME").unwrap(), home.as_os_str());
    assert!(
        home.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("flyenv-original-versions-")
    );
    let root = macos_default_root(&home);
    let old = home.join("Library/PhpWebStudy");
    let app_dir = old.join("app");
    let other = home.join("Library/FlyEnv/app/nodejs/v22.21.0/bin/node");
    binary(&other);
    let node = app_dir.join("nodejs/v22.21.0/bin/node");
    binary(&node);
    let app = AppContext::open(root.clone()).unwrap();
    let read = || -> Value {
        serde_json::from_str(&app.request("node.ext.localVersions", "{}").unwrap()).unwrap()
    };
    let local = read();
    assert_eq!(local["versions"][0]["bin"], json!(node));
    let token = &local["versions"][0]["removalIdentity"];
    assert!(token.is_string());
    let args = json!({"version":"22.21.0","confirmed":true,"removalIdentity":token}).to_string();
    fs::create_dir_all(old.join("env")).unwrap();
    symlink(app_dir.join("nodejs/v22.21.0/bin"), old.join("env/node")).unwrap();
    assert!(app.request("node.uninstall", &args).is_err());
    fs::remove_file(old.join("env/node")).unwrap();
    app.request("node.uninstall", &args).unwrap();
    assert!(!node.exists() && other.is_file() && read()["versions"].as_array().unwrap().is_empty());
    app.shutdown().unwrap();

    for name in ["frpc", "frps"] {
        let dir = app_dir.join(name).join("0.72.0");
        let bin = dir.join(name);
        binary(&bin);
        let cache = root.join(name).join("cache");
        let arch = if cfg!(target_arch = "aarch64") {
            "arm64"
        } else {
            "amd64"
        };
        let verify = |module: &dyn VersionProvider| {
            fs::create_dir_all(&cache).unwrap();
            fs::write(
                cache.join(format!("frp-darwin-{arch}.json")),
                r#"["0.72.0"]"#,
            )
            .unwrap();
            remove(module, &dir);
        };
        if name == "frpc" {
            verify(&FrpModule::<true>::new(&root).unwrap());
        } else {
            verify(&FrpModule::<false>::new(&root).unwrap());
        }
    }
    let kafka = KafkaModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Default::default(),
        Arc::new(|_| Ok(vec![])),
    )
    .unwrap();
    let cache = root.join("kafka/cache");
    fs::create_dir_all(&cache).unwrap();
    fs::write(cache.join("apache-kafka-2.13.json"), r#"[["4.3.1",true]]"#).unwrap();
    for dir in [
        app_dir.join("kafka/4.3.1"),
        app_dir.join("static-kafka-4.3.1"),
    ] {
        fs::create_dir_all(app_dir.join("kafka/4.3.1")).unwrap();
        let bin = dir.join("bin/kafka-server-start.sh");
        binary(&bin);
        fs::create_dir_all(dir.join("libs")).unwrap();
        fs::write(dir.join("libs/kafka-clients-4.3.1.jar"), "fixture").unwrap();
        remove(&kafka, &dir);
    }
    fs::write(home.join("passed"), "ok").unwrap();
}
