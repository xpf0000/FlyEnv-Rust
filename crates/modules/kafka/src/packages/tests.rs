use super::*;
use flyenv_core::download::managed_zip::RECEIPT;
use flyenv_platform::version_cache::Fingerprint;
use std::os::unix::fs::{MetadataExt, PermissionsExt};

#[test]
fn exact_managed_path_and_receipt_exclude_legacy_and_replaced_files() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let owner = ManagedDirectory::open(temp.path(), "kafka")?;
    let package = owner.create_subdirectory(Path::new("packages/4.3.1"))?;
    let bin = package.join(BIN);
    fs::create_dir(package.join("bin"))?;
    fs::write(&bin, b"fixture")?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
    assert!(!owned_bin(&owner, &bin));
    let metadata = package.metadata()?;
    let receipt = serde_json::json!({
        "url":Publisher::url("4.3.1"),
        "sha256":"ab".repeat(32),
        "directory":[metadata.dev(), metadata.ino()],
        "executable":Fingerprint::read(&bin)?
    });
    fs::write(package.join(RECEIPT), receipt.to_string())?;
    assert_eq!(managed_version(&owner, &bin)?, "4.3.1");
    assert!(!owned_bin(
        &owner,
        &owner.path.join("static-kafka-4.3.1").join(BIN)
    ));
    assert!(!owned_bin(
        &owner,
        &owner.path.join("kafka/4.3.1").join(BIN)
    ));
    fs::write(&bin, b"replaced")?;
    assert!(!owned_bin(&owner, &bin));
    Ok(())
}

fn create_module(root: &Path) -> Result<KafkaModule> {
    KafkaModule::new(
        root,
        Arc::new(flyenv_platform::version_cache::VersionCache::new(
            root.to_owned(),
        )),
        Default::default(),
        Arc::new(|_| Ok(Vec::new())),
    )
}

#[test]
#[ignore = "downloads and verifies a real Apache Kafka binary tgz, no Java or service startup"]
fn official_install_and_cached_reinstall() -> Result<()> {
    use std::{env, path::PathBuf};
    let temporary = tempfile::tempdir()?;
    let persistent = env::var_os("FLYENV_TEST_KAFKA_ROOT").map(PathBuf::from);
    let root = persistent
        .as_deref()
        .unwrap_or(temporary.path())
        .canonicalize()?;
    let module = create_module(&root)?;
    let rows = module.catalog()?;
    let requested = env::var("FLYENV_TEST_KAFKA_VERSION").ok();
    let selected = rows
        .iter()
        .find(|row| requested.as_ref().is_none_or(|v| row.version == *v))
        .ok_or_else(|| Error::new("catalog", "No matching Kafka binary release"))?;
    let version = &selected.version;
    if selected.installed
        || module
            .owner
            .path
            .join(Publisher::DIRECTORY)
            .join(version)
            .try_exists()?
    {
        return Err(Error::new(
            "installed",
            "Use a separate test root without an existing installation",
        ));
    }
    println!("{} Kafka releases, selected {}", rows.len(), selected.url);
    let first = install_and_wait(&module, version)?;
    let archive = module
        .owner
        .path
        .join("cache")
        .join(format!("kafka_2.13-{version}.tgz"));
    let bytes = archive.metadata()?.len();
    assert!(bytes > 0 && bytes <= Publisher::MAX_PACKAGE);
    let digest = first.sha256.expect("verified package digest");
    println!(
        "Kafka {version}: {bytes} bytes, SHA-256 {digest}, transferred {}",
        first.bytes
    );
    let identify = |module: &KafkaModule| -> Result<String> {
        let rows = module.catalog()?;
        let current = rows.iter().find(|row| row.version == *version).unwrap();
        assert!(current.installed && current.managed);
        let bin = module
            .owner
            .path
            .join(Publisher::DIRECTORY)
            .join(version)
            .join(BIN);
        assert_eq!(managed_version(&module.owner, &bin)?, *version);
        Ok(current.removal_identity.clone().unwrap())
    };
    let token = identify(&module)?;
    assert!(module.uninstall_confirmed(version, Some(&token))?.is_none());
    assert!(
        module
            .catalog()?
            .iter()
            .any(|row| row.version == *version && !row.installed)
    );
    drop(module);
    let reopened = create_module(&root)?;
    reopened.catalog()?;
    let second = install_and_wait(&reopened, version)?;
    assert_eq!(second.bytes, 0, "reuse the verified Kafka tgz");
    assert_eq!(second.sha256.as_deref(), Some(digest.as_str()));
    identify(&reopened)?;
    println!(
        "Cache hit, verified fresh Kafka installation. Archive {}",
        archive.display()
    );
    if persistent.is_some() {
        println!("Preserved isolated data root {}", root.display());
    }
    Ok(())
}
