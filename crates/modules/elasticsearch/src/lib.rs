//! Installed Elasticsearch engines with one owned service and versioned databases.
#![cfg(unix)]
mod discovery;
mod distribution;
mod document;
mod releases;
mod service;
mod settings;

use flyenv_core::download::{Progress, managed_zip::Packages};
use flyenv_core::{service::OwnedService, version_preferences};
use flyenv_module_api::{
    download::ReleaseInfo,
    module::{
        CheckProvider, ConfigProvider, InstallationProvider, LogProvider, ModuleManifest,
        ModuleOperation, ServiceProvider, SoftwareModule, VersionProvider,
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
    capabilities: &[
        "installations",
        "service",
        "check",
        "config",
        "logs",
        "versions",
    ],
};
pub struct ElasticsearchModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    packages: Packages<releases::Release>,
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
            packages: Packages::per_version(),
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
impl ElasticsearchModule {
    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        version_preferences::runtime(&self.owner.path)
            .with_versions(&self.verified, |row| &row.version)
    }
}

impl VersionPreferencesProvider for ElasticsearchModule {
    fn versioned_notes(&self) -> bool {
        true
    }

    fn get_preferences(&self) -> Result<VersionPreferences> {
        self.desktop_preferences().read()
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        self.desktop_preferences().save(value, |path| {
            Ok((
                self.installation(path)?.version,
                version_preferences::installation_directory(path).to_owned(),
            ))
        })
    }
}

impl ElasticsearchModule {
    fn remove(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        self.packages.remove(
            &self.owner,
            &self.operation,
            version,
            identity,
            |dir, verify| {
                flyenv_core::download::managed_zip::stop_owned_service(
                    dir,
                    identity,
                    self.status()?,
                    verify,
                    || {
                        self.stop(flyenv_module_api::service::ServiceAction::Stop)
                            .map(|_| ())
                    },
                )
            },
        )
    }
}
impl SoftwareModule for ElasticsearchModule {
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
            return Err(Error::new(
                "selection",
                "Elasticsearch installation changed",
            ));
        }
        let (dir, names): (&str, &[&str]) = if logs {
            ("logs", &document::LOGS)
        } else {
            ("config", &document::CONFIGS)
        };
        let path = self.profile_path(&install)?.join(dir);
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
        let mut operations = vec![
            ModuleOperation::new("enableDevelopment", |selected: Selected| {
                self.enable_development(&selected.bin)
            }),
            ModuleOperation::new("documentTarget", |selected: Selected| {
                self.document_target(&selected.bin)
            }),
        ];
        operations.extend(self.packages.transfer_operations(&self.owner));
        operations
    }
    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(self)
    }
    fn shutdown(&self) -> Result<()> {
        let transfer = self
            .packages
            .shutdown_transfers(std::time::Duration::from_secs(5));
        let _guard = lock(&self.operation)?;
        self.stop(flyenv_module_api::service::ServiceAction::Stop)?;
        transfer
    }
}
impl VersionProvider for ElasticsearchModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.packages.catalog(&self.owner)
    }
    fn removal_identity(&self, version: &str) -> Result<Option<String>> {
        self.packages.removal_identity(&self.owner, version)
    }
    fn install(&self, version: &str) -> Result<Progress> {
        self.packages.install(&self.owner, version)
    }
    fn progress(&self) -> Result<Progress> {
        self.packages.transfer_for(None)?.snapshot()
    }
    fn progress_for(&self, version: &str) -> Result<Progress> {
        self.packages.transfer_for(Some(version))?.snapshot()
    }
    fn cancel(&self) -> Result<Progress> {
        self.packages.transfer_for(None)?.cancel()
    }
    fn requires_delete_phrase(&self) -> bool {
        true
    }

    fn uninstall(&self, version: &str) -> Result<()> {
        match self.remove(version, None)? {
            Some(warning) => Err(Error::new("cleanup", warning)),
            None => Ok(()),
        }
    }

    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let identity = identity
            .ok_or_else(|| Error::new("ownership", "Refresh the release before removal"))?;
        self.remove(version, Some(identity))
    }
}

impl Drop for ElasticsearchModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
