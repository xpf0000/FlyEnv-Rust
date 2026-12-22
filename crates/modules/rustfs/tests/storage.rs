#![cfg(target_os = "macos")]
use flyenv_module_api::module::{InstallationProvider, SoftwareModule};
use flyenv_platform::{discovery_env::DiscoveryEnvironment, version_cache::VersionCache};
use flyenv_rustfs::RustFsModule;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    sync::Arc,
};

#[test]
fn revalidate_picked_and_legacy_volumes_across_sessions() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let dirs = [root.join("a"), root.join("b")];
    for dir in &dirs {
        fs::create_dir(dir).unwrap();
        let file = dir.join("rustfs");
        fs::write(&file, "#!/bin/sh\necho rustfs 1.0.7\n").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let open = || {
        let module = RustFsModule::new(
            &root,
            Arc::new(VersionCache::new(root.join("cache"))),
            Arc::new(DiscoveryEnvironment::default()),
        )
        .unwrap();
        let rows = module.scan(&dirs).unwrap();
        assert!(
            dirs.iter()
                .all(|d| rows.iter().any(|r| r.bin == d.join("rustfs")))
        );
        module
    };
    let bin = dirs[0].join("rustfs");
    let owner = root.join("rustfs");
    let path = root.join("旧 volume '");
    let moved = root.join("moved");
    let store = owner.join("storage.json");
    let module = open();
    fs::create_dir(&path).unwrap();
    fs::write(
        &store,
        format!(r#"{{"{}":"{}"}}"#, bin.display(), path.display()),
    )
    .unwrap();
    assert_eq!(module.service_data_directory(&bin).unwrap(), path);
    drop(module);
    fs::rename(&path, &moved).unwrap();
    symlink(&moved, &path).unwrap();
    let module = open();
    assert!(module.service_data_directory(&bin).is_err());
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert!(module.service_data_directory(&bin).is_err());
    assert_eq!(
        module.picked_service_data_directory(&bin, &path).unwrap(),
        path
    );
    let saved = fs::read(&store).unwrap();
    for denied in [&dirs[1], &owner.join("probe"), &root] {
        assert!(module.picked_service_data_directory(&bin, denied).is_err());
        assert_eq!(fs::read(&store).unwrap(), saved);
    }
    drop(module);
    let module = open();
    assert_eq!(module.service_data_directory(&bin).unwrap(), path);
    fs::rename(&path, root.join("again")).unwrap();
    fs::create_dir(&path).unwrap();
    assert!(module.service_data_directory(&bin).is_err());
    fs::write(&bin, "replaced").unwrap();
    assert!(module.picked_service_data_directory(&bin, &path).is_err());
    assert_eq!(fs::read(store).unwrap(), saved);
}
