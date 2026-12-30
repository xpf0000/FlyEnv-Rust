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
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// Inspect the same wildcard used by the service without starting a provider,
/// opening a listener or creating a prefix when a site editor is opened first.
#[cfg(target_os = "macos")]
pub fn desktop_vhosts(server: &Path) -> Result<(String, BTreeSet<String>)> {
    use flyenv_core::files as checked;
    let root = server.join("nginx");
    let main = root.join("common/conf/nginx.conf");
    for dir in [&root, &root.join("common"), &root.join("common/conf")] {
        if dir.is_symlink() || dir.try_exists()? && !dir.is_dir() {
            return Err(Error::new("ownership", dir.display()));
        }
    }
    let (text, revision) = if !main.is_symlink() && !main.try_exists()? {
        (files::factory_text(&root)?, String::new())
    } else {
        checked::checked_private_file(&main, &root)?;
        let config = checked::read_config(&main, &root)?;
        (config.text, config.revision)
    };
    Ok((revision, prepare::original_vhosts(&root, &text)?))
}

pub struct NginxModule {
    installed_revision: Arc<std::sync::atomic::AtomicU64>,
    cache: std::sync::Arc<VersionCache>,
    environment: std::sync::Arc<DiscoveryEnvironment>,
    scans: flyenv_platform::scan::ScanControl,
    root: PathBuf,
    state: PathBuf,
    packages: PathBuf,
    #[cfg(target_os = "macos")]
    package_dir: Arc<File>,
    instance: Arc<File>,
    versions: Mutex<BTreeMap<PathBuf, flyenv_module_api::service::Installation>>,
    catalog: Mutex<Vec<download::Release>>,
    transfer: Arc<flyenv_core::download::Transfer>,
    service: Mutex<service::Service>,
    operations: Mutex<()>,
    file_write: Mutex<()>,
    sites: Option<sites::SiteSource>,
    live_site_ports: Mutex<BTreeSet<SocketAddr>>,
}

fn server_directory(
    owned: &ManagedDirectory,
    shared: Option<&flyenv_platform::paths::ServerPaths>,
) -> Result<PathBuf> {
    match shared {
        Some(paths) => {
            fs::create_dir_all(&paths.run)?;
            let run = ManagedDirectory {
                path: paths.run.canonicalize()?,
                lease: owned.lease.clone(),
            };
            run.create_subdirectory(Path::new("server/nginx"))
        }
        None => Ok(owned.path.clone()),
    }
}

/// Match SetupNginxConfig on a shared desktop profile without instantiating
/// a service or its package manager. The factory publishes without clobber.
#[cfg(target_os = "macos")]
pub fn prepare_shared_config(run: &Path) -> Result<()> {
    use flyenv_shared::managed::create_subdirectory_in;
    let root = create_subdirectory_in(run, Path::new("server/nginx"))?;
    let dir = create_subdirectory_in(&root, Path::new("common/conf"))?;
    let main = dir.join("nginx.conf");
    if !main.is_symlink() && !main.try_exists()? {
        files::install_factory(&main, &root)?;
    }
    Ok(())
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
        let shared = flyenv_platform::paths::ServerPaths::for_profile(&root)?;
        let owned = ManagedDirectory::open(&root, "nginx")?;
        let state = owned.path.clone();
        let private_packages = owned.create_subdirectory(Path::new("packages"))?;
        let root = server_directory(&owned, shared)?;
        let packages = if let Some(paths) = shared {
            let run = ManagedDirectory {
                path: paths.run.canonicalize()?,
                lease: owned.lease.clone(),
            };
            run.create_subdirectory(Path::new("app"))?
        } else {
            private_packages.clone()
        };
        let runtime = ManagedDirectory {
            path: root.clone(),
            lease: owned.lease.clone(),
        };
        for sub in ["common/conf", "common/logs", "common/run"] {
            runtime.create_subdirectory(Path::new(sub))?;
        }
        let conf = root.join("common/conf/nginx.conf");
        if (cfg!(target_os = "macos") || !owned.initialized()?) && !conf.try_exists()? {
            files::install_factory(&conf, &root)?;
        }
        owned.mark_initialized()?;
        // Staging directories are private to this exclusively locked prefix.
        // After a crash an interrupted install has no published package.
        for entry in fs::read_dir(private_packages)? {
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
            state,
            #[cfg(target_os = "macos")]
            package_dir: Arc::new(File::open(&packages)?),
            packages,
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
        self.packages.clone()
    }
    fn checked_file(&self, path: &Path) -> Result<PathBuf> {
        flyenv_core::files::checked_file(path, &self.root)
    }
    fn checked_log(&self, path: &Path) -> Result<PathBuf> {
        flyenv_core::files::checked_private_file(path, &self.prefix().join("logs"))
    }
}
