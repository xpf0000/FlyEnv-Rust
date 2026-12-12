#![cfg(unix)]
use flyenv_module_api::{
    module::InstallationProvider,
    preferences::{VersionPreferences, VersionPreferencesProvider},
};
use flyenv_node::NodeModule;
use std::{fs, os::unix::fs::PermissionsExt};

#[test]
fn dependencies_use_the_confirmed_path_after_rescanning_user_directories() {
    let root = tempfile::tempdir().unwrap();
    let node = NodeModule::with_discovery(
        root.path(),
        std::sync::Arc::new(flyenv_platform::version_cache::VersionCache::new(
            root.path().into(),
        )),
        Default::default(),
        Default::default(),
        std::sync::Arc::new(|| Ok(false)),
    )
    .unwrap();
    let selected_after_scan = || {
        let prev = node.get_preferences().unwrap();
        let rows = node.scan(&prev.dirs).unwrap();
        flyenv_node::confirmed_selection(&prev, &node.get_preferences().unwrap(), &rows)
    };
    let dirs = ["first node", "second node"].map(|name| root.path().join(name));
    for dir in &dirs {
        fs::create_dir(dir).unwrap();
        fs::write(dir.join("node"), "#!/bin/sh\necho v22.14.0\n").unwrap();
        fs::set_permissions(dir.join("node"), fs::Permissions::from_mode(0o755)).unwrap();
    }
    assert_eq!(selected_after_scan().unwrap_err().code, "nodeSelection");
    let selected = dirs[1].join("node").canonicalize().unwrap();
    node.scan(&dirs).unwrap();
    node.save_preferences(VersionPreferences {
        dirs: dirs.to_vec(),
        selected: selected.to_str().unwrap().into(),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(selected_after_scan().unwrap(), selected);
    fs::rename(&selected, selected.with_extension("away")).unwrap();
    assert_eq!(selected_after_scan().unwrap_err().code, "nodeSelection");
    assert_eq!(
        node.get_preferences().unwrap().selected,
        selected.to_str().unwrap()
    );
}
