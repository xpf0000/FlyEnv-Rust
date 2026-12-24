//! Exercise the normal profile in a child so no process-wide environment is changed.
#![cfg(target_os = "macos")]
use flyenv_module_api::{download::TransferState, module::VersionProvider};
use flyenv_platform::{discovery_env::DiscoveryEnvironment, paths, version_cache::VersionCache};
use flyenv_tomcat::TomcatModule;
use std::{
    env, fs,
    path::PathBuf,
    process::Command,
    sync::Arc,
    time::{Duration, Instant},
};

#[test]
#[ignore = "Set FLYENV_TOMCAT_ARCHIVE to the checked 10.1.63 tarball. Corrupt copy requires Apache access."]
fn cache_copy_and_retry() {
    exercise_cache(&["valid", "damaged", "cancel"]);
}

#[test]
#[ignore = "Set FLYENV_TOMCAT_ARCHIVE to the checked 10.1.63 tarball. Retry requires Apache access."]
fn missing_launcher_requires_manual_retry() {
    exercise_cache(&["no-launcher"]);
}

#[test]
#[ignore = "Set FLYENV_TOMCAT_ARCHIVE to the checked 10.1.63 tarball"]
fn cancellation_during_legacy_copy() {
    exercise_cache(&["copy-cancel"]);
}

fn exercise_cache(modes: &[&str]) {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().canonicalize().unwrap();
    let archive = fs::read(env::var_os("FLYENV_TOMCAT_ARCHIVE").unwrap()).unwrap();
    for &mode in modes {
        let run = home.join(mode);
        let old = run.join("server/cache/static-tomcat-10.1.63.tar.gz");
        fs::create_dir_all(old.parent().unwrap()).unwrap();
        let no_launcher;
        let original: &[u8] = match mode {
            "damaged" => b"truncated",
            "no-launcher" => {
                let tree = run.join("apache-tomcat-10.1.63/bin");
                fs::create_dir_all(&tree).unwrap();
                fs::write(tree.join("README"), "no launcher here").unwrap();
                let tar = Command::new("/usr/bin/tar")
                    .current_dir(&run)
                    .args(["-czf", "-", "apache-tomcat-10.1.63"])
                    .env("COPYFILE_DISABLE", "1")
                    .output()
                    .unwrap();
                assert!(tar.status.success());
                no_launcher = tar.stdout;
                &no_launcher
            }
            _ => &archive,
        };
        if mode == "cancel" {
            let sentinel = run.join("sentinel.tar.gz");
            fs::write(&sentinel, original).unwrap();
            std::os::unix::fs::symlink(&sentinel, &old).unwrap();
        } else {
            fs::write(&old, original).unwrap();
        }
        let user = run.join("user");
        fs::create_dir_all(&user).unwrap();
        let result = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "install_from_private_copy",
                "--ignored",
                "--nocapture",
            ])
            .env_remove("FLYENV_POC_HOME")
            .env("HOME", &user)
            .env("CFFIXED_USER_HOME", &user)
            .env("FLYENV_DATA_ROOT", &run)
            .env("TOMCAT_CACHE_CASE", mode)
            .status()
            .unwrap();
        assert_eq!(fs::read(&old).unwrap(), original);
        assert!(result.success());
        let root = paths::macos_default_root(&user).join("tomcat");
        if mode == "cancel" {
            assert!(old.is_symlink());
        }
        assert_eq!(
            fs::read(root.join("cache/tomcat-10.1.63.tar.gz")).unwrap(),
            archive
        );
        assert!(
            root.join("packages/tomcat-10.1.63/bin/catalina.sh")
                .is_file()
        );
    }
}

#[test]
#[ignore = "Child of exercise_cache"]
fn install_from_private_copy() {
    let Some(mode) = env::var_os("TOMCAT_CACHE_CASE") else {
        return;
    };
    let run = PathBuf::from(env::var_os("FLYENV_DATA_ROOT").unwrap());
    assert!(run.starts_with(env::temp_dir().canonicalize().unwrap()));
    assert_eq!(run.file_name(), Some(mode.as_os_str()));
    let root = paths::data_dir().unwrap();
    assert_eq!(root, paths::macos_default_root(&run.join("user")));
    let module = TomcatModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Arc::new(DiscoveryEnvironment::default()),
    )
    .unwrap();
    let catalog = root
        .join("tomcat/cache")
        .join(flyenv_core::download::github_release::CACHE);
    fs::create_dir_all(catalog.parent().unwrap()).unwrap();
    fs::write(catalog, r#"["10.1.63"]"#).unwrap();
    assert!(!module.catalog().unwrap()[0].installed);
    module.install("10.1.63").unwrap();
    let start = Instant::now();
    let mut cancelled = false;
    let mut retried = false;
    if mode == "copy-cancel" {
        let packages = root.join("tomcat/packages");
        let size = fs::metadata(env::var_os("FLYENV_TOMCAT_ARCHIVE").unwrap())
            .unwrap()
            .len();
        loop {
            let partial = fs::read_dir(&packages)
                .unwrap()
                .flatten()
                .filter(|f| f.file_name().to_string_lossy().starts_with(".transfer-"))
                .filter_map(|dir| fs::read_dir(dir.path()).ok())
                .flatten()
                .flatten()
                .filter(|f| f.file_name().to_string_lossy().starts_with(".tmp"))
                .filter_map(|f| f.metadata().ok())
                .map(|m| m.len())
                .find(|n| *n >= 65536 && *n < size);
            if let Some(n) = partial {
                module.cancel().unwrap();
                cancelled = true;
                println!("cancel during private copy at {n} of {size}");
                break;
            }
            assert!(
                start.elapsed() < Duration::from_secs(3),
                "missed the private copy"
            );
        }
    }
    loop {
        let p = module.progress().unwrap();
        match p.state {
            TransferState::Downloading if mode == "cancel" && !cancelled && p.bytes > 0 => {
                assert!(module.install("10.1.63").is_err());
                println!("cancel after {} bytes", p.bytes);
                module.cancel().unwrap();
                cancelled = true;
            }
            TransferState::Error if mode == "no-launcher" && !retried => {
                assert_eq!(p.bytes, 0);
                assert!(p.error.as_deref().unwrap().contains("bin/catalina.sh"));
                assert!(!root.join("tomcat/cache/tomcat-10.1.63.tar.gz").exists());
                assert!(!module.catalog().unwrap()[0].installed);
                assert!(
                    fs::read_dir(root.join("tomcat/packages"))
                        .unwrap()
                        .next()
                        .is_none()
                );
                println!("rejected before fetch: {p:?}");
                module.install("10.1.63").unwrap();
                retried = true;
            }
            TransferState::Cancelled if cancelled && !retried => {
                let cached = root.join("tomcat/cache/tomcat-10.1.63.tar.gz");
                assert!(!cached.exists());
                assert!(!module.catalog().unwrap()[0].installed);
                let packages = root.join("tomcat/packages");
                assert!(fs::read_dir(packages).unwrap().next().is_none());
                if mode == "cancel" {
                    fs::copy(env::var_os("FLYENV_TOMCAT_ARCHIVE").unwrap(), cached).unwrap();
                } else {
                    assert_eq!(p.bytes, 0);
                }
                module.install("10.1.63").unwrap();
                retried = true;
            }
            TransferState::Installed => {
                println!("{mode:?} network bytes {}", p.bytes);
                assert_eq!(
                    retried,
                    mode == "cancel" || mode == "copy-cancel" || mode == "no-launcher"
                );
                assert_eq!(p.bytes == 0, mode != "damaged" && mode != "no-launcher");
                assert!(module.catalog().unwrap()[0].installed);
                return;
            }
            TransferState::Downloading | TransferState::Installing | TransferState::Verifying
                if start.elapsed() < Duration::from_secs(100) =>
            {
                std::thread::sleep(Duration::from_millis(5))
            }
            _ => panic!("{p:?}"),
        }
    }
}

#[test]
#[ignore = "requires official 10.1.63 and a JDK"]
fn legacy_directory_removal_rechecks_identity() {
    use flyenv_module_api::module::{InstallationProvider, SoftwareModule};
    let source = PathBuf::from(env::var_os("FLYENV_TEST_TOMCAT").unwrap())
        .canonicalize()
        .unwrap();
    let Some(child) = env::var_os("TOMCAT_LEGACY_CHILD") else {
        let fixture = tempfile::Builder::new()
            .prefix("flyenv-tomcat-removal-")
            .tempdir()
            .unwrap();
        let base = fixture.path().canonicalize().unwrap();
        let user = base.join("user");
        fs::create_dir(&user).unwrap();
        let status = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "legacy_directory_removal_rechecks_identity",
                "--ignored",
                "--nocapture",
            ])
            .env_remove("FLYENV_POC_HOME")
            .env("HOME", &user)
            .env("CFFIXED_USER_HOME", &user)
            .env("FLYENV_DATA_ROOT", &base)
            .env("TOMCAT_LEGACY_CHILD", &base)
            .status()
            .unwrap();
        assert!(status.success());
        return;
    };
    let base = PathBuf::from(child);
    assert_eq!(
        base.parent().unwrap(),
        env::temp_dir().canonicalize().unwrap()
    );
    assert!(
        base.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("flyenv-tomcat-removal-")
    );
    let root = paths::data_dir().unwrap();
    assert_eq!(root, paths::macos_default_root(&base.join("user")));
    assert_eq!(paths::ServerPaths::current().unwrap().run, base);
    let app = base.join("app");
    fs::create_dir(&app).unwrap();
    let package = app.join("static-tomcat-10.1.63");
    let sibling = app.join("static-tomcat-10.1.62");
    fs::create_dir(&sibling).unwrap();
    fs::write(sibling.join("keep"), "sibling").unwrap();
    let module = TomcatModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Arc::new(DiscoveryEnvironment::default()),
    )
    .unwrap();
    let catalog = root
        .join("tomcat/cache")
        .join(flyenv_core::download::github_release::CACHE);
    fs::create_dir_all(catalog.parent().unwrap()).unwrap();
    fs::write(catalog, r#"["10.1.63"]"#).unwrap();
    let version = "10.1.63";
    let row = || module.catalog().unwrap().remove(0);
    assert!(!row().installed);
    let copy = || {
        fs::create_dir(&package).unwrap();
        fs::create_dir(package.join("bin")).unwrap();
        fs::copy(
            source.join("bin/catalina.sh"),
            package.join("bin/catalina.sh"),
        )
        .unwrap();
    };
    copy();
    let first = row().removal_identity.unwrap();
    assert!(module.uninstall_confirmed(version, None).is_err());
    let moved = base.join("old");
    fs::rename(&package, &moved).unwrap();
    copy();
    assert!(module.uninstall_confirmed(version, Some(&first)).is_err());
    let current = row().removal_identity.unwrap();
    assert_ne!(current, first);
    module.scan(std::slice::from_ref(&source)).unwrap();
    let bin = source.join("bin/catalina.sh");
    let chosen = package.join("test profile");
    fs::create_dir(&chosen).unwrap();
    module.picked_service_data_directory(&bin, &chosen).unwrap();
    let config = fs::read(chosen.join("conf/server.xml")).unwrap();
    assert!(module.uninstall_confirmed(version, Some(&current)).is_err());
    assert_eq!(fs::read(chosen.join("conf/server.xml")).unwrap(), config);
    let outside = base.join("outside");
    fs::create_dir(&outside).unwrap();
    module
        .picked_service_data_directory(&bin, &outside)
        .unwrap();
    fs::rename(&chosen, base.join("retained")).unwrap();
    let fresh = row().removal_identity.unwrap();
    assert_eq!(
        module.uninstall_confirmed(version, Some(&fresh)).unwrap(),
        None
    );
    assert!(!package.exists() && !row().installed);
    assert!(moved.join("bin/catalina.sh").is_file());
    assert!(outside.join("conf/server.xml").is_file());
    assert_eq!(
        fs::read(base.join("retained/conf/server.xml")).unwrap(),
        config
    );
    assert_eq!(fs::read_to_string(sibling.join("keep")).unwrap(), "sibling");
}
