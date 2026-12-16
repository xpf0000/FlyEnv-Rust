//! Private foreground Memcached service and its real verbose logs.
#![cfg(unix)]
mod discovery;
mod document;
mod options;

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
    type_flag: "memcached",
    capabilities: &["installations", "service", "check", "config", "logs"],
};
pub struct MemcachedModule {
    owner: ManagedDirectory,
    environment: Arc<DiscoveryEnvironment>,
    cache: Arc<VersionCache>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
    files: Mutex<()>,
    service: Mutex<flyenv_core::service::OwnedService>,
    operation: Mutex<()>,
    active_port: Mutex<Option<u16>>,
    runtime: tempfile::TempDir,
}
impl MemcachedModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "memcached")?;
        owner.mark_initialized()?;
        use std::os::unix::fs::PermissionsExt;
        let sockets = tempfile::Builder::new()
            .prefix("flyenv-memcached-")
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir_in("/tmp")?;
        Ok(Self {
            owner,
            cache,
            environment,
            runtime: sockets,
            scans: Default::default(),
            verified: Default::default(),
            files: Default::default(),
            service: Default::default(),
            operation: Default::default(),
            active_port: Default::default(),
        })
    }
}
impl VersionPreferencesProvider for MemcachedModule {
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
impl SoftwareModule for MemcachedModule {
    fn managed_files(
        &self,
        _version: Option<&str>,
        _bin: Option<&Path>,
        _logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        // FlyEnv exposes neither the private launch options nor its captured streams here.
        Ok(Vec::new())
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
        struct Selected {
            bin: Option<PathBuf>,
        }
        vec![ModuleOperation::new("documentTarget", |r: Selected| {
            let _guard = lock(&self.files)?;
            let bin = match r.bin {
                Some(bin) => bin,
                None => PathBuf::from(self.get_preferences()?.selected),
            };
            self.document_target(&bin)
        })]
    }
    fn shutdown(&self) -> Result<()> {
        let _op = lock(&self.operation)?;
        self.stop(flyenv_module_api::service::ServiceAction::Stop)
            .map(|_| ())
    }
}
impl Drop for MemcachedModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

#[test]
fn managed_files_memcached_are_read_only() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let home = temp.path().canonicalize()?;
    let module = MemcachedModule::new(
        &home,
        Arc::new(VersionCache::new(home.join("versions"))),
        Default::default(),
    )?;
    let root = &module.owner.path;
    let bin = root.join("memcached");
    for logs in [false, true] {
        assert!(
            module
                .managed_files(Some("1.6.0"), Some(&bin), logs)?
                .is_empty()
        );
    }
    Ok(())
}
