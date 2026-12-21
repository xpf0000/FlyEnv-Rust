#![cfg(unix)]
use flyenv_module_api::{
    module::{InstallationProvider, LogProvider},
    preferences::{VersionPreferences, VersionPreferencesProvider},
};
use flyenv_mongodb::MongoModule;
use flyenv_platform::version_cache::VersionCache;
use std::{fs, os::unix::fs::PermissionsExt, path::Path, sync::Arc};

#[test]
fn scan_selects_mongod_and_keeps_distinct_binary_paths() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("data");
    let mongo = MongoModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Default::default(),
    )
    .unwrap();
    let dirs = ["first", "second", "shell"].map(|s| tmp.path().join(s));
    for (idx, dir) in dirs.iter().enumerate() {
        fs::create_dir_all(dir).unwrap();
        let bin = dir.join("mongod");
        let banner = if idx == 2 {
            "2.8.3"
        } else {
            "db version v7.0.34"
        };
        fs::write(
            &bin,
            format!("#!/bin/sh\ntest \"$1\" = --version && echo '{banner}'\n"),
        )
        .unwrap();
        fs::set_permissions(bin, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let list = mongo.scan(&dirs).unwrap();
    for dir in &dirs[..2] {
        assert!(
            list.iter()
                .any(|x| x.bin == dir.join("mongod").canonicalize().unwrap()
                    && x.version == "7.0.34")
        );
    }
    assert!(
        !list
            .iter()
            .any(|x| x.bin == dirs[2].join("mongod").canonicalize().unwrap())
    );
    assert!(mongo.get_preferences().unwrap().selected.is_empty());
    for dir in &dirs[0..2] {
        let bin = dir.join("mongod").canonicalize().unwrap();
        let pref = mongo
            .save_preferences(VersionPreferences {
                dirs: dirs.to_vec(),
                selected: bin.to_str().unwrap().into(),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(Path::new(&pref.selected), bin);
    }
    let kind = mongo.document_target(None).unwrap().kind;
    let log = root.join("mongodb/mongodb-7.0.log");
    fs::write(&log, "old").unwrap();
    let before = mongo.read_log(&kind, None).unwrap().cursor.unwrap();
    fs::rename(&log, log.with_extension("old")).unwrap();
    fs::write(&log, "replacement").unwrap();
    assert_eq!(
        mongo.clear_confirmed(&kind, &before.id).unwrap_err().code,
        "conflict"
    );
    assert_eq!(fs::read_to_string(&log).unwrap(), "replacement");
    let current = mongo.read_log(&kind, None).unwrap().cursor.unwrap();
    mongo.clear_confirmed(&kind, &current.id).unwrap();
    assert_eq!(fs::metadata(log).unwrap().len(), 0);
    for name in ["dbgate-start-out", "dbgate-start-error", "dbgate"] {
        let path = mongo.read_log(name, None).unwrap().path;
        fs::write(&path, name).unwrap();
        assert_eq!(mongo.read_log(name, None).unwrap().text, name);
    }
}
