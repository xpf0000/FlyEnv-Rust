#![cfg(all(target_os = "macos", target_arch = "aarch64"))]

use flyenv_module_api::{download::TransferState, module::VersionProvider};
use flyenv_platform::{discovery_env::DiscoveryEnvironment, version_cache::VersionCache};
use flyenv_rustfs::RustFsModule;
use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

const VERSION: &str = "1.1.0-preview.1";
const EXPANDED_BYTES: u64 = 889_691_208;
const SHA256: &str = "4f216c440bf1524f89ca0383723cdef78a8dbbc27fc843941194abb45c6b68a0";

#[test]
#[ignore = "requires FLYENV_RUSTFS_PREVIEW_ZIP and network access to official GitHub metadata"]
fn cancels_during_the_real_preview_binary_extraction_and_retries() {
    let archive = PathBuf::from(
        std::env::var_os("FLYENV_RUSTFS_PREVIEW_ZIP").expect("path to the official prebuilt ZIP"),
    );
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let module = RustFsModule::new(
        &root,
        Arc::new(VersionCache::new(root.join("version-cache"))),
        Arc::new(DiscoveryEnvironment::default()),
    )
    .unwrap();
    let owner = root.join("rustfs");
    let cache = owner.join("cache");
    fs::create_dir(&cache).unwrap();
    fs::write(
        cache.join("versions-mac-arm64.json"),
        format!(r#"["{VERSION}"]"#),
    )
    .unwrap();
    let cached = cache.join(format!("rustfs-{VERSION}.zip"));
    let cloned = Command::new("/bin/cp")
        .arg("-c")
        .arg(&archive)
        .arg(&cached)
        .status()
        .is_ok_and(|status| status.success());
    if !cloned {
        fs::copy(&archive, cached).unwrap();
    }
    let retained = owner.join("existing-data");
    fs::write(&retained, b"independently retained data").unwrap();
    module.catalog().unwrap();
    let packages = owner.join("packages");
    let destination = packages.join(format!("rustfs-{VERSION}"));
    module.install(VERSION).unwrap();
    let until = Instant::now() + Duration::from_secs(100);
    let decoded = loop {
        let progress = module.progress().unwrap();
        assert!(
            matches!(
                progress.state,
                TransferState::Downloading | TransferState::Verifying | TransferState::Installing
            ),
            "{progress:?}"
        );
        if let Some(bytes) = staged_binary_size(&packages).unwrap() {
            break bytes;
        }
        assert!(Instant::now() < until, "RustFS did not enter extraction");
        thread::sleep(Duration::from_millis(4));
    };
    let cancellation = Instant::now();
    module.cancel().unwrap();
    loop {
        let progress = module.progress().unwrap();
        if progress.state == TransferState::Cancelled {
            break;
        }
        assert!(
            cancellation.elapsed() < Duration::from_secs(5),
            "{progress:?}"
        );
        assert!(!matches!(
            progress.state,
            TransferState::Error | TransferState::Installed
        ));
        thread::sleep(Duration::from_millis(5));
    }
    println!(
        "Cancelled at {decoded}/{EXPANDED_BYTES} decoded bytes in {:.3}s",
        cancellation.elapsed().as_secs_f64()
    );
    assert!(!destination.exists());
    assert_eq!(fs::read_dir(&packages).unwrap().count(), 0);
    assert_eq!(fs::read(&retained).unwrap(), b"independently retained data");
    let cancelled = module.catalog().unwrap().pop().unwrap();
    assert!(!cancelled.installed && cancelled.removal_identity.is_none());

    module.install(VERSION).unwrap();
    let until = Instant::now() + Duration::from_secs(150);
    loop {
        let progress = module.progress().unwrap();
        if progress.state == TransferState::Installed {
            assert_eq!(progress.sha256.as_deref(), Some(SHA256));
            break;
        }
        assert!(Instant::now() < until, "{progress:?}");
        assert!(!matches!(
            progress.state,
            TransferState::Error | TransferState::Cancelled
        ));
        thread::sleep(Duration::from_millis(30));
    }
    let installed = module.catalog().unwrap().pop().unwrap();
    assert!(installed.installed && installed.managed);
    let identity = installed
        .removal_identity
        .as_deref()
        .expect("installation receipt");
    assert!(
        module
            .uninstall_confirmed(VERSION, Some(identity))
            .unwrap()
            .is_none()
    );
    assert!(!destination.exists());
}

fn staged_binary_size(packages: &Path) -> io::Result<Option<u64>> {
    for parent in fs::read_dir(packages)? {
        let parent = parent?;
        if !parent
            .file_name()
            .to_string_lossy()
            .starts_with(".transfer-")
        {
            continue;
        }
        for stage in fs::read_dir(parent.path())? {
            if let Ok(size) = stage?
                .path()
                .join("rustfs")
                .metadata()
                .map(|meta| meta.len())
                && (8 * 1024 * 1024..EXPANDED_BYTES).contains(&size)
            {
                return Ok(Some(size));
            }
        }
    }
    Ok(None)
}
#[test]
#[ignore = "live GitHub metadata and a deliberately invalid RustFS cache entry"]
fn invalid_cache_cannot_publish_or_replace_a_sibling() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let module = RustFsModule::new(
        &root,
        Arc::new(VersionCache::new(root.join("version-cache"))),
        Default::default(),
    )
    .unwrap();
    let owner = root.join("rustfs");
    let cache = owner.join("cache");
    fs::create_dir(&cache).unwrap();
    fs::write(
        cache.join("versions-mac-arm64.json"),
        r#"["1.0.7","1.1.0-preview.1"]"#,
    )
    .unwrap();
    let broken = cache.join("rustfs-1.0.7.zip");
    fs::write(&broken, b"bad zip").unwrap();
    let peer = cache.join("rustfs-1.1.0-preview.1.zip");
    fs::write(&peer, b"keep").unwrap();
    module.catalog().unwrap();
    module.install("1.0.7").unwrap();
    assert!(module.install("1.0.7").is_err());
    let until = Instant::now() + Duration::from_secs(120);
    while broken.exists() {
        let status = module.progress().unwrap();
        assert!(
            Instant::now() < until
                && !matches!(
                    status.state,
                    TransferState::Installed | TransferState::Error
                ),
            "{status:?}"
        );
        thread::sleep(Duration::from_millis(10));
    }
    module.cancel().unwrap();
    while module.progress().unwrap().state != TransferState::Cancelled {
        assert!(Instant::now() < until);
        thread::sleep(Duration::from_millis(20));
    }
    assert!(!owner.join("packages/rustfs-1.0.7").exists());
    assert_eq!(fs::read(peer).unwrap(), b"keep");
}
