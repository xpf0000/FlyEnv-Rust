//! Run only from the private, loopback-only governance guest.
#![cfg(target_os = "linux")]
use flyenv_module_api::{
    module::{ConfigProvider, InstallationProvider, ServiceProvider},
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Phase, ServiceAction},
};
use flyenv_platform::{paths::ServerPaths, version_cache::VersionCache};
use flyenv_rnacos::RnacosModule;
use std::{env, fs, os::unix::fs::MetadataExt, path::Path, process::Command, sync::Arc};

#[test]
#[ignore = "requires an original Rnacos store in the private Linux guest"]
fn reopen_previous_desktop() {
    assert_eq!(env::var("FLYENV_GOVERNANCE_GUEST").as_deref(), Ok("1"));
    let paths = ServerPaths::current().unwrap();
    let root = &paths.run;
    assert_eq!(root, Path::new("/home/fly/.config/FlyEnv"));
    let server = paths.server.join("rnacos");
    let data = server.join("data");
    let config = server.join("rnacos.env");
    let text = fs::read(&config).unwrap();
    let marker = root.join("rnacos/data.identity");
    let ids =
        || [&data, &data.join("index"), &data.join("log_1")].map(|p| p.metadata().unwrap().ino());
    let before = ids();

    assert!(!marker.exists());
    for (round, version) in ["0.7.10", "0.8.6", "0.8.6"].into_iter().enumerate() {
        let m = RnacosModule::new(
            root,
            Arc::new(VersionCache::new(root.join("versions"))),
            Default::default(),
        )
        .unwrap();
        let bin = paths.app.join("rnacos").join(version).join("rnacos");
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

        let live = m.control(ServiceAction::Start, Some(&bin)).unwrap();
        assert_eq!(live.state, Phase::Running);
        let read = Command::new("/bin/busybox")
            .args([
                "wget",
                "-qO-",
                "http://127.0.0.1:8848/nacos/v1/cs/configs?dataId=private&group=DEFAULT_GROUP",
            ])
            .output()
            .unwrap();
        let end = m.control(ServiceAction::Stop, Some(&bin)).unwrap();
        assert_eq!(end.state, Phase::Stopped);
        assert!(read.status.success(), "{:?}", read.stderr);
        assert_eq!(read.stdout, b"retained");
        assert_eq!(ids(), before);
        assert_eq!(fs::read(&config).unwrap(), text);

        assert!(marker.is_file() && !data.join(".flyenv-release").exists());
        println!(
            "Linux Rnacos {version} round {round} reopened, retained original data and configuration"
        );
        fs::write(server.join(format!("rnacos-{version}-start-out.log")), "").unwrap();
    }
}
