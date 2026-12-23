//! Nginx operations on a dedicated, exclusively locked application prefix.
//! The application invokes typed capabilities on worker threads. Service state
//! and download progress can be queried concurrently with slow operations.
const HOMEBREW_FORMULA: &str = "nginx";
pub use flyenv_shared::Error;
use flyenv_shared::{Result, lock};
mod download;
mod module;
pub use module::MANIFEST;
mod files;
#[cfg(target_os = "macos")]
const FACTORY: &str = include_str!("macos/nginx.conf");
#[cfg(not(target_os = "macos"))]
const FACTORY: &str = include_str!("nginx.conf");
mod preferences;
#[cfg(target_os = "macos")]
mod prepare;
mod scan;
mod service;
mod sites;
pub use sites::SiteConfiguration;

use flyenv_platform::{discovery_env::DiscoveryEnvironment, version_cache::VersionCache};
use flyenv_shared::managed::ManagedDirectory;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub struct NginxModule {
    installed_revision: Arc<std::sync::atomic::AtomicU64>,
    cache: std::sync::Arc<VersionCache>,
    environment: std::sync::Arc<DiscoveryEnvironment>,
    scans: flyenv_platform::scan::ScanControl,
    root: PathBuf,
    instance: Arc<File>,
    versions: Mutex<BTreeMap<PathBuf, flyenv_module_api::service::Installation>>,
    catalog: Mutex<Vec<download::Release>>,
    transfer: Arc<flyenv_core::download::Transfer>,
    service: Mutex<service::Service>,
    operations: Mutex<()>,
    file_write: Mutex<()>,
    sites: Option<sites::SiteSource>,
    live_site_ports: Mutex<BTreeSet<u16>>,
}

impl NginxModule {
    pub fn open(root: PathBuf) -> Result<Self> {
        let cache = std::sync::Arc::new(VersionCache::new(root.to_owned()));
        Self::with_cache(root, cache)
    }

    pub fn with_cache(root: PathBuf, cache: std::sync::Arc<VersionCache>) -> Result<Self> {
        Self::with_discovery(root, cache, Default::default())
    }

    pub fn with_discovery(
        root: PathBuf,
        cache: std::sync::Arc<VersionCache>,
        environment: std::sync::Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owned = ManagedDirectory::open(&root, "nginx")?;
        let root = owned.path.clone();
        for sub in [
            "common",
            "common/conf",
            "common/logs",
            "common/run",
            "packages",
        ] {
            owned.create_subdirectory(Path::new(sub))?;
        }
        if !owned.initialized()? {
            let conf = root.join("common/conf/nginx.conf");
            if !conf.try_exists()? {
                files::install_factory(&conf)?;
            }
            owned.mark_initialized()?;
        }
        // Staging directories are private to this exclusively locked prefix.
        // After a crash an interrupted install has no published package.
        for entry in fs::read_dir(root.join("packages"))? {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if (name.starts_with(".transfer-") || name.starts_with(".uninstall-"))
                && entry.file_type()?.is_dir()
            {
                fs::remove_dir_all(entry.path())?;
            }
        }
        Ok(Self {
            installed_revision: Arc::default(),
            cache,
            environment,
            scans: Default::default(),
            root,
            instance: owned.lease,
            versions: Mutex::default(),
            catalog: Mutex::default(),
            transfer: Arc::default(),
            service: Mutex::default(),
            operations: Mutex::default(),
            file_write: Mutex::default(),
            sites: None,
            live_site_ports: Mutex::default(),
        })
    }
    fn prefix(&self) -> PathBuf {
        self.root.join("common")
    }
    fn config(&self) -> PathBuf {
        self.prefix().join("conf/nginx.conf")
    }
    fn packages(&self) -> PathBuf {
        self.root.join("packages")
    }
    fn checked_file(&self, path: &Path) -> Result<PathBuf> {
        flyenv_core::files::checked_file(path, &self.root)
    }
    fn checked_log(&self, path: &Path) -> Result<PathBuf> {
        flyenv_core::files::checked_private_file(path, &self.prefix().join("logs"))
    }
}
