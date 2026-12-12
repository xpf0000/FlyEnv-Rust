#![cfg(target_os = "macos")]
use flyenv_etcd::EtcdModule;
use flyenv_module_api::{download::TransferState, module::SoftwareModule};
use flyenv_platform::version_cache::VersionCache;
use std::{
    fs,
    path::Path,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

fn instance(home: &Path) -> EtcdModule {
    EtcdModule::new(
        home,
        Arc::new(VersionCache::new(home.join("versions"))),
        Default::default(),
    )
    .unwrap()
}

#[test]
fn static_operations_require_a_listed_release_and_an_owned_installation() {
    let home = tempfile::tempdir().unwrap();
    let module = instance(home.path());
    let versions = module.versions().expect("missing static version provider");
    assert!(module.manifest().capabilities.contains(&"versions"));
    assert!(versions.install("../profiles").is_err());
    assert!(versions.install("3.6.17").is_err());
    assert!(versions.uninstall("3.6.17").is_err());
    assert_eq!(versions.progress().unwrap().state, TransferState::Idle);
}

#[test]
#[ignore = "Downloads an official macOS prebuilt ZIP under a temporary data root"]
fn official_zip_install_scan_uninstall_reopen_and_retry() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().canonicalize().unwrap();
    let mut version = String::new();
    for attempt in 0..3 {
        let module = instance(&home);
        let versions = module.versions().unwrap();
        let rows = versions.catalog().unwrap();
        if attempt == 0 {
            assert!(!rows.is_empty());
            version = rows[0].version.clone();
            println!("{} releases, testing {}", rows.len(), rows[0].url);
        }
        let package = home.join("etcd/packages").join(format!("etcd-{version}"));
        let zip = home.join("etcd/cache").join(format!("etcd-{version}.zip"));
        if attempt == 2 {
            fs::write(&zip, b"invalidated cache").unwrap();
        }
        let config = fs::read(home.join("etcd/etcd.yaml")).unwrap();
        versions.install(&version).unwrap();
        assert!(versions.install(&version).is_err());
        let until = Instant::now() + Duration::from_secs(1200);
        loop {
            let progress = versions.progress().unwrap();
            match progress.state {
                TransferState::Installed => {
                    println!(
                        "attempt {attempt}, {} bytes, {:?}",
                        progress.bytes, progress.metadata_source
                    );
                    if attempt == 1 {
                        assert_eq!(progress.bytes, 0)
                    } else {
                        assert!(progress.bytes > 0);
                        assert!(progress.sha256.is_some())
                    }
                    break;
                }
                TransferState::Downloading
                | TransferState::Verifying
                | TransferState::Installing
                    if Instant::now() < until =>
                {
                    thread::sleep(Duration::from_millis(100))
                }
                _ => panic!("{progress:?}"),
            }
        }
        use std::os::unix::fs::PermissionsExt;
        for name in ["etcd", "etcdctl", "etcdutl"] {
            assert_ne!(
                package.join(name).metadata().unwrap().permissions().mode() & 0o111,
                0
            );
        }
        let bin = package.join("etcd");
        let report = module.installations().unwrap().scan(&[]).unwrap();
        assert!(report.iter().any(|i| i.bin == bin
            && i.version == version
            && i.source == "PoC"
            && i.install_dir == package));
        assert!(
            versions
                .catalog()
                .unwrap()
                .iter()
                .any(|r| r.version == version && r.installed && r.managed)
        );
        versions.uninstall(&version).unwrap();
        assert!(!package.exists());
        assert!(zip.is_file());
        assert_eq!(fs::read(home.join("etcd/etcd.yaml")).unwrap(), config);
        assert!(
            versions
                .catalog()
                .unwrap()
                .iter()
                .any(|r| r.version == version && !r.installed && !r.managed)
        );
    }
}
