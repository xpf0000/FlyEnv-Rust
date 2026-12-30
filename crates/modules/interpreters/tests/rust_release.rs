#![cfg(target_os = "macos")]

use flyenv_interpreters::{InterpreterModule, Runtime};
use flyenv_module_api::{
    download::TransferState,
    module::{InstallationProvider, SoftwareModule},
};
use flyenv_platform::version_cache::VersionCache;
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
    // The mac/arm feed can explicitly select the Intel distribution. Check
    // the admitted source, the displayed URL and the installed host together.
    let catalog_path = root
        .join("rust/cache")
        .join(flyenv_core::download::github_release::CACHE);
    let entries: Vec<serde_json::Value> =
        serde_json::from_slice(&fs::read(catalog_path).unwrap()).unwrap();
    let original = entries
        .iter()
        .find(|item| item["version"] == version)
        .unwrap();
    assert_eq!(row.url, original["url"].as_str().unwrap());
    let triple =
        if cfg!(target_arch = "aarch64") && row.url.ends_with("-aarch64-apple-darwin.tar.xz") {
            "aarch64-apple-darwin"
        } else {
            "x86_64-apple-darwin"
        };
    assert_eq!(
        row.url,
        format!("https://static.rust-lang.org/dist/rust-{version}-{triple}.tar.xz")
    );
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
            assert_eq!(status.sha256, None);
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
    let verbose = std::process::Command::new(&executable)
        .arg("-vV")
        .output()
        .unwrap();
    assert!(verbose.status.success());
    let output = String::from_utf8(verbose.stdout).unwrap();
    assert!(output.lines().any(|line| line == format!("host: {triple}")));
    println!("Installed rustc {version} for {triple}");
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
