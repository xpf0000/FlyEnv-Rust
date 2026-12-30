//! The original OpenSearch plugin on macOS, including its companion Dashboards.
#![cfg(target_os = "macos")]
mod desktop;
pub use desktop::desktop_path_key;
mod discovery;
mod document;
mod operations;
mod panel;
mod security;
mod service;
mod startup;
mod tls;

use flyenv_core::{service::OwnedService, version_preferences};
use flyenv_module_api::{
    module::{
        ConfigProvider, InstallationProvider, LogProvider, ModuleManifest, ModuleOperation,
        ServiceProvider, SoftwareModule,
    },
    preferences::{VersionPreferences, VersionPreferencesProvider},
};
use flyenv_platform::{
    discovery_env::DiscoveryEnvironment, scan::ScanControl, version_cache::VersionCache,
};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "opensearch",
    capabilities: &[
        "installations",
        "service",
        "config",
        "logs",
        "packageCatalog",
        "terminal",
    ],
};
pub struct OpenSearchModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    issued_directories: Mutex<BTreeMap<PathBuf, (PathBuf, String)>>,
    withdrawing: Box<dyn Fn() -> bool + Send + Sync>,
    panel: panel::Panel,
    runtime: Mutex<Option<service::Runtime>>,
}

impl OpenSearchModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "opensearch")?;
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        owner.create_subdirectory(Path::new("runtime"))?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            cache,
            environment,
            scans: Default::default(),
            verified: Default::default(),
            files: Default::default(),
            operation: Default::default(),
            service: Default::default(),
            issued_directories: Default::default(),
            withdrawing: Box::new(|| false),
            panel: Default::default(),
            runtime: Default::default(),
        })
    }
    pub fn with_withdrawal(mut self, pending: impl Fn() -> bool + Send + Sync + 'static) -> Self {
        self.withdrawing = Box::new(pending);
        self
    }
    fn admitted(&self) -> Result<()> {
        flyenv_platform::command::check_active()?;
        if (self.withdrawing)() {
            return Err(Error::new("closing", "OpenSearch plugin is being disabled"));
        }
        Ok(())
    }
    fn installation(&self, bin: &Path) -> Result<discovery::Install> {
        let rows = lock(&self.verified)?;
        let install = rows
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified OpenSearch installation"))?;
        install.verify()?;
        Ok(install.clone())
    }

    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        // Homebrew launches the wrapper, even when the JVM lives in libexec.
        version_preferences::runtime(&self.owner.path).with_entries(
            &self.verified,
            |_, row| (&row.version, &row.install_dir),
            |a, b| a == b,
        )
    }
}
impl VersionPreferencesProvider for OpenSearchModule {
    fn versioned_notes(&self) -> bool {
        true
    }

    fn get_preferences(&self) -> Result<VersionPreferences> {
        self.desktop_preferences().read()
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        self.desktop_preferences().save(value, |path| {
            let row = self.installation(path)?;
            Ok((row.version, row.install_dir))
        })
    }
}
impl SoftwareModule for OpenSearchModule {
    fn managed_files(
        &self,
        version: Option<&str>,
        bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let Some(bin) = bin else {
            return Ok(Vec::new());
        };
        let install = self.installation(bin)?;
        if version.is_some_and(|v| v != install.version) {
            return Err(Error::new("selection", "OpenSearch installation changed"));
        }
        install.documents(logs)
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
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        self.actions()
    }
    fn package_catalog(&self) -> Option<flyenv_module_api::package_catalog::CatalogSpec> {
        use flyenv_module_api::package_catalog::{BrewLookup, CatalogSpec};
        Some(CatalogSpec {
            package: "opensearch",
            port_package: None,
            brew_lookup: BrewLookup::Direct,
            row_actions: true,
            official_brew: None,
            port_description: "",
            port_version: None,
            port_companions: None,
        })
    }
    fn shutdown(&self) -> Result<()> {
        let _guard = lock(&self.operation)?;
        self.stop(flyenv_module_api::service::ServiceAction::Stop)
            .map(|_| ())
    }
}
impl Drop for OpenSearchModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
