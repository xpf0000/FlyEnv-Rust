#![cfg(target_os = "macos")]
use flyenv_mailpit::MailpitModule;
use flyenv_module_api::{
    download::TransferState,
    module::{InstallationProvider, SoftwareModule, VersionProvider},
};
use flyenv_platform::version_cache::VersionCache;
use flyenv_shared::Result;
use std::{
    fs,
    sync::Arc,
    time::{Duration, Instant},
};

#[test]
fn unowned_installations_are_neither_probed_nor_removed() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let app = MailpitModule::new(
        &root,
        Arc::new(VersionCache::new(root.join("versions"))),
        Default::default(),
    )?;
    let dir = root.join("mailpit/packages/mailpit-1.31.2");
    fs::create_dir_all(&dir)?;
    let bin = dir.join("mailpit");
    fs::copy("/usr/bin/false", &bin)?;
    fs::create_dir_all(root.join("mailpit/cache"))?;
    fs::write(
        root.join("mailpit/cache")
            .join(flyenv_core::download::github_release::CACHE),
        r#"["1.31.2"]"#,
    )?;
    let spec = app.package_catalog().unwrap();
    assert_eq!(spec.package, "mailpit");
    assert!(spec.port_package.is_none());
    assert!(!app.catalog()?[0].installed);
    assert!(
        app.scan_report_in_batch(&[dir], &Default::default())?
            .items
            .iter()
            .all(|i| i.bin != bin)
    );
    assert!(app.install("../1.31.2").is_err());
    assert!(app.uninstall_confirmed("1.31.2", Some("stale")).is_err());
    assert!(bin.exists());
    Ok(())
}

#[test]
#[ignore = "uses FlyEnv catalog and GitHub releases"]
fn install_scan_and_remove_official_release() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let app = MailpitModule::new(
        &root,
        Arc::new(VersionCache::new(root.join("versions"))),
        Default::default(),
    )?;
    let rows = app.catalog()?;
    let version = &rows[0].version;
    println!("{} releases, first {}", rows.len(), rows[0].url);
    let before = app.installation_revision();
    app.install(version)?;
    let until = Instant::now() + Duration::from_secs(180);
    loop {
        let progress = app.progress()?;
        match progress.state {
            TransferState::Installed => break,
            TransferState::Downloading | TransferState::Verifying | TransferState::Installing
                if Instant::now() < until =>
            {
                std::thread::sleep(Duration::from_millis(100))
            }
            _ => panic!("{progress:?}"),
        }
    }
    assert!(app.installation_revision() > before);
    let bin = root.join(format!("mailpit/packages/mailpit-{version}/mailpit"));
    assert!(
        app.scan(&[])?
            .iter()
            .any(|i| i.bin == bin && i.version == *version)
    );
    let data = root.join("mailpit/data/inbox.sqlite");
    fs::write(&data, b"keep")?;
    let row = &app.catalog()?[0];
    assert!(row.installed);
    assert!(app.uninstall_confirmed(version, Some("stale")).is_err());
    let extra = bin.with_file_name("mine");
    fs::write(&extra, b"private")?;
    assert!(
        app.uninstall_confirmed(version, row.removal_identity.as_deref())
            .is_err()
    );
    assert!(extra.exists());
    fs::remove_file(extra)?;
    app.uninstall_confirmed(version, app.catalog()?[0].removal_identity.as_deref())?;
    assert!(!bin.exists() && !app.catalog()?[0].installed);
    assert_eq!(fs::read(data)?, b"keep");
    Ok(())
}
