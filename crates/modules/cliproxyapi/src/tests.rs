use super::*;
use flyenv_module_api::package_catalog::PackageSource;
use std::os::unix::fs::symlink;

fn fixture(root: &Path) -> Result<CliProxyApiModule> {
    CliProxyApiModule::new(
        root,
        Arc::new(VersionCache::new(root.into())),
        Arc::default(),
        Arc::new(|| Ok(true)),
    )
}

#[test]
fn managed_files_lists_only_module_paths_without_initialization() -> Result<()> {
    let home = tempfile::tempdir()?;
    let module = fixture(home.path())?;
    let dir = &module.owner.path;
    let configs = module.managed_files(None, None, false)?;
    assert_eq!(
        configs,
        vec![
            ("config".to_string(), dir.join("config.yaml")),
            (
                "config.default".to_string(),
                dir.join("config.default.yaml")
            ),
            ("env".to_string(), dir.join("cliproxyapi.env"))
        ]
    );
    assert!(configs.iter().all(|(_, path)| !path.exists()));
    assert!(module.managed_files(None, None, true)?.is_empty());
    let logs = module.managed_files(Some(" 1. 2 "), None, true)?;
    assert_eq!(
        logs,
        vec![
            (
                "start-out".to_string(),
                dir.join("cliproxyapi-1.2-start-out.log")
            ),
            (
                "start-error".to_string(),
                dir.join("cliproxyapi-1.2-start-error.log")
            )
        ]
    );
    assert!(logs.iter().all(|(_, path)| !path.exists()));
    assert!(module.managed_files(Some("../escape"), None, true).is_err());
    Ok(())
}

#[test]
fn init_and_save_are_target_specific() -> Result<()> {
    let root = tempfile::tempdir()?;
    let module = fixture(root.path())?;
    let config = module.read()?;
    assert_eq!(config.text, include_str!("cliproxyapi.zh.yaml"));
    assert_eq!(module.read_target("config.default")?.text, config.text);
    let env = module.read_target("env")?;
    assert_eq!(env.text, include_str!("cliproxyapi.env"));
    assert_eq!(module.default_for_target("env")?, None);
    module.save("CUSTOM=one=two", &env.revision)?;
    module.save("port: 18317", &config.revision)?;
    assert!(module.save("stale", &config.revision).is_err());
    assert!(module.save("stale", &env.revision).is_err());
    assert_eq!(module.read_target("env")?.text, "CUSTOM=one=two");
    fs::remove_file(module.owner.path.join("config.default.yaml"))?;
    fs::remove_file(env.path)?;
    module.read()?;
    assert!(!module.owner.path.join("cliproxyapi.env").exists());
    module.read_target("env")?;
    assert!(!module.owner.path.join("config.default.yaml").exists());
    assert_eq!(module.read()?.text, "port: 18317");
    let catalog = module.package_catalog().unwrap();
    assert!(catalog.supports(PackageSource::Brew));
    assert!(!catalog.supports(PackageSource::Port));
    assert!(module.read_target("../env").is_err());
    Ok(())
}
#[test]
fn init_refuses_symlink() -> Result<()> {
    let root = tempfile::tempdir()?;
    let module = fixture(root.path())?;
    let external = root.path().join("external");
    fs::write(&external, "keep")?;
    symlink(&external, module.owner.path.join("config.default.yaml"))?;
    assert!(module.read().is_err());
    assert_eq!(fs::read_to_string(external)?, "keep");
    Ok(())
}
#[test]
fn log_clear_tracks_selected_version_and_rejects_replaced_files() -> Result<()> {
    use std::io::Write;
    let root = tempfile::tempdir()?;
    let module = fixture(root.path())?;
    let bin = root.path().canonicalize()?.join("cli-proxy-api");
    fs::write(&bin, "fixture")?;
    lock(&module.verified)?.insert(
        bin.clone(),
        discovery::Installed {
            version: "0.14.3".into(),
            fingerprint: Fingerprint::read(&bin)?,
        },
    );
    module.save_preferences(VersionPreferences {
        selected: bin.display().to_string(),
        ..Default::default()
    })?;
    let (mut out, mut err) = module.open_logs("0.14.3")?;
    writeln!(out, "output")?;
    writeln!(err, "failure")?;
    assert_eq!(module.read_log("start-out", None)?.text, "output\n");
    let log = module.read_log("start-error", None)?;
    assert_eq!(log.text, "failure\n");
    let id = log.cursor.unwrap().id;
    fs::rename(&log.path, log.path.with_extension("old"))?;
    fs::write(&log.path, "next")?;
    assert!(module.clear_confirmed("start-error", &id).is_err());
    let current = module.read_log("start-error", None)?;
    assert_eq!(current.text, "next");
    module.clear_confirmed("start-error", &current.cursor.unwrap().id)?;
    assert_eq!(fs::metadata(&log.path)?.len(), 0);
    fs::write(&bin, "different executable")?;
    assert!(module.read_log("start-error", None).is_err());
    Ok(())
}

#[test]
fn language_change_affects_next_initialization_and_restore_only() -> Result<()> {
    use std::sync::atomic::{AtomicBool, Ordering};
    let chinese = Arc::new(AtomicBool::new(false));
    let read = chinese.clone();
    let root = tempfile::tempdir()?;
    let module = CliProxyApiModule::new(
        root.path(),
        Arc::new(VersionCache::new(root.path().into())),
        Arc::default(),
        Arc::new(move || Ok(read.load(Ordering::Relaxed))),
    )?;
    chinese.store(true, Ordering::Relaxed);
    assert_eq!(module.read()?.text, include_str!("cliproxyapi.zh.yaml"));
    chinese.store(false, Ordering::Relaxed);
    assert_eq!(
        module.default_for_target("config")?.unwrap(),
        include_str!("cliproxyapi.yaml")
    );
    assert_eq!(module.read()?.text, include_str!("cliproxyapi.zh.yaml"));
    Ok(())
}

#[test]
#[ignore = "Requires the original macOS catalog and public GitHub assets"]
fn fresh_catalog_install_and_remove() -> Result<()> {
    use flyenv_module_api::download::TransferState;
    let root = tempfile::tempdir()?;
    let module = fixture(root.path())?;
    let catalog = module.catalog()?;
    assert!(!catalog.is_empty());
    let version = &catalog[0].version;
    eprintln!("{} versions, first {version}", catalog.len());
    module.install(version)?;
    let until = std::time::Instant::now() + Duration::from_secs(180);
    loop {
        let progress = module.progress()?;
        match progress.state {
            TransferState::Installed => {
                eprintln!("verified {version} {:?}", progress.sha256);
                break;
            }
            TransferState::Cancelled | TransferState::Error => panic!("{:?}", progress.error),
            _ => assert!(std::time::Instant::now() < until),
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    let row = module
        .catalog()?
        .into_iter()
        .find(|r| &r.version == version)
        .unwrap();
    assert!(row.installed && row.managed);
    let installed = module
        .owner
        .path
        .join("packages")
        .join(format!("cliproxyapi-{version}"));
    assert!(installed.join("cli-proxy-api").is_file());
    module.uninstall_confirmed(version, row.removal_identity.as_deref())?;
    assert!(!installed.exists());
    Ok(())
}
