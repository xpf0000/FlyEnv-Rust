#![cfg(target_os = "macos")]

use flyenv_caddy::frankenphp;
use flyenv_core::download::{Progress, TransferState, github_release};
use flyenv_module_api::module::{InstallationProvider, SoftwareModule, VersionProvider};
use flyenv_platform::version_cache::VersionCache;
use flyenv_shared::Result;
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
    sync::Arc,
    time::{Duration, Instant},
};

fn install(provider: &dyn VersionProvider) -> Result<Progress> {
    provider.install("1.10.1")?;
    let start = Instant::now();
    loop {
        let p = provider.progress()?;
        if matches!(p.state, TransferState::Error | TransferState::Installed) {
            return Ok(p);
        }
        assert!(start.elapsed() < Duration::from_secs(30), "{p:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn attributes(file: &Path) -> Result<String> {
    let output = Command::new("/usr/bin/xattr").arg(file).output()?;
    assert!(output.status.success(), "{output:?}");
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[test]
fn linked_cache_fails_before_publish_then_retries_without_inheriting_quarantine() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let module = frankenphp::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Arc::default(),
    )?;
    let provider = module.versions().expect("FrankenPHP static versions");
    let cache = root.join("frankenphp/cache");
    fs::create_dir_all(&cache)?;
    fs::write(cache.join(github_release::CACHE), r#"["1.10.1"]"#)?;
    let source = cache.join("frankenphp-1.10.1");
    if let Some(bin) = std::env::var_os("FLYENV_TEST_FRANKENPHP_1101") {
        fs::copy(bin, &source)?;
    } else {
        fs::write(&source, b"#!/bin/sh\nexit 0\n")?;
    }
    let attr = "com.apple.quarantine";
    assert!(
        Command::new("/usr/bin/xattr")
            .args(["-w", attr, "0081;6652c900;FlyEnvTest;"])
            .arg(&source)
            .status()?
            .success()
    );
    assert!(attributes(&source)?.contains(attr));
    let alias = root.join("second-link");
    fs::hard_link(&source, &alias)?;
    let packages = root.join("frankenphp/packages");
    assert!(!provider.catalog()?[0].installed);
    let before = module.installation_revision();
    let failed = install(provider)?;
    assert_eq!(failed.state, TransferState::Error);
    assert!(
        failed
            .error
            .as_deref()
            .is_some_and(|e| e.contains("multiply linked")),
        "{failed:?}"
    );
    assert_eq!(failed.bytes, 0);
    assert_eq!(before, module.installation_revision());
    assert_eq!(fs::read_dir(&packages)?.count(), 0);
    assert!(attributes(&alias)?.contains(attr));
    fs::remove_file(alias)?;
    let retried = install(provider)?;
    assert_eq!(retried.state, TransferState::Installed);
    assert_eq!(retried.bytes, 0);
    assert!(retried.error.is_none());
    assert!(module.installation_revision() > before);
    let bin = packages.join("frankenphp-1.10.1/frankenphp");
    assert_eq!(bin.metadata()?.len(), source.metadata()?.len());
    assert_eq!(bin.metadata()?.permissions().mode() & 0o777, 0o755);
    assert!(attributes(&source)?.contains(attr));
    assert!(!attributes(&bin)?.contains(attr));
    assert!(provider.catalog()?[0].installed);
    eprintln!(
        "{} bytes: linked cache refused, offline retry installed 0755, quarantine retained only on cache",
        bin.metadata()?.len()
    );
    Ok(())
}
