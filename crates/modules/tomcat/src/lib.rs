//! The private base and foreground runtime for an installed Tomcat distribution.
#![cfg(unix)]

mod base;
mod discovery;
mod documents;
mod packages;
mod server_xml;
mod service;
pub mod site;
pub use documents::Documents;

use flyenv_core::{service::OwnedService, service_output, version_preferences};
use flyenv_module_api::{
    module::{
        CheckProvider, ConfigProvider, InstallationProvider, LogProvider, ModuleManifest,
        ModuleOperation, ServiceProvider, SoftwareModule, VersionProvider,
    },
    package_catalog::CatalogSpec,
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::ServiceAction,
};
use flyenv_platform::{
    discovery_env::DiscoveryEnvironment, scan::ScanControl, version_cache::VersionCache,
};
use flyenv_shared::{Result, lock, managed::ManagedDirectory};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "tomcat",
    capabilities: &[
        "installations",
        "packageCatalog",
        "versions",
        "service",
        "check",
        "config",
        "logs",
    ],
};

pub struct TomcatModule {
    packages: packages::Packages,
    sites: Option<site::Source>,
    owner: ManagedDirectory,
    environment: Arc<DiscoveryEnvironment>,
    cache: Arc<VersionCache>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, discovery::Distribution>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    active: Mutex<Option<Arc<service::Launch>>>,
    output: Mutex<Option<service_output::Capture>>,
}

impl TomcatModule {
    pub fn with_sites(mut self, sites: site::Source) -> Self {
        self.sites = Some(sites);
        self
    }

    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "tomcat")?;
        owner.mark_initialized()?;
        Ok(Self {
            packages: Default::default(),
            sites: None,
            owner,
            environment,
            cache,
            scans: Default::default(),
            verified: Default::default(),
            files: Default::default(),
            operation: Default::default(),
            service: Default::default(),
            active: Default::default(),
            output: Default::default(),
        })
    }
}

impl VersionPreferencesProvider for TomcatModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }

    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _guard = lock(&self.files)?;
        version_preferences::save(&self.owner.path, value, |path| {
            Ok(lock(&self.verified)?
                .get(path)
                .is_some_and(discovery::Distribution::matches))
        })
    }
}

impl SoftwareModule for TomcatModule {
    fn managed_files(
        &self,
        version: Option<&str>,
        bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        self.profile_files(version, bin, logs)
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

    fn service(&self) -> Option<&dyn ServiceProvider> {
        Some(self)
    }

    fn package_catalog(&self) -> Option<CatalogSpec> {
        Some(CatalogSpec {
            package: "tomcat",
            port_package: None,
            brew_lookup: flyenv_module_api::package_catalog::BrewLookup::VersionedSearch,
            row_actions: true,
            official_brew: None,
            port_description: "",
            port_version: None,
            port_companions: None,
        })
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

    fn picked_service_data_directory(&self, bin: &Path, path: &Path) -> Result<PathBuf> {
        self.bind_base(bin, path)
    }

    fn service_data_directory(&self, bin: &Path) -> Result<PathBuf> {
        let _files = lock(&self.files)?;
        Ok(self.documents(bin)?.directory)
    }

    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Selected {
            bin: PathBuf,
        }
        let mut operations = site::operations(self);
        operations.push(ModuleOperation::new("documentTarget", |args: Selected| {
            let _files = lock(&self.files)?;
            self.documents(&args.bin)
        }));
        operations
    }

    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(self)
    }

    fn shutdown(&self) -> Result<()> {
        let transfer = self
            .packages
            .transfer
            .shutdown(std::time::Duration::from_secs(5));
        let _operation = lock(&self.operation)?;
        self.stop(ServiceAction::Stop).and(transfer)
    }
}

impl Drop for TomcatModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

#[test]
fn managed_files_tomcat_never_initializes_catalina_base() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let module = TomcatModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Arc::default(),
    )?;
    let config = module.managed_files(Some("10.1.14"), None, false)?;
    assert_eq!(config.len(), 7);
    let base = root.join("tomcat/profiles/tomcat10");
    assert_eq!(config[0].1, base.join("conf/server.xml"));
    assert_eq!(config[6].1, base.join("conf/catalina.policy"));
    assert_eq!(
        module.managed_files(Some("10"), None, true)?[0].1,
        base.join("logs/catalina.out")
    );
    assert!(module.managed_files(Some("/other"), None, true).is_err());
    assert!(!root.join("tomcat/profiles").exists());
    Ok(())
}
