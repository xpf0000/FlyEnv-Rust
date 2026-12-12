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
    for attempt in 0..2 {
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
        if attempt == 0 {
            // One real download covers both bad cache recovery and fresh publication.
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
                _ => {
                    assert!(!package.exists(), "An incomplete package was published");
                    panic!("{progress:?}")
                }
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

#[test]
#[ignore = "Requires an official etcd-X.Y.Z.zip and access to the publisher checksums"]
fn cached_zip_must_match_publisher_and_active_member_cannot_be_removed() {
    use flyenv_module_api::service::{Phase, ServiceAction};
    use std::net::TcpListener;
    let source = std::path::PathBuf::from(std::env::var_os("FLYENV_TEST_ETCD_ZIP").unwrap());
    let name = source.file_name().unwrap().to_str().unwrap();
    let version = name
        .strip_prefix("etcd-")
        .and_then(|s| s.strip_suffix(".zip"))
        .unwrap();
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().canonicalize().unwrap();
    let app = instance(&home);
    let cache = home.join("etcd/cache");
    fs::create_dir_all(&cache).unwrap();
    let zip = cache.join(name);
    fs::copy(&source, &zip).unwrap();
    let versions = app.versions().unwrap();
    assert!(
        versions
            .catalog()
            .unwrap()
            .iter()
            .any(|r| r.version == version && !r.installed)
    );
    versions.install(version).unwrap();
    let until = Instant::now() + Duration::from_secs(100);
    loop {
        let state = versions.progress().unwrap();
        if state.state == TransferState::Installed {
            assert_eq!(state.bytes, 0);
            break;
        }
        assert!(
            Instant::now() < until
                && matches!(
                    state.state,
                    TransferState::Downloading
                        | TransferState::Verifying
                        | TransferState::Installing
                ),
            "{state:?}"
        );
        thread::sleep(Duration::from_millis(50))
    }
    let bin = home.join(format!("etcd/packages/etcd-{version}/etcd"));
    assert!(
        versions
            .catalog()
            .unwrap()
            .iter()
            .any(|r| r.version == version && r.installed)
    );
    let installed = app.installations().unwrap();
    assert_eq!(installed.installation_revision(), 1);
    assert!(
        installed
            .scan(&[])
            .unwrap()
            .iter()
            .any(|row| row.bin == bin && row.version == version && row.source == "PoC")
    );
    let config = app.config().unwrap();
    let current = config.read().unwrap();
    let client = TcpListener::bind("127.0.0.1:0").unwrap();
    let peer = TcpListener::bind("127.0.0.1:0").unwrap();
    let text = current
        .text
        .replace(
            ":2379",
            &format!(":{}", client.local_addr().unwrap().port()),
        )
        .replace(":2380", &format!(":{}", peer.local_addr().unwrap().port()));
    config.save(&text, &current.revision).unwrap();
    drop((client, peer));
    let service = app.service().unwrap();
    let live = service
        .control(ServiceAction::StartVersion, Some(&bin))
        .unwrap();
    assert_eq!(live.state, Phase::Running);
    assert_eq!(versions.uninstall(version).unwrap_err().code, "running");
    let token = versions
        .catalog()
        .unwrap()
        .into_iter()
        .find(|row| row.version == version)
        .unwrap()
        .removal_identity
        .unwrap();
    let receipt = bin.with_file_name(".flyenv-install.json");
    let before = fs::read(&receipt).unwrap();
    fs::rename(&receipt, receipt.with_extension("old")).unwrap();
    fs::write(&receipt, before).unwrap();
    assert!(versions.uninstall_confirmed(version, Some(&token)).is_err());
    versions.catalog().unwrap();
    assert!(versions.uninstall_confirmed(version, Some(&token)).is_err());
    assert_eq!(service.status().unwrap().pid, live.pid);
    assert!(bin.is_file());
    assert_eq!(
        service
            .control(ServiceAction::Stop, Some(&bin))
            .unwrap()
            .state,
        Phase::Stopped
    );
    versions.uninstall(version).unwrap();
    assert_eq!(installed.installation_revision(), 2);
    assert!(!bin.exists());
    assert!(zip.is_file());
    assert_eq!(config.read().unwrap().text, text);
    assert!(
        home.join(format!("etcd/profiles/{version}/data/member/snap/db"))
            .is_file()
    );
    println!(
        "verified cached {version}, running PID {:?} protected, stopped, removed only package",
        live.pid
    );
}
