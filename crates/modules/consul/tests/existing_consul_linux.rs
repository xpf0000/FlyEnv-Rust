//! Run only from the private, loopback-only governance guest.
#![cfg(target_os = "linux")]
use flyenv_consul::ConsulModule;
use flyenv_module_api::{
    module::{ConfigProvider, InstallationProvider, ServiceProvider},
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Phase, ServiceAction},
};
use flyenv_platform::{paths::ServerPaths, version_cache::VersionCache};
use std::{
    env, fs,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::Path,
    process::Command,
    sync::Arc,
};

#[test]
#[ignore = "requires an original Consul store in the private Linux guest"]
fn reopen_previous_desktop() {
    assert_eq!(env::var("FLYENV_GOVERNANCE_GUEST").as_deref(), Ok("1"));
    let paths = ServerPaths::current().unwrap();
    let root = &paths.run;
    assert_eq!(root, Path::new("/home/fly/.config/FlyEnv"));
    let server = paths.server.join("consul");
    let data = server.join("consul-2-data");
    let config = server.join("consul-2.json");
    let text = fs::read(&config).unwrap();
    let marker = root.join("consul/storage.json");
    let ids = || {
        [
            &data,
            &data.join("node-id"),
            &data.join("raft/wal/wal-meta.db"),
        ]
        .map(|p| p.metadata().unwrap().ino())
    };
    let before = ids();
    let node = fs::read(data.join("node-id")).unwrap();
    assert!(!marker.exists());
    for (round, version) in ["2.0.3", "2.0.3"].into_iter().enumerate() {
        let m = ConsulModule::new(
            root,
            Arc::new(VersionCache::new(root.join("versions"))),
            Default::default(),
        )
        .unwrap();
        let bin = paths.app.join("consul").join(version).join("consul");
        assert!(
            m.scan(&[])
                .unwrap()
                .iter()
                .any(|r| r.bin == bin && r.version == version)
        );
        m.save_preferences(VersionPreferences {
            selected: bin.display().to_string(),
            ..Default::default()
        })
        .unwrap();
        m.read().unwrap();
        assert_eq!(
            server.metadata().unwrap().permissions().mode() & 0o7777,
            0o755
        );
        let live = m.control(ServiceAction::Start, Some(&bin)).unwrap();
        assert_eq!(live.state, Phase::Running);
        let read = Command::new("/bin/busybox")
            .args([
                "wget",
                "-qO-",
                "http://127.0.0.1:8500/v1/kv/governance/reopen?raw",
            ])
            .output()
            .unwrap();
        let end = m.control(ServiceAction::Stop, Some(&bin)).unwrap();
        assert_eq!(end.state, Phase::Stopped);
        assert!(read.status.success(), "{:?}", read.stderr);
        assert_eq!(read.stdout, b"retained");
        assert_eq!(ids(), before);
        assert_eq!(fs::read(&config).unwrap(), text);
        assert_eq!(node, fs::read(data.join("node-id")).unwrap());
        assert!(marker.is_file() && !data.join(".flyenv-release").exists());
        println!(
            "Linux Consul {version} round {round} reopened, retained original data and configuration"
        );
        fs::write(server.join(format!("consul-{version}-start-out.log")), "").unwrap();
    }
}
