#![cfg(target_os = "macos")]
use flyenv_minio::MinioModule;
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
    let app = MinioModule::new(
        &root,
        Arc::new(VersionCache::new(root.join("versions"))),
        Default::default(),
    )?;
    let dir = root.join("minio/packages/minio-20260618000000.0.0");
    fs::create_dir_all(&dir)?;
    let bin = dir.join("minio");
    fs::copy("/usr/bin/false", &bin)?;
    fs::create_dir_all(root.join("minio/cache"))?;
    fs::write(
        root.join("minio/cache")
            .join(flyenv_core::download::github_release::CACHE),
        r#"["20260618000000.0.0"]"#,
    )?;
    let spec = app.package_catalog().unwrap();
    assert_eq!(spec.package, "minio");
    assert!(spec.port_package.is_none());
    assert!(!app.catalog()?[0].installed);
    assert!(
        app.scan_report_in_batch(&[dir], &Default::default())?
            .items
            .iter()
            .all(|i| i.bin != bin)
    );
    assert!(app.install("../20260618000000.0.0").is_err());
    assert!(
        app.uninstall_confirmed("20260618000000.0.0", Some("stale"))
            .is_err()
    );
    assert!(bin.exists());
    Ok(())
}

#[test]
#[ignore = "uses FlyEnv catalog and GitHub releases"]
fn install_scan_and_remove_pgsty_release() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let app = MinioModule::new(
        &root,
        Arc::new(VersionCache::new(root.join("versions"))),
        Default::default(),
    )?;
    let rows = app.catalog()?;
    let version = &rows[0].version;
    println!("{} releases, first {}", rows.len(), rows[0].url);
    let before = app.installation_revision();
    let first = app.install(version)?;
    assert_eq!(first.state, TransferState::Downloading);
    assert!(app.install(version).is_err());
    app.cancel()?;
    let until = Instant::now() + Duration::from_secs(8);
    while app.progress()?.state != TransferState::Cancelled {
        assert!(Instant::now() < until, "cancel did not finish");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!app.catalog()?[0].installed);
    let archive = root.join(format!("minio/cache/minio-{version}.tar.gz"));
    fs::write(&archive, b"corrupt")?;
    app.install(version)?;
    let until = Instant::now() + Duration::from_secs(180);
    loop {
        let progress = app.progress()?;
        match progress.state {
            TransferState::Installed => {
                println!("Installed {progress:?}");
                assert!(fs::metadata(&archive)?.len() > 1000000);
                break;
            }
            TransferState::Downloading | TransferState::Verifying | TransferState::Installing
                if Instant::now() < until =>
            {
                std::thread::sleep(Duration::from_millis(100))
            }
            _ => panic!("{progress:?}"),
        }
    }
    assert!(app.installation_revision() > before);
    let bin = root.join(format!("minio/packages/minio-{version}/minio"));
    assert!(app.scan(&[])?.iter().any(|i| {
        i.bin == bin
            && i.version
                .chars()
                .filter(char::is_ascii_digit)
                .collect::<String>()
                == version[..14]
    }));
    let data = root.join("minio/data/object");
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
    assert_eq!(
        app.uninstall_confirmed(version, app.catalog()?[0].removal_identity.as_deref())?,
        None
    );
    assert!(!bin.exists() && !app.catalog()?[0].installed);
    assert_eq!(fs::read(data)?, b"keep");
    Ok(())
}
