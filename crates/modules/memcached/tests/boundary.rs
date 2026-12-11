#![cfg(unix)]
use flyenv_memcached::MemcachedModule;
use flyenv_module_api::{
    module::{ConfigProvider, InstallationProvider, ServiceProvider},
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::ServiceAction,
};
use flyenv_platform::version_cache::VersionCache;
use std::{fs, net::TcpListener, os::unix::fs::PermissionsExt, sync::Arc};
#[test]
fn replacement_and_startup_failure_keep_file_and_process_ownership() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("install");
    fs::create_dir(&dir).unwrap();
    let bin = dir.join("memcached");
    fs::write(&bin,"#!/bin/sh\nif [ \"$1\" = -V ]; then echo 'memcached 1.6.22'; exit 0; fi\necho 'this startup failed' >&2\nexit 12\n").unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    let bin = bin.canonicalize().unwrap();
    let module = MemcachedModule::new(
        root.path(),
        Arc::new(VersionCache::new(root.path().into())),
        Default::default(),
    )
    .unwrap();
    assert!(
        module
            .scan(&[dir])
            .unwrap()
            .iter()
            .any(|row| row.bin == bin)
    );
    module
        .save_preferences(VersionPreferences {
            selected: bin.to_str().unwrap().into(),
            ..Default::default()
        })
        .unwrap();
    let cfg = module.read().unwrap();
    let port = TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    module
        .save(&cfg.text.replace("11211", &port.to_string()), &cfg.revision)
        .unwrap();
    let log = root
        .path()
        .join("memcached/memcached-1.6.22-start-error.log");
    let outside = root.path().join("external");
    fs::write(&outside, b"do not change").unwrap();
    std::os::unix::fs::symlink(&outside, &log).unwrap();
    assert!(module.control(ServiceAction::Start, Some(&bin)).is_err());
    assert_eq!(fs::read(&outside).unwrap(), b"do not change");
    fs::remove_file(&log).unwrap();
    fs::write(&log, b"prior historical failure\n").unwrap();
    let err = module
        .control(ServiceAction::Start, Some(&bin))
        .unwrap_err();
    assert!(
        err.message.contains("this startup failed")
            && !err.message.contains("prior historical failure"),
        "{err}"
    );
    assert!(
        fs::read_to_string(log)
            .unwrap()
            .contains("prior historical failure")
    );
    let config = module.read().unwrap();
    fs::rename(&bin, bin.with_extension("old")).unwrap();
    fs::write(&bin, b"changed").unwrap();
    assert!(module.read().is_err());
    assert!(module.save(&config.text, &config.revision).is_err());
}
