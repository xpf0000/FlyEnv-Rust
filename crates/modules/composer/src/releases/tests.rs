use super::*;
use flyenv_module_api::download::TransferState;
use flyenv_platform::version_cache::VersionCache;
use std::{os::unix::fs::MetadataExt, sync::Arc, thread, time::Instant};

fn fixture(root: &Path) -> Result<ComposerModule> {
    ComposerModule::new(
        root,
        Arc::new(VersionCache::new(root.join("versions"))),
        Default::default(),
    )
}

fn wait(module: &ComposerModule, target: TransferState) -> Result<Progress> {
    let start = Instant::now();
    loop {
        let progress = module.progress()?;
        if matches!(
            progress.state,
            TransferState::Installed | TransferState::Cancelled | TransferState::Error
        ) {
            assert_eq!(progress.state, target, "{progress:?}");
            return Ok(progress);
        }
        assert!(start.elapsed() < Duration::from_secs(100));
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn unsigned_files_and_malformed_signatures_are_rejected() -> Result<()> {
    let test = tempfile::tempdir()?;
    let phar = test.path().join("composer");
    fs::write(&phar, b"public const VERSION = '2.8.7';")?;
    assert!(!verify_phar(
        &phar,
        &signature(&STANDARD.encode([0; 512]))?,
        || Ok(())
    )?);
    for invalid in ["", "??", "AAAA"] {
        assert_eq!(signature(invalid).unwrap_err().code, "checksum");
    }
    Ok(())
}

#[test]
fn catalog_rechecks_receipts_and_rejects_unlisted_versions() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let module = fixture(tmp.path())?;
    let cache = module.owner.create_subdirectory(Path::new("cache"))?;
    fs::write(cache.join(github_release::CACHE), r#"["2.8.7","2.7.9"]"#)?;
    let unowned = module
        .owner
        .create_subdirectory(Path::new("packages/composer-2.8.7"))?;
    fs::write(unowned.join("composer"), b"public const VERSION = '2.8.7';")?;
    let rows = module.catalog()?;
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0].url,
        "https://getcomposer.org/download/2.8.7/composer.phar"
    );
    assert!(
        rows.iter()
            .all(|row| !row.managed && !row.installed && row.removal_identity.is_none())
    );
    assert!(module.install("2.8.7").is_err());
    assert!(module.install("2.8.8").is_err());
    assert!(module.install("../2.8.7").is_err());
    assert!(
        module
            .uninstall_confirmed("2.8.7", Some("untrusted"))
            .is_err()
    );
    assert!(unowned.join("composer").is_file());
    Ok(())
}

fn receipt(module: &ComposerModule, version: &str) -> Result<Option<String>> {
    let row = module
        .catalog()?
        .into_iter()
        .find(|row| row.version == version)
        .ok_or_else(|| Error::new("catalog", "Listed version disappeared"))?;
    assert_eq!(row.installed, row.managed);
    assert_eq!(row.managed, row.removal_identity.is_some());
    Ok(row.removal_identity)
}

#[test]
#[ignore = "Queries the original public catalog and downloads signed Composer PHAR files"]
fn signed_download_cancel_retry_cache_and_identity_checked_removal() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let module = fixture(tmp.path())?;
    let rows = module.catalog()?;
    let selected = rows.first().expect("non-empty Composer catalog");
    let v = &selected.version;
    assert!(!selected.installed);
    let packages = module.owner.path.join("packages");
    let dir = packages.join(format!("composer-{v}"));
    let command = dir.join("composer");
    let cache = module.owner.path.join(format!("cache/composer-{v}.phar"));
    module.install(v)?;
    assert_eq!(module.install(v).unwrap_err().code, "busy");
    module.cancel()?;
    wait(&module, TransferState::Cancelled)?;
    assert!(!dir.exists());
    assert_eq!(fs::read_dir(&packages)?.count(), 0);
    module.install(v)?;
    let saved = wait(&module, TransferState::Installed)?;
    eprintln!("rows={} PHAR={saved:?}", rows.len());
    assert!(saved.bytes > 0 && saved.sha256.is_some());
    assert_eq!(saved.metadata_source, Some(Composer::METADATA_SOURCE));
    assert!(Packages::owned_bin(&packages, &command));
    assert_eq!(fs::metadata(&command)?.mode() & 0o777, 0o700);
    assert_ne!(fs::metadata(&command)?.ino(), fs::metadata(&cache)?.ino());
    assert_eq!(fs::read(&command)?, fs::read(&cache)?);
    let first = receipt(&module, v)?.unwrap();
    assert!(module.uninstall_confirmed(v, None).is_err());
    fs::write(dir.join("foreign"), b"keep")?;
    assert!(module.uninstall_confirmed(v, Some(&first)).is_err());
    assert!(command.exists());
    fs::remove_file(dir.join("foreign"))?;
    module.uninstall_confirmed(v, Some(&first))?;
    assert!(!dir.exists() && cache.is_file());
    assert!(receipt(&module, v)?.is_none());
    assert!(cache.with_extension("phar.sig").is_file());
    drop(module);
    let module = fixture(tmp.path())?;
    assert!(receipt(&module, v)?.is_none());
    module.install(v)?;
    let cached = wait(&module, TransferState::Installed)?;
    assert_eq!(cached.bytes, 0);
    assert_eq!(cached.sha256, saved.sha256);
    let second = receipt(&module, v)?.unwrap();
    assert!(module.uninstall_confirmed(v, Some(&first)).is_err());
    let signature_path = cache.with_extension("phar.sig");
    let good = fs::read(&signature_path)?;
    fs::write(&signature_path, br#""malformed""#)?;
    module.uninstall_confirmed(v, Some(&second))?;
    module.install(v)?;
    let repaired = wait(&module, TransferState::Installed)?;
    assert_eq!(repaired.bytes, 0);
    assert_eq!(fs::read(&signature_path)?, good);
    let repaired_id = receipt(&module, v)?.unwrap();
    fs::write(&cache, b"damaged")?;
    assert!(Packages::owned_bin(&packages, &command));
    module.uninstall_confirmed(v, Some(&repaired_id))?;
    module.install(v)?;
    let retry = wait(&module, TransferState::Installed)?;
    assert_eq!(retry.bytes, saved.bytes);
    assert_eq!(retry.sha256, saved.sha256);
    drop(module);
    let module = fixture(tmp.path())?;
    let third = receipt(&module, v)?.unwrap();
    fs::write(&command, b"replaced")?;
    assert!(module.uninstall_confirmed(v, Some(&third)).is_err());
    assert!(receipt(&module, v)?.is_none());
    assert_eq!(fs::read(command)?, b"replaced");
    Ok(())
}
