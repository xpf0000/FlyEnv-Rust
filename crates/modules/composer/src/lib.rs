//! Composer is a command in the PHP workspace, with no service lifecycle.

#[cfg(target_os = "macos")]
mod discovery;
#[cfg(target_os = "macos")]
mod releases;

#[cfg(target_os = "macos")]
use flyenv_core::version_preferences;
#[cfg(target_os = "macos")]
use flyenv_module_api::{
    module::{InstallationProvider, ModuleManifest, SoftwareModule, VersionProvider},
    package_catalog::{BrewLookup, CatalogSpec},
    preferences::{VersionPreferences, VersionPreferencesProvider},
};
#[cfg(target_os = "macos")]
use flyenv_platform::{
    discovery_env::DiscoveryEnvironment, scan::ScanControl, version_cache::VersionCache,
};
#[cfg(target_os = "macos")]
use flyenv_shared::{Result, lock, managed::ManagedDirectory};
#[cfg(target_os = "macos")]
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

#[cfg(target_os = "macos")]
pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "composer",
    capabilities: &["installations", "versions", "packageCatalog"],
};

#[cfg(target_os = "macos")]
pub struct ComposerModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    packages: releases::Packages,
    verified: Mutex<BTreeSet<PathBuf>>,
    operation: Mutex<()>,
}

#[cfg(target_os = "macos")]
impl ComposerModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, MANIFEST.type_flag)?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            cache,
            environment,
            scans: Default::default(),
            packages: Default::default(),
            verified: Default::default(),
            operation: Default::default(),
        })
    }
}

#[cfg(target_os = "macos")]
impl VersionPreferencesProvider for ComposerModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }

    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _guard = lock(&self.operation)?;
        version_preferences::save(&self.owner.path, value, |bin| {
            Ok(lock(&self.verified)?.contains(bin))
        })
    }
}

#[cfg(target_os = "macos")]
impl SoftwareModule for ComposerModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }
    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(self)
    }
    fn package_catalog(&self) -> Option<CatalogSpec> {
        Some(CatalogSpec {
            package: "composer",
            brew_lookup: BrewLookup::Direct,
            official_brew: None,
            row_actions: true,
            port_package: None,
            port_description: "",
            port_version: None,
            port_companions: None,
        })
    }
    fn shutdown(&self) -> Result<()> {
        self.packages.transfer.shutdown(Duration::from_secs(5))
    }
}

#[cfg(any(target_os = "macos", windows, test))]
mod phar;

#[cfg(any(windows, test))]
pub mod windows;
