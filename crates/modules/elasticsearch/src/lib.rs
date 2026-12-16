//! Installed Elasticsearch engines with one owned service and versioned databases.
#![cfg(unix)]
mod discovery;
mod document;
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
    type_flag: "elasticsearch",
    capabilities: &["installations", "service", "check", "config", "logs"],
};
pub struct ElasticsearchModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    runtime: Mutex<Option<Arc<service::Plan>>>,
}

impl ElasticsearchModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "elasticsearch")?;
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        for name in ["runtime", "profiles"] {
            owner.create_subdirectory(Path::new(name))?;
        }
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
        })
    }
    fn installation(&self, bin: &Path) -> Result<discovery::Install> {
        let rows = lock(&self.verified)?;
        let install = rows.get(bin).ok_or_else(|| {
            Error::new("selection", "Select a verified Elasticsearch installation")
        })?;
        install.verify()?;
        Ok(install.clone())
    }
}
impl VersionPreferencesProvider for ElasticsearchModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        version_preferences::save(&self.owner.path, value, |path| {
            self.installation(path).map(|_| true)
        })
    }
}
impl SoftwareModule for ElasticsearchModule {
    fn managed_files(
        &self,
        version: Option<&str>,
        bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let root = &self.owner.path;
        let Some(bin) = bin else {
            return Ok(Vec::new());
        };
        let install = self.installation(bin)?;
        if version.is_some_and(|v| v != install.version) {
            return Err(Error::new(
                "selection",
                "Elasticsearch installation changed",
            ));
        }
        // The launcher uses a private development profile. Opening that profile
        // would read elasticsearch.yml and require prior activation.
        let (dir, names): (&str, &[&str]) = if logs {
            ("logs", &document::LOGS)
        } else {
            ("config", &document::CONFIGS)
        };
        let path = root.join("profiles").join(install.id).join(dir);
        Ok(names
            .iter()
            .map(|&name| (name.into(), path.join(name)))
            .collect())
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
        struct Selected {
            bin: PathBuf,
        }
        vec![
            ModuleOperation::new("enableDevelopment", |selected: Selected| {
                self.enable_development(&selected.bin)
            }),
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
impl Drop for ElasticsearchModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
