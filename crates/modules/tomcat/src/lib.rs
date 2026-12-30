//! The private base and foreground runtime for an installed Tomcat distribution.
#![cfg(any(windows, unix))]

mod base;
mod discovery;
mod documents;
#[cfg(unix)]
mod packages;
mod server_xml;
mod service;
pub mod site;
#[cfg(any(windows, test))]
pub use documents::windows::{FileAccess, FileRole};
pub use documents::{DocumentState, Documents};

use flyenv_core::{service::OwnedService, service_output, version_preferences};
#[cfg(unix)]
use flyenv_module_api::{module::VersionProvider, package_catalog::CatalogSpec};
use flyenv_module_api::{
    module::{
        CheckProvider, ConfigProvider, InstallationProvider, LogProvider, ModuleManifest,
        ModuleOperation, ServiceProvider, SoftwareModule,
    },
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
        #[cfg(unix)]
        "packageCatalog",
        #[cfg(unix)]
        "versions",
        "service",
        "check",
        "config",
        "logs",
    ],
};

pub struct TomcatModule {
    #[cfg(unix)]
    packages: packages::Packages,
    sites: Option<site::Source>,
    owner: ManagedDirectory,
    #[cfg(unix)]
    environment: Arc<DiscoveryEnvironment>,
    cache: Arc<VersionCache>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, discovery::Distribution>>,
    files: Mutex<documents::Edits>,
    #[cfg(any(windows, test))]
    document_access: Option<documents::windows::Access>,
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
        #[cfg(windows)]
        let _ = environment;
        let owner = ManagedDirectory::open(root, "tomcat")?;
        owner.mark_initialized()?;
        Ok(Self {
            #[cfg(unix)]
            packages: Default::default(),
            sites: None,
            owner,
            #[cfg(unix)]
            environment,
            cache,
            scans: Default::default(),
            verified: Default::default(),
            files: Default::default(),
            #[cfg(any(windows, test))]
            document_access: None,
            operation: Default::default(),
            service: Default::default(),
            active: Default::default(),
            output: Default::default(),
        })
    }
}

/// A legacy Unix background launcher is not the user's choice of the
/// foreground command, even for the same installation and release.
pub fn is_legacy_launcher(bin: &Path) -> bool {
    cfg!(unix) && bin.ends_with("startup.sh")
}

impl TomcatModule {
    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        version_preferences::runtime(&self.owner.path)
            .with_bin_filter(|bin| !is_legacy_launcher(bin))
            .with_entries(
                &self.verified,
                |_, row| (&row.version, &row.home),
                |a, b| a == b,
            )
    }
}

impl VersionPreferencesProvider for TomcatModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        self.desktop_preferences().read()
    }

    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _guard = lock(&self.files)?;
        self.desktop_preferences().save(value, |path| {
            let rows = lock(&self.verified)?;
            let row = rows
                .get(path)
                .filter(|item| item.matches())
                .ok_or_else(|| {
                    flyenv_shared::Error::new("selection", "Select a scanned executable")
                })?;
            Ok((row.version.clone(), row.home.clone()))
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

    #[cfg(unix)]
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
        operations.push(ModuleOperation::new(
            "documentState",
            |args: documents::Observe| self.document_state(&args.kind),
        ));
        operations.push(ModuleOperation::new("documentTarget", |args: Selected| {
            let _files = lock(&self.files)?;
            self.display_documents(&args.bin)
        }));
        operations
    }

    #[cfg(unix)]
    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(self)
    }

    fn shutdown(&self) -> Result<()> {
        #[cfg(windows)]
        let transfer = Ok(());
        #[cfg(unix)]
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
        base.join("logs").join(documents::console_name())
    );
    assert!(module.managed_files(Some("/other"), None, true).is_err());
    assert!(!root.join("tomcat/profiles").exists());
    Ok(())
}
