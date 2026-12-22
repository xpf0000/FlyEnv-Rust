//! Verified Apache installations and a single private foreground HTTP service.
#![cfg(unix)]
mod discovery;
mod document;

mod runtime;
mod service;
mod sites;
mod template;
use flyenv_core::version_preferences;
use flyenv_module_api::{
    module::{
        CheckProvider, ConfigProvider, InstallationProvider, LogProvider, ModuleManifest,
        ServiceProvider, SoftwareModule,
    },
    package_catalog::{BrewLookup, CatalogSpec, PortQuery},
    preferences::{VersionPreferences, VersionPreferencesProvider},
};
use flyenv_platform::{
    discovery_env::DiscoveryEnvironment, scan::ScanControl, version_cache::VersionCache,
};
use flyenv_shared::{Result, lock, managed::ManagedDirectory};
pub use sites::{SiteConfiguration, SiteSource};

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "apache",
    capabilities: &[
        "installations",
        "packageCatalog",
        "service",
        "check",
        "config",
        "logs",
    ],
};

pub struct ApacheModule {
    owner: ManagedDirectory,
    environment: Arc<DiscoveryEnvironment>,
    cache: Arc<VersionCache>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
    files: Mutex<()>,
    service: Mutex<flyenv_core::service::OwnedService>,
    operation: Mutex<()>,
    sites: Option<SiteSource>,
    runtime: Mutex<Option<runtime::Runtime>>,
}
impl ApacheModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "apache")?;
        for dir in ["common", "common/conf", "common/logs", "www", "runtime"] {
            owner.create_subdirectory(Path::new(dir))?;
        }
        document::initialize(
            &owner.path.join("www/index.html"),
            b"<!doctype html><title>FlyEnv Apache</title><h1>FlyEnv Apache</h1>\n",
        )?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            cache,
            environment,
            scans: Default::default(),
            verified: Default::default(),
            files: Default::default(),
            service: Default::default(),
            operation: Default::default(),
            runtime: Default::default(),
            sites: None,
        })
    }
}
impl VersionPreferencesProvider for ApacheModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        version_preferences::save(&self.owner.path, value, |bin| {
            let installs = lock(&self.verified)?;
            if let Some(installation) = installs.get(bin) {
                installation.verify(bin)?;
                return Ok(true);
            }
            Ok(false)
        })
    }
}
impl SoftwareModule for ApacheModule {
    fn managed_files(
        &self,
        _version: Option<&str>,
        bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        if logs {
            let dir = self.owner.path.join("common/logs");
            Ok(vec![
                ("error".into(), dir.join("error_log")),
                ("access".into(), dir.join("access_log")),
            ])
        } else if let Some(bin) = bin {
            Ok(vec![("main".into(), self.config_location(bin)?)])
        } else {
            Ok(Vec::new())
        }
    }

    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }
    fn package_catalog(&self) -> Option<CatalogSpec> {
        Some(CatalogSpec {
            package: "httpd",
            brew_lookup: BrewLookup::Direct,
            official_brew: None,
            row_actions: true,
            port_package: Some(PortQuery {
                installed: Some(|_| Path::new("/opt/local/sbin/apachectl").exists()),
                .."apache".into()
            }),
            port_description: "The extremely popular second version of the Apache http server",
            port_version: None,
            port_companions: None,
        })
    }
    fn service(&self) -> Option<&dyn ServiceProvider> {
        Some(self)
    }
    fn check_provider(&self) -> Option<&dyn CheckProvider> {
        Some(self)
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    fn shutdown(&self) -> Result<()> {
        let _op = lock(&self.operation)?;
        self.stop(flyenv_module_api::service::ServiceAction::Stop)
            .map(|_| ())
    }
}
impl Drop for ApacheModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
