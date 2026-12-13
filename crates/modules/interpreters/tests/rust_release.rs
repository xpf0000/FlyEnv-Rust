#![cfg(target_os = "macos")]

use flyenv_interpreters::{InterpreterModule, Runtime};
use flyenv_module_api::{
    download::TransferState,
    module::{InstallationProvider, SoftwareModule},
};
use flyenv_platform::{discovery::version_components, version_cache::VersionCache};
use std::{
    fs,
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

fn open(root: &Path) -> InterpreterModule {
    InterpreterModule::new(
        Runtime::Rust,
        root,
        Arc::new(VersionCache::new(root.into())),
        Arc::default(),
        Arc::new(|| Ok(false)),
    )
    .unwrap()
}

#[test]
#[ignore = "Installs the official precompiled Rust distribution in a temporary directory"]
fn official_distribution_is_verified_and_removed() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let selected = std::env::var("FLYENV_TEST_RUST_VERSION").unwrap_or_else(|_| "1.100.1".into());
    let version = selected.as_str();
    let app = open(&root);
    let source = app.versions().unwrap();
    let catalog = source.catalog().unwrap();
    let row = catalog.iter().find(|r| r.version == version).unwrap();
    let native = cfg!(target_arch = "aarch64")
        && version_components(version).is_some_and(|v| v.as_slice() >= [1, 49, 0].as_slice());
    assert!(row.url.ends_with(if native {
        "aarch64-apple-darwin.tar.xz"
    } else {
        "x86_64-apple-darwin.tar.xz"
    }));
    let cache = root.join(format!("rust/cache/rust-{version}.tar.xz"));
    let cached = std::env::var_os("FLYENV_TEST_RUST_ARCHIVE");
    if let Some(value) = &cached {
        fs::copy(value, &cache).unwrap();
    }
    source.install(version).unwrap();
    let deadline = Instant::now() + Duration::from_secs(900);
    loop {
        let status = source.progress().unwrap();
        if status.state == TransferState::Installed {
            println!(
                "Rust {version}: {} archive bytes, SHA-256 {:?}",
                status.bytes, status.sha256
            );
            assert_eq!(status.bytes == 0, cached.is_some());
            let expected = match (version, native) {
                ("1.100.1", true) => {
                    Some("d3ef86b9c27587497485824d8d485146c6759041c6f343e81f962213b3ea6752")
                }
                ("1.48.0", false) => {
                    Some("33dabae51fbe01061c6ef0bffddc585a34516543e51ffff1e09e80b6245cee1b")
                }
                _ => None,
            };
            if let Some(expected) = expected {
                assert_eq!(status.sha256.as_deref(), Some(expected));
            }
            break;
        }
        assert!(
            matches!(
                status.state,
                TransferState::Downloading | TransferState::Verifying | TransferState::Installing
            ) && Instant::now() < deadline,
            "{status:?}"
        );
        std::thread::sleep(Duration::from_millis(150));
    }
    let dest = root.join(format!("rust/packages/rust-{version}"));
    let executable = dest.join("bin/rustc");
    assert!(dest.join("bin/cargo").is_file());
    assert!(!dest.join("install.sh").exists());
    let report = app.scan_report_in_batch(&[], &Default::default()).unwrap();
    assert!(
        report
            .items
            .iter()
            .any(|r| r.bin == executable && r.version == version && r.source == "PoC"),
        "Rust discovery reported {:?}",
        report.issues
    );
    drop(app);
    let app = open(&root);
    let source = app.versions().unwrap();
    let row = source
        .catalog()
        .unwrap()
        .into_iter()
        .find(|r| r.version == version)
        .unwrap();
    assert!(row.installed && row.managed);
    fs::remove_file(dest.join("bin/cargo")).unwrap();
    let row = source
        .catalog()
        .unwrap()
        .into_iter()
        .find(|r| r.version == version)
        .unwrap();
    assert!(!row.installed && row.managed && row.removal_identity.is_some());
    assert!(source.uninstall_confirmed(version, Some("forged")).is_err() && executable.is_file());
    source
        .uninstall_confirmed(version, row.removal_identity.as_deref())
        .unwrap();
    assert!(!dest.exists() && cache.is_file());
}
