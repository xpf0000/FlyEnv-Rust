use super::*;
use flyenv_module_api::module::InstallationProvider;
use std::{env, fs, path::PathBuf};

fn local<const CLIENT: bool>(module: &FrpModule<CLIENT>) -> Result<()> {
    let cache = module.owner.create_subdirectory(Path::new("cache"))?;
    let arch = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "amd64"
    };
    fs::write(
        cache.join(format!("frp-darwin-{arch}.json")),
        r#"["0.99.0","0.68.1","0.67.0"]"#,
    )?;
    Ok(())
}

#[test]
fn an_empty_directory_without_a_receipt_is_never_removed_for_installation() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let module = FrpModule::<true>::new(temp.path())?;
    local(&module)?;
    let packages = module.owner.create_subdirectory(Path::new("packages"))?;
    for version in ["0.68.1", "9.99.99"] {
        let dir = packages.join(version);
        fs::create_dir(&dir)?;
        assert!(module.install(version).is_err());
        assert!(dir.is_dir() && fs::read_dir(&dir)?.next().is_none());
    }
    assert_eq!(module.progress()?.state, TransferState::Idle);
    Ok(())
}

#[test]
fn no_url_input_no_external_delete_and_replacement_before_removal() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let module = FrpModule::<false>::new(&root)?;
    local(&module)?;
    assert!(module.install("../frpc/0.68.1").is_err());
    assert!(module.install("https://example.invalid").is_err());
    let bin = crate::discovery::fixture::<false>(&module.owner, "0.68.1", b"shell")?;
    let extra = bin.with_file_name("notes");
    fs::write(&extra, "keep")?;
    let legacy = root.join("app/frps/0.99.0");
    fs::create_dir_all(&legacy)?;
    fs::write(legacy.join("frps"), "external")?;
    let catalog = module.catalog()?;
    assert!(catalog[0].installed && !catalog[0].managed && catalog[0].removal_identity.is_none());
    assert!(catalog[1].managed && catalog[1].installed && !catalog[2].installed);
    let identity = catalog[1].removal_identity.as_deref();
    assert!(module.uninstall_confirmed("0.99.0", identity).is_err());
    assert!(module.uninstall("0.68.1").is_err());
    assert!(module.uninstall_confirmed("0.68.1", identity).is_err());
    assert_eq!(fs::read_to_string(&extra)?, "keep");
    fs::remove_file(extra)?;
    fs::write(&bin, "changed")?;
    assert!(module.uninstall_confirmed("0.68.1", identity).is_err());
    assert!(bin.exists() && legacy.join("frps").exists());
    Ok(())
}

#[test]
fn distinct_versions_keep_independent_cancellation_and_shutdown() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let module = FrpModule::<true>::new(temp.path())?;
    local(&module)?;
    module.catalog()?;
    for value in ["0.67.0", "0.68.1"] {
        let task = lock(&module.packages.jobs)?.entries[value].clone();
        let target = module.owner.path.join("packages").join(value);
        task.transfer.start(value, &target, |ctx| {
            let _staging = ctx.staging()?;
            loop {
                ctx.ensure_active()?;
                std::thread::sleep(Duration::from_millis(10));
            }
        })?;
        assert!(matches!(module.install(value), Err(e) if e.code=="busy"));
    }
    assert_eq!(module.transfer_progress()?.len(), 2);
    assert!(matches!(module.cancel(),Err(e) if e.code=="ambiguous"));
    module.cancel_transfer("0.67.0")?;
    let jobs = lock(&module.packages.jobs)?;
    let first = &jobs.entries["0.67.0"].transfer;
    first.shutdown(Duration::from_secs(2))?;
    assert_eq!(first.snapshot()?.state, TransferState::Cancelled);
    assert!(active(&jobs.entries["0.68.1"].transfer.snapshot()?));
    drop(jobs);
    module.packages.shutdown()?;
    assert!(
        module
            .transfer_progress()?
            .iter()
            .all(|row| row.state == TransferState::Cancelled)
    );
    assert!(
        fs::read_dir(module.owner.path.join("packages"))?
            .next()
            .is_none()
    );
    Ok(())
}

fn published<const CLIENT: bool>(module: &FrpModule<CLIENT>, value: &str) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let name = Publisher::<CLIENT>::BIN;
    let dir = module.owner.path.join("packages").join(value);
    let bin = dir.join(name);
    assert!(
        module
            .scan(&[])?
            .iter()
            .any(|row| row.bin == bin && row.version == value)
    );
    assert_eq!(fs::read_dir(&dir)?.count(), 2);
    assert_eq!(bin.metadata()?.permissions().mode() & 0o777, 0o755);
    assert!(
        module
            .catalog()?
            .iter()
            .any(|r| r.version == value && r.installed && r.managed)
    );
    Ok(())
}

#[test]
#[ignore = "Official FRP Darwin archive. Requires GitHub availability. No service startup."]
fn official_pair_shares_one_archive() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let supplied = env::var_os("FLYENV_TEST_FRP_ROOT").map(PathBuf::from);
    let root = supplied.as_deref().unwrap_or(tmp.path()).canonicalize()?;
    let server = FrpModule::<false>::new(&root)?;
    let client = FrpModule::<true>::new(&root)?;
    let releases = server.catalog()?;
    let requested = env::var("FLYENV_TEST_FRP_VERSION").ok();
    let row = releases
        .iter()
        .find(|r| requested.as_ref().is_none_or(|v| v == &r.version))
        .ok_or_else(|| Error::new("catalog", "No matching official FRP archive"))?;
    let value = &row.version;
    assert!(
        !row.installed
            && client
                .catalog()?
                .iter()
                .any(|r| r.version == *value && !r.installed)
    );
    println!("{} stable releases, {}", releases.len(), row.url);
    let (a, b) = std::thread::scope(|scope| {
        let a = scope.spawn(|| install_and_wait(&client, value));
        let b = scope.spawn(|| install_and_wait(&server, value));
        (a.join().unwrap(), b.join().unwrap())
    });
    let (a, b) = (a?, b?);
    assert_eq!(a.sha256, b.sha256);
    assert!(a.sha256.is_some());
    assert_ne!(a.bytes == 0, b.bytes == 0);
    let mut files = Vec::new();
    for module in ["frpc", "frps"] {
        for entry in fs::read_dir(root.join(module).join("cache"))? {
            let file = entry?.path();
            if file.extension().is_some_and(|ext| ext == "gz") {
                files.push(file);
            }
        }
    }
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].metadata()?.len(), a.bytes + b.bytes);
    println!(
        "FRP {value} SHA-256 {:?}, frpc {} bytes, frps {} bytes",
        a.sha256, a.bytes, b.bytes
    );
    published(&server, value)?;
    published(&client, value)?;
    let versions = server.catalog()?;
    let managed = versions.iter().find(|r| r.version == *value).unwrap();
    server.uninstall_confirmed(value, managed.removal_identity.as_deref())?;
    assert!(!server.owner.path.join("packages").join(value).exists());
    published(&client, value)?;
    let again = install_and_wait(&server, value)?;
    assert_eq!(again.bytes, 0);
    assert_eq!(again.sha256, a.sha256);
    published(&server, value)?;
    println!("FRP cached reinstall and independent ownership verified");
    Ok(())
}
