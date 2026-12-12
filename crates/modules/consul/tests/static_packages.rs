#![cfg(target_os = "macos")]
use flyenv_consul::ConsulModule;
use flyenv_module_api::{download::TransferState, module::SoftwareModule};
use flyenv_platform::version_cache::VersionCache;
use std::{fs, path::Path, sync::Arc};

fn instance(home: &Path) -> ConsulModule {
    ConsulModule::new(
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
    assert!(versions.requires_delete_phrase());
    assert!(versions.install("../home").is_err());
    assert!(versions.install("2.1.1").is_err());
    assert!(versions.uninstall("2.1.1").is_err());
    assert_eq!(versions.progress().unwrap().state, TransferState::Idle);
    assert!(!home.path().join("consul/packages").exists());
}

#[test]
#[ignore = "Fetches the official precompiled macOS ZIP and publisher checksum list"]
fn official_release_replaces_invalid_cache_and_reopens_without_redownloading() {
    use std::time::{Duration, Instant};
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().canonicalize().unwrap();
    for attempt in 0..2 {
        let module = instance(&home);
        let versions = module.versions().unwrap();
        let rows = versions.catalog().unwrap();
        let target =
            std::env::var("FLYENV_TEST_CONSUL_VERSION").unwrap_or_else(|_| rows[0].version.clone());
        let row = rows.iter().find(|r| r.version == target).unwrap();
        assert!(!row.installed);
        println!("{} rows, {}", rows.len(), row.url);
        let package = home.join(format!("consul/packages/consul-{target}"));
        let bin = package.join("consul");
        let name = format!("consul-{target}.zip");
        let zip = home.join("consul/cache").join(&name);
        if attempt == 0 {
            fs::write(&zip, b"broken").unwrap();
        }
        versions.install(&target).unwrap();
        assert!(versions.install(&target).is_err());
        let deadline = Instant::now() + Duration::from_secs(480);
        loop {
            let state = versions.progress().unwrap();
            if state.state == TransferState::Installed {
                println!(
                    "attempt {attempt}, {} bytes, {:?}",
                    state.bytes, state.sha256
                );
                assert_eq!(state.bytes == 0, attempt == 1);
                assert!(state.sha256.is_some());
                break;
            }
            assert!(
                Instant::now() < deadline
                    && matches!(
                        state.state,
                        TransferState::Downloading
                            | TransferState::Verifying
                            | TransferState::Installing
                    ),
                "{state:?}"
            );
            std::thread::sleep(Duration::from_millis(100));
        }
        if attempt == 0
            && let Some(dir) = std::env::var_os("FLYENV_TEST_CONSUL_KEEP_ZIP")
        {
            let mut output = fs::File::create_new(Path::new(&dir).join(name)).unwrap();
            std::io::copy(&mut fs::File::open(&zip).unwrap(), &mut output).unwrap();
        }
        let installed = module.installations().unwrap();
        assert_eq!(installed.installation_revision(), 1);
        let rows = installed.scan(&[]).unwrap();
        assert!(
            rows.iter().any(|r| r.version == target
                && r.source == "PoC"
                && r.bin == bin
                && r.install_dir == package),
            "{rows:?}"
        );
        let row = versions
            .catalog()
            .unwrap()
            .into_iter()
            .find(|r| r.version == target)
            .unwrap();
        assert!(row.installed && row.managed);
        let token = row.removal_identity.unwrap();
        assert_eq!(
            versions.uninstall_confirmed(&target, Some(&token)).unwrap(),
            None
        );
        assert!(versions.uninstall_confirmed(&target, Some(&token)).is_err());
        assert_eq!(installed.installation_revision(), 2);
        assert!(!package.exists());
        assert!(zip.is_file());
    }
}

#[test]
#[ignore = "Requires FLYENV_TEST_CONSUL_ZIP, publisher access and ephemeral loopback endpoints"]
fn replacing_the_receipt_does_not_stop_a_live_agent_even_after_catalog_refresh() {
    use flyenv_module_api::{
        preferences::VersionPreferences,
        service::{Phase, ServiceAction},
    };
    use std::{
        net::TcpListener,
        path::PathBuf,
        time::{Duration, Instant},
    };
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().canonicalize().unwrap();
    let module = instance(&home);
    let versions = module.versions().unwrap();
    let source = PathBuf::from(std::env::var_os("FLYENV_TEST_CONSUL_ZIP").unwrap());
    let name = source.file_name().unwrap().to_str().unwrap();
    let target = name
        .strip_prefix("consul-")
        .unwrap()
        .strip_suffix(".zip")
        .unwrap();
    let token = || {
        versions
            .catalog()
            .unwrap()
            .into_iter()
            .find(|r| r.version == target)
            .unwrap()
            .removal_identity
    };
    assert!(token().is_none());
    let cache = home.join("consul/cache").join(name);
    fs::copy(&source, &cache).unwrap();
    versions.install(target).unwrap();
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        let state = versions.progress().unwrap();
        if state.state == TransferState::Installed {
            assert_eq!(state.bytes, 0);
            break;
        }
        assert!(
            Instant::now() < deadline
                && matches!(
                    state.state,
                    TransferState::Downloading
                        | TransferState::Verifying
                        | TransferState::Installing
                ),
            "{state:?}"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    let bin = home.join(format!("consul/packages/consul-{target}/consul"));
    assert!(
        module
            .installations()
            .unwrap()
            .scan(&[])
            .unwrap()
            .iter()
            .any(|r| r.bin == bin)
    );
    module
        .preferences()
        .unwrap()
        .save_preferences(VersionPreferences {
            selected: bin.display().to_string(),
            ..Default::default()
        })
        .unwrap();
    let config = module.config().unwrap();
    let current = config.read().unwrap();
    let listeners: Vec<_> = (0..5)
        .map(|_| TcpListener::bind("127.0.0.1:0").unwrap())
        .collect();
    let ports: Vec<_> = listeners
        .iter()
        .map(|l| l.local_addr().unwrap().port())
        .collect();
    let mut settings: serde_json::Value = serde_json::from_str(&current.text).unwrap();
    settings["ports"] = serde_json::json!({"http":ports[0],"server":ports[1],"serf_lan":ports[2],"serf_wan":ports[3],"dns":ports[4],"https":-1,"grpc":-1,"grpc_tls":-1});
    settings["disable_update_check"] = true.into();
    let saved = config
        .save(&settings.to_string(), &current.revision)
        .unwrap();
    drop(listeners);
    let data = module.service_data_directory(&bin).unwrap();
    let service = module.service().unwrap();
    let running = service.control(ServiceAction::Start, Some(&bin)).unwrap();
    assert_eq!(running.state, Phase::Running);
    let first = token().unwrap();
    assert_eq!(versions.uninstall(target).unwrap_err().code, "running");
    let receipt = bin.with_file_name(".flyenv-install.json");
    let original = home.join("old-receipt");
    fs::rename(&receipt, &original).unwrap();
    fs::copy(&original, &receipt).unwrap();
    assert!(versions.uninstall_confirmed(target, Some(&first)).is_err());
    let replacement = token().unwrap();
    assert_ne!(first, replacement);
    assert!(versions.uninstall_confirmed(target, Some(&first)).is_err());
    assert_eq!(service.status().unwrap().pid, running.pid);
    assert!(bin.is_file());
    assert_eq!(
        versions
            .uninstall_confirmed(target, Some(&replacement))
            .unwrap(),
        None
    );
    assert_eq!(service.status().unwrap().state, Phase::Stopped);
    assert!(!bin.exists());
    assert_eq!(fs::read_to_string(saved.path).unwrap(), saved.text);
    assert!(data.join("node-id").is_file());
    assert!(cache.is_file());
    println!(
        "Protected PID {:?}, then confirmed stop and removal of {target}; retained config, data and ZIP",
        running.pid
    );
}
