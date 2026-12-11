//! Installed MinIO engines with one owned service and versioned databases.
#![cfg(unix)]
mod discovery;
mod document;
use flyenv_core::service_output as output;
mod readiness;
mod service;
mod settings;
mod storage;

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
    type_flag: "minio",
    capabilities: &["installations", "service", "check", "config", "logs"],
};
pub struct MinioModule {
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

impl MinioModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "minio")?;
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        for name in ["runtime", "home", "data", "volumes"] {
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
            .ok_or_else(|| Error::new("selection", "Select a verified MinIO installation"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&install.identity)
        {
            return Err(Error::new(
                "selection",
                "The MinIO executable changed; refresh installed versions",
            ));
        }
        Ok(install.version.clone())
    }
}
impl VersionPreferencesProvider for MinioModule {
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
impl SoftwareModule for MinioModule {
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
    fn service_data_directory(&self, bin: &Path) -> Result<PathBuf> {
        Ok(self.storage(bin)?.path)
    }
    fn console_credential(&self, generation: u64, secret: bool) -> Result<String> {
        self.with_console(Some(generation), |_, settings| {
            if secret {
                settings.password.clone()
            } else {
                settings.user.clone()
            }
        })?
        .ok_or_else(|| Error::new("console", "The MinIO Console is not running"))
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
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Picked {
            bin: PathBuf,
            path: PathBuf,
        }
        vec![
            ModuleOperation::new("storage", |p: Selected| self.storage(&p.bin)),
            ModuleOperation::new("setStorage", |p: Picked| self.set_storage(&p.bin, &p.path)),
            ModuleOperation::new("consoleUrl", |_: Empty| self.web_url()),
        ]
    }
    fn shutdown(&self) -> Result<()> {
        let _guard = lock(&self.operation)?;
        self.stop(flyenv_module_api::service::ServiceAction::Stop)
            .map(|_| ())
    }
}
impl Drop for MinioModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
