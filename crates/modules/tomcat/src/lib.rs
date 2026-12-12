//! The private base and foreground runtime for an installed Tomcat distribution.
#![cfg(unix)]

mod discovery;
mod documents;
mod server_xml;
mod service;
pub use documents::Documents;

use flyenv_core::{service::OwnedService, service_output, version_preferences};
use flyenv_module_api::{
    module::{
        CheckProvider, ConfigProvider, InstallationProvider, LogProvider, ModuleManifest,
        ModuleOperation, ServiceProvider, SoftwareModule,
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
        "service",
        "check",
        "config",
        "logs",
    ],
};

pub struct TomcatModule {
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
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "tomcat")?;
        owner.mark_initialized()?;
        Ok(Self {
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
            brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Versioned,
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
        vec![ModuleOperation::new("documentTarget", |args: Selected| {
            let _files = lock(&self.files)?;
            self.documents(&args.bin)
        })]
    }

    fn shutdown(&self) -> Result<()> {
        let _operation = lock(&self.operation)?;
        self.stop(ServiceAction::Stop).map(|_| ())
    }
}

impl Drop for TomcatModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
