#![cfg(target_os = "macos")]
use flyenv_gradle::GradleModule;
use flyenv_module_api::{
    download::TransferState,
    module::{InstallationProvider, SoftwareModule},
    package_catalog::BrewLookup,
};
use flyenv_platform::version_cache::VersionCache;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

fn open(root: &Path) -> GradleModule {
    GradleModule::new(
        root,
        Arc::new(VersionCache::new(root.into())),
        Arc::default(),
    )
    .unwrap()
}

#[test]
fn detects_versions_without_running_completions_or_unowned_links() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let versions = [
        "8.12",
        "9.4.1-rc-1",
        "7.6.5.4.3",
        "gradle-completion",
        "invalid",
        "missing-jvm",
        "external",
    ];
    let mut dirs = Vec::new();
    for version in versions {
        let dir = root.join(version).join("bin");
        fs::create_dir_all(&dir).unwrap();
        let bin = dir.join("gradle");
        let result = match version {
            "missing-jvm" => "echo 'JAVA_HOME is not set' >&2; exit 1".to_owned(),
            "invalid" => "echo 'Gradle 4'".to_owned(),
            _ => format!("echo 'Welcome to Gradle {version}!'"),
        };
        fs::write(&bin,format!("#!/bin/sh\n[ \"$1\" = --version ] && [ \"$#\" = 1 ] || exit 12\necho x >> \"$0.calls\"\n{result}\n")).unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
        if version != "external" {
            dirs.push(dir)
        }
    }
    let external = root.join("external/bin/gradle");
    drop(open(&root));
    let link = root.join("gradle/packages/gradle-8.12/bin/gradle");
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    symlink(&external, &link).unwrap();
    for _ in 0..2 {
        let module = open(&root);
        let spec = module.package_catalog().unwrap();
        assert_eq!(spec.brew_lookup, BrewLookup::ExactSearch);
        assert!(spec.port_package.unwrap().exact);
        assert!(module.versions().unwrap().install("8.12").is_err());
        let report = module
            .scan_report_in_batch(&dirs, &Default::default())
            .unwrap();
        let local: Vec<_> = report
            .items
            .iter()
            .filter(|r| r.bin.starts_with(&root))
            .map(|r| r.version.as_str())
            .collect();
        assert_eq!(local, ["9.4.1", "8.12", "7.6.5.4.3"]);
        for name in ["invalid", "missing-jvm"] {
            assert!(
                report
                    .issues
                    .iter()
                    .any(|r| r.bin == root.join(name).join("bin/gradle"))
            );
        }
    }
    let calls = |v: &str| root.join(v).join("bin/gradle.calls");
    assert!(!calls("gradle-completion").exists() && !calls("external").exists());
    assert_eq!(fs::read_to_string(calls("8.12")).unwrap(), "x\n");
    assert_eq!(fs::read_to_string(calls("missing-jvm")).unwrap(), "x\nx\n");
}

#[test]
#[ignore = "Downloads an official binary distribution, use an isolated Java and Gradle home"]
fn official_distribution_verifies_reopens_and_removes() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let version = "9.4.1";
    let bin = root.join("gradle/packages/gradle-9.4.1/bin/gradle");
    let cache = root.join("gradle/cache/gradle-9.4.1.zip");
    for cached in [false, true] {
        let m = open(&root);
        let source = m.versions().unwrap();
        let catalog = source.catalog().unwrap();
        assert!(catalog.iter().any(|r| r.version.split('.').count() == 2));
        assert!(catalog.iter().any(|r| r.version == version && !r.installed));
        if !cached {
            fs::write(&cache, "bad cache").unwrap();
            source.install(version).unwrap();
            let deadline = Instant::now() + Duration::from_secs(90);
            loop {
                let state = source.progress().unwrap();
                if state.bytes > 0 {
                    assert_eq!(state.state, TransferState::Downloading);
                    break;
                }
                assert!(
                    (state.state == TransferState::Downloading
                        || (state.state == TransferState::Installing
                            && state.bytes == 0
                            && state.percent == Some(100.0)))
                        && Instant::now() < deadline,
                    "{state:?}"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
            source.cancel().unwrap();
            let deadline = Instant::now() + Duration::from_secs(10);
            while source.progress().unwrap().state != TransferState::Cancelled {
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(30));
            }
            assert!(!cache.exists() && !bin.exists());
        }
        source.install(version).unwrap();
        let deadline = Instant::now() + Duration::from_secs(650);
        loop {
            let state = source.progress().unwrap();
            if state.state == TransferState::Installed {
                println!("Gradle {version} {} bytes {:?}", state.bytes, state.sha256);
                assert_eq!(state.bytes, if cached { 0 } else { 137878901 });
                if cached {
                    assert_eq!(state.percent, Some(100.0));
                }
                assert_eq!(state.sha256, None);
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
        let report = m.scan_report_in_batch(&[], &Default::default()).unwrap();
        assert!(
            report
                .items
                .iter()
                .any(|r| r.bin == bin && r.version == version && r.source == "PoC"),
            "{:?}",
            report.issues
        );
        drop(m);
        let m = open(&root);
        let source = m.versions().unwrap();
        let row = source
            .catalog()
            .unwrap()
            .into_iter()
            .find(|r| r.version == version)
            .unwrap();
        assert!(row.installed && row.managed);
        assert!(source.uninstall_confirmed(version, None).is_err());
        assert!(source.uninstall_confirmed(version, Some("wrong")).is_err());
        assert!(bin.is_file());
        source
            .uninstall_confirmed(version, row.removal_identity.as_deref())
            .unwrap();
        assert!(!bin.exists() && cache.is_file());
    }
}
