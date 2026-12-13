use super::*;
use flyenv_core::download::TransferState;
use flyenv_module_api::service::{Phase, ServiceAction};
use std::{thread, time::Instant};

fn module(root: &Path) -> Result<PhpModule> {
    PhpModule::new(
        root,
        VersionCache::new(root.into()).into(),
        Default::default(),
    )
}

fn wait(app: &PhpModule, state: TransferState) -> Result<()> {
    let until = Instant::now() + Duration::from_secs(150);
    loop {
        let current = app.progress()?;
        if matches!(
            current.state,
            TransferState::Installed | TransferState::Cancelled | TransferState::Error
        ) {
            assert_eq!(current.state, state, "{:?}", current.error);
            return Ok(());
        }
        assert!(Instant::now() < until, "Transfer timed out");
        thread::sleep(Duration::from_millis(50));
    }
}

fn exercise(app: &PhpModule, version: &str) -> Result<()> {
    let rows = app.catalog()?;
    assert!(rows.iter().any(|r| r.version == version && !r.installed));
    let dir = app
        .owner
        .path
        .join("packages")
        .join(format!("static-php-{version}"));
    let bin = dir.join(FPM);
    let install = || -> Result<String> {
        app.install(version)?;
        assert!(app.install(version).is_err());
        wait(app, TransferState::Installed)?;
        assert!(dir.join(CLI).is_file() && bin.is_file());
        let row = app
            .catalog()?
            .into_iter()
            .find(|r| r.version == version)
            .ok_or_else(changed)?;
        assert!(row.managed && row.installed);
        row.removal_identity.ok_or_else(changed)
    };
    let token = install()?;
    let outside = app.owner.path.join("external");
    fs::create_dir_all(outside.join("sbin"))?;
    let other = outside.join(FPM);
    fs::copy(&bin, &other)?;
    let entries = app.scan(&[outside])?;
    let managed = entries.iter().find(|i| i.bin == bin).ok_or_else(changed)?;
    assert_eq!(managed.source, "PoC");
    assert_eq!(managed.paths["phpBin"], dir.join(CLI));
    assert_eq!(managed.install_dir, dir);
    assert_eq!(managed.version, version);
    let start = |path: &Path| -> Result<()> {
        assert_eq!(
            app.control(ServiceAction::StartVersion, Some(path))?.state,
            Phase::Running
        );
        assert!(crate::fastcgi::ping(&app.paths(path)?.socket)?);
        Ok(())
    };
    start(&bin)?;
    start(&other)?;
    let ini = app.paths(&bin)?.ini;
    let contents = fs::read(&ini)?;
    assert!(app.uninstall_confirmed(version, None).is_err());
    assert!(app.uninstall_confirmed(version, Some("bad")).is_err());
    assert!(crate::fastcgi::ping(&app.paths(&bin)?.socket)?);
    assert_eq!(app.uninstall_confirmed(version, Some(&token))?, None);
    assert!(!dir.exists());
    assert!(crate::fastcgi::ping(&app.paths(&other)?.socket)?);
    assert_eq!(fs::read(&ini)?, contents);
    assert!(
        app.catalog()?
            .iter()
            .any(|r| r.version == version && !r.installed)
    );
    assert!(!app.scan(&[])?.iter().any(|i| i.bin == bin));
    let second = install()?;
    assert_eq!(app.progress()?.bytes, 0);
    assert_eq!(fs::read(&ini)?, contents);
    assert_ne!(token, second);
    assert!(app.uninstall_confirmed(version, Some(&token)).is_err());
    assert_eq!(app.uninstall_confirmed(version, Some(&second))?, None);
    assert!(other.is_file());
    app.shutdown()?;
    Ok(())
}

#[test]
#[ignore = "uses the production catalog and both macOS 8.4.23 archives"]
fn online_install_and_reinstall() -> Result<()> {
    let data = tempfile::tempdir()?;
    let app = module(&data.path().canonicalize()?)?;
    exercise(&app, "8.4.23")
}

const VERSION: &str = "8.4.23";

fn catalog_bytes(versions: &[&str]) -> Vec<u8> {
    let rows: Vec<_> = versions
        .iter()
        .map(|v| serde_json::json!({"version":v,"url":url(v)}))
        .collect();
    serde_json::json!({"code":200,"data":rows})
        .to_string()
        .into_bytes()
}

#[test]
fn cache_expires_and_rejects_untrusted_sources() -> Result<()> {
    let data = tempfile::tempdir()?;
    let cache = data.path().canonicalize()?;
    let read = |versions: &[&str]| catalog::versions_with(&cache, || Ok(catalog_bytes(versions)));
    assert!(read(&[])?.is_empty());
    assert_eq!(
        read(&["8.3.32", "8.4.2", VERSION])?,
        [VERSION, "8.4.2", "8.3.32"]
    );
    assert_eq!(read(&["8.5.8"])?.len(), 3);
    let file = fs::File::open(cache.join(format!("php-{}.json", catalog::ARCH)))?;
    file.set_modified(std::time::SystemTime::now() - Duration::from_secs(3601))?;
    assert_eq!(read(&["8.5.8"])?, ["8.5.8"]);
    assert!(catalog::parse(&catalog_bytes(&["../8.4.1"])).is_err());
    let wrong = String::from_utf8(catalog_bytes(&[VERSION]))
        .unwrap()
        .replace("dl.static-php.dev", "example.com");
    assert!(catalog::parse(wrong.as_bytes()).is_err());
    Ok(())
}

fn fixture(path: &Path, exe: &str, version: &str) -> Result<String> {
    use std::os::unix::fs::PermissionsExt;
    let data = tempfile::tempdir()?;
    let (name, kind) = if exe == CLI {
        ("php", "cli")
    } else {
        ("php-fpm", "fpm-fcgi")
    };
    let bin = data.path().join(name);
    fs::write(&bin, format!("#!/bin/sh\necho 'PHP {version} ({kind})'\n"))?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
    let status = std::process::Command::new("/usr/bin/tar")
        .env("COPYFILE_DISABLE", "1")
        .env("LC_ALL", "C")
        .current_dir(data.path())
        .arg("-czf")
        .arg(path)
        .arg(name)
        .status()?;
    assert!(status.success());
    Ok(format!("{:x}", Sha256::digest(fs::read(path)?)))
}

fn isolated() -> Result<(tempfile::TempDir, PhpModule, PathBuf, PathBuf)> {
    let data = tempfile::tempdir()?;
    let app = module(&data.path().canonicalize()?)?;
    let cache = app.owner.create_subdirectory(Path::new("cache"))?;
    catalog::versions_with(&cache, || Ok(catalog_bytes(&[VERSION])))?;
    let rows = app.catalog()?;
    assert_eq!(rows.len(), 1);
    assert!(!rows[0].installed);
    assert!(app.install("8.3.32").is_err());
    let dir = app
        .owner
        .path
        .join("packages")
        .join(format!("static-php-{VERSION}"));
    Ok((data, app, cache, dir))
}

#[test]
fn missing_corrupt_and_wrong_version_never_publish() -> Result<()> {
    let (_data, app, cache, dir) = isolated()?;
    let first = cache.join("static-php-8.4.23.tar.gz");
    let second = cache.join("static-php-8.4.23-cli.tar.gz");
    for failure in [0, 1, 2, 3] {
        let cache = cache.clone();
        app.packages.transfer.start(VERSION, &dir, move |ctx| {
            install::pair_with(
                ctx,
                &cache,
                VERSION,
                || Ok(()),
                |_, parts| {
                    let fpm = fixture(&parts[0].scratch, FPM, VERSION)?;
                    let path = &parts[1].scratch;
                    let cli = match failure {
                        0 => Err(Error::new("network", "simulated loss")),
                        1 => {
                            fs::write(path, b"broken")?;
                            Ok("a".repeat(64))
                        }
                        2 => fixture(path, CLI, "8.4.22"),
                        _ => fixture(path, CLI, VERSION),
                    };
                    Ok([Ok(fpm), cli])
                },
            )
        })?;
        if failure != 3 {
            wait(&app, TransferState::Error)?;
            assert!(!dir.exists() && first.is_file() && !second.exists());
            assert_eq!(fs::read_dir(dir.parent().unwrap())?.count(), 0);
        }
    }
    wait(&app, TransferState::Installed)?;
    assert!(dir.join(CLI).is_file() && second.is_file());
    let token = app.catalog()?.remove(0).removal_identity.unwrap();
    app.uninstall_confirmed(VERSION, Some(&token))?;
    app.install(VERSION)?;
    wait(&app, TransferState::Installed)?;
    assert_eq!(app.progress()?.bytes, 0);
    assert!(app.uninstall_confirmed(VERSION, Some(&token)).is_err());
    let current = app.catalog()?.remove(0).removal_identity.unwrap();
    fs::rename(dir.join("sbin"), dir.join("held"))?;
    std::os::unix::fs::symlink("sbin", dir.join("sbin"))?;
    for _ in 0..2 {
        let row = app.catalog()?.remove(0);
        assert!(row.installed && !row.managed && row.removal_identity.is_none());
    }
    fs::remove_file(dir.join("sbin"))?;
    fs::rename(dir.join("held"), dir.join("sbin"))?;
    assert!(app.uninstall_confirmed(VERSION, Some(&current)).is_err());
    let current = app.catalog()?.remove(0).removal_identity.unwrap();
    app.scan_report_in_batch(&[], &Default::default())?;
    assert!(app.paths(&dir.join(FPM)).is_ok());
    fs::remove_file(dir.join(CLI))?;
    std::os::unix::fs::symlink("/bin/sh", dir.join(CLI))?;
    assert!(
        app.paths(&dir.join(FPM)).is_err(),
        "stale CLI after discovery"
    );
    assert!(app.uninstall_confirmed(VERSION, Some(&current)).is_err());
    assert!(!published(dir.parent().unwrap(), &dir));
    let row = app.catalog()?.remove(0);
    assert!(row.installed && !row.managed && row.removal_identity.is_none());
    Ok(())
}

#[test]
fn cancel_prevents_publication_after_both_downloads() -> Result<()> {
    let (_data, app, cache, dir) = isolated()?;
    let (tx, rx) = std::sync::mpsc::channel();
    let (resume, paused) = std::sync::mpsc::channel();
    app.packages.transfer.start(VERSION, &dir, move |ctx| {
        install::pair_with(
            ctx,
            &cache,
            VERSION,
            || Ok(()),
            |_, parts| {
                let pair = [
                    fixture(&parts[0].scratch, FPM, VERSION),
                    fixture(&parts[1].scratch, CLI, VERSION),
                ];
                tx.send(()).unwrap();
                paused.recv_timeout(Duration::from_secs(5)).unwrap();
                Ok(pair)
            },
        )
    })?;
    rx.recv_timeout(Duration::from_secs(5)).unwrap();
    app.cancel()?;
    resume.send(()).unwrap();
    wait(&app, TransferState::Cancelled)?;
    assert!(!dir.exists());
    Ok(())
}

#[test]
fn repeated_fs_errors_retain_last_presence_without_deletion_authority() -> Result<()> {
    let (_data, app, _cache, dir) = isolated()?;
    fs::create_dir_all(dir.join("sbin"))?;
    fs::write(dir.join(FPM), "external")?;
    assert!(app.catalog()?[0].installed);
    fs::rename(dir.join("sbin"), dir.join("real"))?;
    std::os::unix::fs::symlink("sbin", dir.join("sbin"))?;
    for _ in 0..2 {
        let row = app.catalog()?.remove(0);
        assert!(row.installed && !row.managed && row.removal_identity.is_none());
    }
    fs::remove_file(dir.join("sbin"))?;
    assert!(!app.catalog()?[0].installed);
    Ok(())
}

#[test]
fn project_blocks_removing_its_static_pair_even_when_fpm_is_stopped() -> Result<()> {
    use serde_json::json;
    use std::os::unix::fs::PermissionsExt;

    let (_temp, app, _cache, dir) = isolated()?;
    for (relative, kind) in [(FPM, "fpm-fcgi"), (CLI, "cli")] {
        let bin = dir.join(relative);
        fs::create_dir_all(bin.parent().unwrap())?;
        fs::write(&bin, format!("#!/bin/sh\necho 'PHP {VERSION} ({kind})'\n"))?;
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700))?;
    }
    ownership::record(&dir, VERSION, ["a".repeat(64), "b".repeat(64)])?;
    let token = app.catalog()?.remove(0).removal_identity.unwrap();
    lock(&app.verified)?.insert(
        dir.join(FPM),
        discovery::Install {
            prefix: dir.clone(),
            source: "PoC",
            version: VERSION.into(),
            fingerprint: Fingerprint::read(&dir.join(FPM))?,
            cli_fingerprint: Some(Fingerprint::read(&dir.join(CLI))?),
        },
    );
    let site = app.owner.path.join("test site");
    fs::create_dir(&site)?;
    let project = json!([{
        "id":"project", "path":site, "comment":"", "binVersion":VERSION,
        "binBin":dir.join(CLI), "binPath":dir, "isService":true,
        "commandType":"command", "runCommand":"exec /bin/sleep 30", "runFile":"",
        "projectPort":3000, "additionalProjectPorts":[], "configPath":[], "logPath":[],
        "pidPath":"", "isSudo":false, "envVarType":"none", "envVar":"", "envFile":"",
        "runInTerminal":false
    }]);
    fs::write(app.owner.path.join("projects.json"), project.to_string())?;
    let control = |name: &str| {
        app.operations()
            .into_iter()
            .find(|op| op.name == name)
            .unwrap()
            .invoke(r#"{"id":"project"}"#)
    };
    control("projectStart")?;
    assert_eq!(
        app.uninstall_confirmed(VERSION, Some(&token))
            .unwrap_err()
            .code,
        "running"
    );
    assert!(dir.join(CLI).is_file() && dir.join(FPM).is_file());
    control("projectStop")?;
    app.uninstall_confirmed(VERSION, Some(&token))?;
    assert!(!dir.exists());
    Ok(())
}
