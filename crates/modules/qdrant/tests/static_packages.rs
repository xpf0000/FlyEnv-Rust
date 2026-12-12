#![cfg(target_os = "macos")]
use flyenv_module_api::{download::TransferState, module::SoftwareModule};
use flyenv_platform::version_cache::VersionCache;
use flyenv_qdrant::QdrantModule;
use std::{path::Path, sync::Arc};

fn instance(home: &Path) -> QdrantModule {
    QdrantModule::new(
        home,
        Arc::new(VersionCache::new(home.join("versions"))),
        Default::default(),
    )
    .unwrap()
}

#[test]
fn only_static_versions_from_the_current_catalog_are_admitted() {
    let temp = tempfile::tempdir().unwrap();
    let module = instance(temp.path());
    let versions = module.versions().expect("missing Qdrant Static provider");
    assert!(module.manifest().capabilities.contains(&"versions"));
    assert!(module.package_catalog().is_none());
    assert!(versions.requires_delete_phrase());
    assert!(versions.install("1.18.3").is_err());
    assert!(versions.install("../home").is_err());
    assert!(versions.uninstall_confirmed("1.18.3", None).is_err());
    assert_eq!(versions.progress().unwrap().state, TransferState::Idle);
}

#[test]
#[ignore = "Reads the live catalog and a prefix of the latest official macOS tarball"]
fn cancelling_a_bad_cache_redownload_discards_the_partial_file() {
    use std::{
        fs,
        time::{Duration, Instant},
    };
    let temp = tempfile::tempdir().unwrap();
    let module = instance(temp.path());
    let versions = module.versions().unwrap();
    let list = versions.catalog().unwrap();
    let target = &list[0].version;
    println!("{} releases, {}", list.len(), list[0].url);
    let cache = temp
        .path()
        .join(format!("qdrant/cache/qdrant-{target}.tar.gz"));
    fs::write(&cache, b"corrupt").unwrap();
    versions.install(target).unwrap();
    assert!(versions.install(target).is_err());
    let deadline = Instant::now() + Duration::from_secs(90);
    loop {
        let state = versions.progress().unwrap();
        if state.bytes > 0 {
            println!(
                "Cancelling after {} bytes, source {:?}",
                state.bytes, state.metadata_source
            );
            assert_eq!(state.metadata_source, Some("GitHub release asset digest"));
            versions.cancel().unwrap();
            break;
        }
        assert!(
            state.state == TransferState::Downloading && Instant::now() < deadline,
            "{state:?}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    module.shutdown().unwrap();
    assert_eq!(versions.progress().unwrap().state, TransferState::Cancelled);
    assert_eq!(module.installations().unwrap().installation_revision(), 0);
    assert!(!cache.exists());
    assert_eq!(
        fs::read_dir(temp.path().join("qdrant/packages"))
            .unwrap()
            .count(),
        0
    );
    drop(module);
    drop(instance(temp.path()));
}

#[test]
#[ignore = "Requires FLYENV_QDRANT_ARCHIVE=qdrant-<version>.tar.gz and GitHub metadata access"]
fn verified_tarball_install_discover_and_remove_before_initialization() {
    use std::{
        fs,
        path::PathBuf,
        time::{Duration, Instant},
    };
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().canonicalize().unwrap();
    let module = instance(&home);
    let versions = module.versions().unwrap();
    let source = PathBuf::from(std::env::var_os("FLYENV_QDRANT_ARCHIVE").unwrap());
    let name = source.file_name().unwrap().to_str().unwrap();
    let target = name
        .strip_prefix("qdrant-")
        .unwrap()
        .strip_suffix(".tar.gz")
        .unwrap();
    let cache = home.join("qdrant/cache").join(name);
    let package = home.join(format!("qdrant/packages/qdrant-{target}"));
    let row = || {
        versions
            .catalog()
            .unwrap()
            .into_iter()
            .find(|row| row.version == target)
            .unwrap()
    };
    assert!(!row().installed);
    fs::copy(&source, &cache).unwrap();
    if let Some(web) = std::env::var_os("FLYENV_QDRANT_WEB_UI") {
        fs::copy(web, home.join("qdrant/cache/qdrant-web-ui-v0.2.13.zip")).unwrap();
    }
    versions.install(target).unwrap();
    let deadline = Instant::now() + Duration::from_secs(180);
    loop {
        let state = versions.progress().unwrap();
        if state.state == TransferState::Installed {
            println!("{state:?}");
            assert_eq!(state.bytes, 0);
            assert_eq!(state.metadata_source, Some("GitHub release asset digest"));
            assert!(state.sha256.is_some());
            break;
        }
        assert!(
            matches!(
                state.state,
                TransferState::Downloading | TransferState::Verifying | TransferState::Installing
            ) && Instant::now() < deadline,
            "{state:?}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    let installed = module.installations().unwrap();
    assert_eq!(installed.installation_revision(), 1);
    assert!(
        installed
            .scan(&[])
            .unwrap()
            .iter()
            .any(|i| i.bin == package.join("qdrant")
                && i.version == target
                && i.source == "PoC"
                && i.install_dir == package)
    );
    let token = row().removal_identity.unwrap();
    assert_eq!(
        versions.uninstall_confirmed(target, Some(&token)).unwrap(),
        None
    );
    assert!(!package.exists() && cache.is_file() && !row().installed);
    assert_eq!(installed.installation_revision(), 2);
    assert!(versions.uninstall_confirmed(target, Some(&token)).is_err());
}

#[test]
#[ignore = "Checks the current digest status of the historical macOS 1.2.2 asset"]
fn a_release_without_a_publisher_digest_cannot_authorize_its_own_cache() {
    use std::{
        fs,
        time::{Duration, Instant},
    };
    let temp = tempfile::tempdir().unwrap();
    let module = instance(temp.path());
    let versions = module.versions().unwrap();
    assert!(
        versions
            .catalog()
            .unwrap()
            .iter()
            .any(|r| r.version == "1.2.2")
    );
    let cache = temp.path().join("qdrant/cache/qdrant-1.2.2.tar.gz");
    fs::write(&cache, b"untrusted contents").unwrap();
    versions.install("1.2.2").unwrap();
    let deadline = Instant::now() + Duration::from_secs(45);
    loop {
        let state = versions.progress().unwrap();
        if state.state == TransferState::Error {
            assert_eq!(state.bytes, 0);
            assert!(
                state.error.as_deref().unwrap().contains("no SHA-256"),
                "{state:?}"
            );
            break;
        }
        assert!(
            state.state == TransferState::Downloading && Instant::now() < deadline,
            "{state:?}"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(fs::read(cache).unwrap(), b"untrusted contents");
    assert_eq!(
        fs::read_dir(temp.path().join("qdrant/packages"))
            .unwrap()
            .count(),
        0
    );
}
