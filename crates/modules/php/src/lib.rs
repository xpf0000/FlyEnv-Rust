//! Verified PHP-FPM installations and private foreground pools on Unix.
#![cfg(unix)]
mod discovery;
mod document;
mod fastcgi;
mod service;
use flyenv_core::version_preferences;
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
use flyenv_shared::{Result, lock, managed::ManagedDirectory};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "php",
    capabilities: &["installations", "service", "check", "config", "logs"],
};

pub struct PhpModule {
    owner: ManagedDirectory,
    environment: Arc<DiscoveryEnvironment>,
    cache: Arc<VersionCache>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
    files: Mutex<()>,
    instances: Mutex<BTreeMap<PathBuf, Arc<service::Instance>>>,
    // Keep AF_UNIX paths short even when the application data directory is deeply nested.
    sockets: tempfile::TempDir,
}
impl PhpModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "php")?;
        owner.mark_initialized()?;
        use std::os::unix::fs::PermissionsExt;
        let sockets = tempfile::Builder::new()
            .prefix("flyenv-fpm-")
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir_in("/tmp")?;
        Ok(Self {
            owner,
            cache,
            environment,
            sockets,
            scans: Default::default(),
            verified: Default::default(),
            files: Default::default(),
            instances: Default::default(),
        })
    }
}
impl VersionPreferencesProvider for PhpModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        version_preferences::save(&self.owner.path, value, |bin| {
            Ok(lock(&self.verified)?.contains_key(bin))
        })
    }
}
impl SoftwareModule for PhpModule {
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
    fn check_provider(&self) -> Option<&dyn CheckProvider> {
        Some(self)
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Empty {}
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Select {
            bin: Option<PathBuf>,
            document: Option<document::Document>,
        }
        vec![
            ModuleOperation::new("serviceStatuses", |_: Empty| self.statuses()),
            ModuleOperation::new("documentTarget", |req: Select| {
                let _files = lock(&self.files)?;
                let bin = match req.bin {
                    Some(bin) => bin,
                    None => PathBuf::from(self.get_preferences()?.selected),
                };
                Ok(self.paths(&bin)?.target(req.document.unwrap_or_default()))
            }),
        ]
    }
    fn shutdown(&self) -> Result<()> {
        self.stop_all()
    }
}
