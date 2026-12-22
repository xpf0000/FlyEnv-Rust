#![cfg(target_os = "macos")]
use flyenv_core::files::export_config;
use flyenv_module_api::module::ConfigProvider;
use flyenv_platform::version_cache::VersionCache;
use flyenv_rustfs::RustFsModule;
use std::{
    fs,
    os::unix::fs::{MetadataExt, PermissionsExt, symlink},
    sync::Arc,
};

#[test]
fn conflict_noop_retry_and_snapshot_boundaries() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let app = root.join("app");
    fs::create_dir(&app).unwrap();
    let module = RustFsModule::new(
        &app,
        Arc::new(VersionCache::new(app.join("versions"))),
        Default::default(),
    )
    .unwrap();
    let doc = module.read().unwrap();
    assert_eq!(doc.text, "");
    assert_eq!(doc.path.metadata().unwrap().mode() & 0o077, 0);
    let old = "# 手改\r\nCUSTOM=a=b\r\n";
    fs::write(&doc.path, old).unwrap();
    assert_eq!(
        module.save("stale", &doc.revision).unwrap_err().code,
        "conflict"
    );
    let updated = module.read().unwrap();
    let id = doc.path.metadata().unwrap().ino();
    module.save(&updated.text, &updated.revision).unwrap();
    assert_eq!(id, doc.path.metadata().unwrap().ino());
    fs::set_permissions(&doc.path, fs::Permissions::from_mode(0o400)).unwrap();
    assert!(module.save("readonly", &updated.revision).is_err());
    assert_eq!(fs::read_to_string(&doc.path).unwrap(), old);
    fs::set_permissions(&doc.path, fs::Permissions::from_mode(0o600)).unwrap();
    let edited = module
        .save("RUSTFS_REGION=test\nCUSTOM=a=b\n", &updated.revision)
        .unwrap();
    assert_eq!(edited.text, "RUSTFS_REGION=test\r\nCUSTOM=a=b\r\n");
    let dir = root.join("export");
    fs::create_dir(&dir).unwrap();
    let input = root.join("input.conf");
    fs::write(&input, old).unwrap();
    let linked = dir.join("link");
    symlink(&input, &linked).unwrap();
    for bad in [&doc.path, &linked, &dir, &dir.join("missing/out")] {
        assert!(export_config(bad, &app, "blocked").is_err());
    }
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    for dest in [root.join("snapshot.conf"), dir.join("snapshot.conf")] {
        export_config(&dest, &app, &edited.text).unwrap();
        assert_eq!(fs::read_to_string(dest).unwrap(), edited.text);
    }
    assert_eq!(fs::read_to_string(input).unwrap(), old);
    assert_eq!(fs::read_to_string(doc.path).unwrap(), edited.text);
}
