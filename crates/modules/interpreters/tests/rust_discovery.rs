#![cfg(target_os = "macos")]

use flyenv_core::language_projects::{ProjectEditor, ProjectRuntime};
use flyenv_interpreters::{InterpreterModule, Runtime};
use flyenv_module_api::{
    module::{InstallationProvider, SoftwareModule},
    package_catalog::{BrewLookup, PackageSource},
};
use flyenv_platform::{discovery_env::DiscoveryEnvironment, version_cache::VersionCache};
use std::{
    env, fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};

fn compiler(dir: &Path, banner: &str) -> PathBuf {
    fs::create_dir_all(dir.join("bin")).unwrap();
    let bin = dir.join("bin/rustc");
    fs::write(&bin, format!(
        "#!/bin/sh\n[ \"$*\" = --version ] || exit 7\nprintf 'probe\\n' >> \"$0.calls\"\necho '{banner}'\n"
    )).unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    bin
}

fn calls(bin: &Path) -> usize {
    fs::read_to_string(bin.with_extension("calls")).map_or(0, |log| log.lines().count())
}

fn opens(root: &Path) -> InterpreterModule {
    let data = root.join("app-data");
    InterpreterModule::new(
        Runtime::Rust,
        &data,
        Arc::new(VersionCache::new(data.clone())),
        Arc::new(DiscoveryEnvironment::default()),
        Arc::new(|| Ok(false)),
    )
    .unwrap()
}

#[test]
fn rust_scan_reuses_fingerprints_and_resolves_independent_roots() {
    // Run the fixture in its own process, since environment variables apply to
    // all test threads. The parent process retains its actual compiler setup.
    if let Some(root) = env::var_os("FLYENV_TEST_PRIVATE_RUST_ROOT") {
        check_fixture(Path::new(&root));
        println!("rust discovery fixture verified");
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let account = root.join("profile");
    fs::create_dir_all(&account).unwrap();
    let custom_cargo = root.join("cargo override");
    let custom_rustup = root.join("rustup override");
    let path = env::join_paths([
        custom_cargo.join("bin"),
        PathBuf::from("/usr/bin"),
        PathBuf::from("/bin"),
    ])
    .unwrap();
    let result = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "rust_scan_reuses_fingerprints_and_resolves_independent_roots",
            "--nocapture",
        ])
        .env("FLYENV_TEST_PRIVATE_RUST_ROOT", &root)
        .env("FLYENV_DATA_ROOT", root.join("legacy"))
        .env("HOME", &account)
        .env("CARGO_HOME", format!("  {}  ", custom_cargo.display()))
        .env("RUSTUP_HOME", format!("  {}  ", custom_rustup.display()))
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("rust discovery fixture verified"));
}

fn check_fixture(root: &Path) {
    assert!(root.is_absolute() && root.is_dir());
    let rustup = root.join("rustup override/toolchains");
    let toolchain = rustup.join("stable-aarch64-apple-darwin");
    let installed = compiler(&toolchain, "rustc 1.90.0-nightly (a1b2c3 2026-01-01)");
    let old = compiler(&root.join("legacy/app/rust/1.82.1"), "rustc 1.82.1 (x)");
    let old_standalone = compiler(&root.join("legacy/app/rust-1.79.0"), "rustc 1.79.0 (x)");
    let custom = compiler(&root.join("custom"), "unknown output");
    let ignored = compiler(&root.join("symlink-target"), "rustc 1.99.9");
    symlink(root.join("symlink-target"), rustup.join("linked-toolchain")).unwrap();
    let dormant = compiler(
        &root.join("profile/.rustup/toolchains/ignored"),
        "rustc 1.77.0",
    );
    let dispatcher = compiler(&root.join("cargo override"), "rustc 1.91.9");
    fs::hard_link(&dispatcher, dispatcher.with_file_name("rustup")).unwrap();

    let app = opens(root);
    let spec = app.package_catalog().unwrap();
    assert_eq!(spec.package, "rust");
    assert_eq!(spec.brew_lookup, BrewLookup::Direct);
    assert!(!spec.supports(PackageSource::Port));
    assert!(matches!(
        app.project_editor(),
        Some(ProjectEditor::RustRover)
    ));
    assert!(app.versions().is_some());
    let directories = [root.join("custom"), toolchain.clone()];
    let batch = Default::default();
    let scan = app.scan_report_in_batch(&directories, &batch).unwrap();
    let local: Vec<_> = scan
        .items
        .iter()
        .filter(|row| row.bin.starts_with(root))
        .collect();
    assert_eq!(
        local
            .iter()
            .map(|row| (row.bin.as_path(), row.version.as_str(), row.source.as_str()))
            .collect::<Vec<_>>(),
        [
            (installed.as_path(), "1.90.0", "Rustup"),
            (old.as_path(), "1.82.1", "FlyEnv"),
            (old_standalone.as_path(), "1.79.0", "FlyEnv"),
        ]
    );
    assert_eq!(local[0].install_dir, toolchain);
    assert!(scan.issues.iter().any(|row| row.bin == custom));
    assert!(
        [&dispatcher, &ignored, &dormant]
            .iter()
            .all(|bin| calls(bin) == 0)
    );
    assert_eq!(calls(&installed), 1);
    assert_eq!(calls(&custom), 1);
    app.scan_report_in_batch(&directories, &batch).unwrap();
    assert_eq!(calls(&installed), 1);
    assert_eq!(calls(&custom), 2);
    assert!(batch.stats().hits > 0);

    // A failed version probe is eligible for the next scan. A previously
    // verified project binding is invalidated when the executable changes.
    compiler(&root.join("custom"), "rustc 1.87.5 (recovered)");
    compiler(&toolchain, "rustc 1.90.2-beta.1");
    assert!(app.known(&installed).is_err());
    drop(app);
    let reopened = opens(root);
    let scan = reopened
        .scan_report_in_batch(&directories, &Default::default())
        .unwrap();
    assert!(
        scan.items
            .iter()
            .any(|row| row.bin == custom && row.version == "1.87.5")
    );
    assert!(
        scan.items
            .iter()
            .any(|row| row.bin == installed && row.version == "1.90.2")
    );
    assert_eq!(calls(&installed), 2);
    assert_eq!(calls(&custom), 3);
}
