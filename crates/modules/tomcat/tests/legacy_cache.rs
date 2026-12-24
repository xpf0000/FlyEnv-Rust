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
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().canonicalize().unwrap();
    let archive = fs::read(env::var_os("FLYENV_TOMCAT_ARCHIVE").unwrap()).unwrap();
    for mode in ["valid", "damaged", "cancel"] {
        let run = home.join(mode);
        let old = run.join("server/cache/static-tomcat-10.1.63.tar.gz");
        fs::create_dir_all(old.parent().unwrap()).unwrap();
        let original: &[u8] = if mode != "damaged" {
            &archive
        } else {
            b"truncated"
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
#[ignore = "Child of cache_copy_and_retry"]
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
    loop {
        let p = module.progress().unwrap();
        match p.state {
            TransferState::Downloading if mode == "cancel" && !cancelled && p.bytes > 0 => {
                assert!(module.install("10.1.63").is_err());
                println!("cancel after {} bytes", p.bytes);
                module.cancel().unwrap();
                cancelled = true;
            }
            TransferState::Cancelled if cancelled && !retried => {
                let cached = root.join("tomcat/cache/tomcat-10.1.63.tar.gz");
                assert!(!cached.exists());
                assert!(!module.catalog().unwrap()[0].installed);
                let packages = root.join("tomcat/packages");
                assert!(fs::read_dir(packages).unwrap().next().is_none());
                fs::copy(env::var_os("FLYENV_TOMCAT_ARCHIVE").unwrap(), cached).unwrap();
                module.install("10.1.63").unwrap();
                retried = true;
            }
            TransferState::Installed => {
                println!("{mode:?} network bytes {}", p.bytes);
                assert_eq!(retried, mode == "cancel");
                assert_eq!(p.bytes == 0, mode != "damaged");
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
