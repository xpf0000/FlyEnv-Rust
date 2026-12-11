//! Installed Meilisearch engines with one owned service and versioned databases.
#![cfg(unix)]
mod discovery;
mod document;
use flyenv_core::service_output as output;
mod redaction;
mod service;
mod settings;

use flyenv_core::{service::OwnedService, version_preferences};
use flyenv_module_api::{
    module::{
        CheckProvider, ConfigProvider, InstallationProvider, LogProvider, ModuleManifest,
        ModuleOperation, ServiceProvider, SoftwareModule,
    },
    preferences::{VersionPreferences, VersionPreferencesProvider},
};
use flyenv_platform::{
    discovery_env::DiscoveryEnvironment,
    scan::ScanControl,
    version_cache::{Fingerprint, VersionCache},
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
    type_flag: "meilisearch",
    capabilities: &["installations", "service", "check", "config", "logs"],
};
pub struct MeilisearchModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    runtime: Mutex<Option<Arc<service::Plan>>>,
    output: Mutex<Option<output::Capture>>,
}

impl MeilisearchModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "meilisearch")?;
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        for name in ["runtime", "home"] {
            owner.create_subdirectory(Path::new(name))?;
        }
        document::initialize(&owner.path)?;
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
            runtime: Default::default(),
            output: Default::default(),
        })
    }
    fn verified_version(&self, bin: &Path) -> Result<String> {
        let rows = lock(&self.verified)?;
        let install = rows
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified Meilisearch installation"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&install.identity)
        {
            return Err(Error::new(
                "selection",
                "The Meilisearch executable changed; refresh installed versions",
            ));
        }
        Ok(install.version.clone())
    }
}
impl VersionPreferencesProvider for MeilisearchModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        version_preferences::save(&self.owner.path, value, |path| {
            self.verified_version(path).map(|_| true)
        })
    }
}
impl SoftwareModule for MeilisearchModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }
    fn check_provider(&self) -> Option<&dyn CheckProvider> {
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
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Empty {}
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Selected {
            bin: PathBuf,
        }
        vec![
            ModuleOperation::new("webUrl", |_: Empty| self.web_url()),
            ModuleOperation::new("documentTarget", |selected: Selected| {
                self.document_target(&selected.bin)
            }),
        ]
    }
    fn shutdown(&self) -> Result<()> {
        let _guard = lock(&self.operation)?;
        self.stop(flyenv_module_api::service::ServiceAction::Stop)
            .map(|_| ())
    }
}
impl Drop for MeilisearchModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
