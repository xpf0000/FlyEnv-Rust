//! Invoked by tests/parity/verify-governance-legacy-linux.py inside a fresh offline VM.
#![cfg(target_os = "linux")]

use flyenv_etcd::EtcdModule;
use flyenv_module_api::{
    module::SoftwareModule,
    service::{Phase, ServiceAction},
};
use flyenv_platform::{paths::ServerPaths, version_cache::VersionCache};
use std::{env, fs, os::unix::fs::MetadataExt, path::Path, process::Command, sync::Arc};

#[test]
#[ignore = "requires the disposable Linux governance guest with seeded stores"]
fn original_desktop_member() {
    assert_eq!(env::var("FLYENV_GOVERNANCE_GUEST").as_deref(), Ok("1"));
    let paths = ServerPaths::current().unwrap();
    let root = &paths.run;
    assert_eq!(root, Path::new("/home/fly/.config/FlyEnv"));
    let version = env::var("FLYENV_GUEST_ETCD_VERSION").unwrap();
    assert!(matches!(version.as_str(), "3.7.1" | "3.6.14"));
    let install = paths.app.join("etcd").join(&version);
    let bin = install.join("etcd");
    let data = install.join("etcd-flyenv-test.etcd");
    let db = data.join("member/snap/db");
    let wal = data.join("member/wal");
    let identities = || [&data, &db, &wal].map(|p| p.metadata().unwrap().ino());
    let before = identities();
    let receipt = root
        .join("etcd/profiles")
        .join(&version)
        .join(".flyenv-legacy-member");
    let log = paths
        .server
        .join("etcd")
        .join(format!("etcd-{version}-start-out.log"));
    let locked = env::var_os("FLYENV_GUEST_WAL_BUSY").is_some();
    for attempt in 1..=2 {
        let app = EtcdModule::new(
            root,
            Arc::new(VersionCache::new(root.join("versions"))),
            Default::default(),
        )
        .unwrap();
        let rows = app.installations().unwrap().scan(&[]).unwrap();
        assert!(
            rows.iter().any(|r| r.bin == bin && r.version == version),
            "{rows:?}"
        );
        let service = app.service().unwrap();
        let status = service.control(ServiceAction::StartVersion, Some(&bin));
        if locked {
            let failure = status.expect_err("accepted busy WAL");
            assert_eq!(failure.code, "inUse", "{failure:?}");
            assert!(failure.message.contains("WAL is in use"));
            assert!(!receipt.exists());
            println!("Linux {version} refused the open-file-description lock");
            return;
        }
        let live = status.unwrap();
        assert_eq!(live.state, Phase::Running);
        let read = Command::new(install.join("etcdctl"))
            .args([
                "--endpoints=http://127.0.0.1:2379",
                "--command-timeout=3s",
                "get",
                "/governance/reopen",
                "--print-value-only",
            ])
            .output()
            .unwrap();
        let stopped = service.control(ServiceAction::Stop, Some(&bin)).unwrap();
        assert_eq!(stopped.state, Phase::Stopped);
        assert!(read.status.success(), "{:?}", read.stderr);
        assert_eq!(read.stdout, b"retained\n");
        assert_eq!(identities(), before);
        assert!(receipt.is_file());
        println!(
            "Linux {version} round {attempt} pid {} retained original DB and WAL",
            live.pid.unwrap()
        );
        if attempt == 1 {
            fs::write(&log, "").unwrap();
        }
    }
}
