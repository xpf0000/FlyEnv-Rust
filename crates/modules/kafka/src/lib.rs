//! Native adapter for the installed official Kafka Server plugin.
#![cfg(target_os = "macos")]
mod bindings;
mod discovery;
mod topics;
use flyenv_module_api::service::Installation;
use flyenv_platform::{
    discovery_env::DiscoveryEnvironment, scan::ScanControl, version_cache::VersionCache,
};
use std::{
    collections::BTreeMap,
    sync::{Arc, atomic::AtomicBool},
};
#[derive(Clone, Copy)]
pub enum JavaQuery {
    Load,
    Refresh,
}
pub type JavaInstallations = Arc<dyn Fn(JavaQuery) -> Result<Vec<Installation>> + Send + Sync>;
mod document;
mod packages;
mod releases;
mod service;

use flyenv_core::{service::OwnedService, version_preferences};
use flyenv_module_api::{
    module::{
        ConfigProvider, InstallationProvider, LogProvider, ModuleManifest, ModuleOperation,
        ServiceProvider, SoftwareModule, VersionProvider,
    },
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{ServiceAction, ServiceStatus},
};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "kafka",
    capabilities: &["installations", "service", "config", "logs", "versions"],
};

pub struct KafkaModule {
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    java_installations: JavaInstallations,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
    bindings_ready: AtomicBool,
    owner: ManagedDirectory,
    root_identity: (u64, u64),
    packages: packages::Packages,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    log_alias: Mutex<Option<tempfile::TempDir>>,
    files: Mutex<()>,
}
fn identity(meta: &fs::Metadata) -> (u64, u64) {
    use std::os::unix::fs::MetadataExt;
    (meta.dev(), meta.ino())
}
impl KafkaModule {
    fn check_root(&self) -> Result<()> {
        let dir = &self.owner.path;
        if dir.canonicalize()? != *dir || identity(&dir.symlink_metadata()?) != self.root_identity {
            return Err(Error::new("ownership", "Kafka service directory changed"));
        }
        let current = flyenv_core::files::checked_private_file(&dir.join("instance.lock"), dir)?;
        if identity(&current.metadata()?) != identity(&self.owner.lease.metadata()?) {
            return Err(Error::new("ownership", "Kafka service lock changed"));
        }
        Ok(())
    }

    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
        java_installations: JavaInstallations,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, MANIFEST.type_flag)?;
        owner.mark_initialized()?;
        Ok(Self {
            cache,
            environment,
            java_installations,
            scans: Default::default(),
            verified: Default::default(),
            bindings_ready: Default::default(),
            root_identity: identity(&owner.path.metadata()?),
            owner,
            packages: Default::default(),
            operation: Default::default(),
            service: Default::default(),
            log_alias: Default::default(),
            files: Default::default(),
        })
    }
}
impl VersionPreferencesProvider for KafkaModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        self.check_root()?;
        version_preferences::read(&self.owner.path)
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        self.check_root()?;
        version_preferences::save(&self.owner.path, value, |bin| {
            self.verified_version(bin).map(|_| true)
        })
    }
}
impl SoftwareModule for KafkaModule {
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
    fn service(&self) -> Option<&dyn ServiceProvider> {
        Some(self)
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    fn managed_files(
        &self,
        _version: Option<&str>,
        _bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        self.documents(_version, _bin, logs)
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Empty {}
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Transfer {
            version: String,
        }
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Listing {
            refresh: Option<bool>,
        }
        let mut operations = vec![
            ModuleOperation::new("javaBindings", |a: Listing| {
                self.java_bindings(if a.refresh.unwrap_or_default() {
                    JavaQuery::Refresh
                } else {
                    JavaQuery::Load
                })
            }),
            ModuleOperation::new("setJavaBinding", |a: topics::Target| {
                self.select_java(&a.bin, &a.java_home)
            }),
            ModuleOperation::new("transfers", |_: Empty| self.transfer_progress()),
            ModuleOperation::new("cancelTransfer", |args: Transfer| {
                self.cancel_transfer(&args.version)
            }),
        ];
        operations.extend(self.topic_operations());
        operations
    }
    fn shutdown(&self) -> Result<()> {
        let downloads = self.packages.shutdown();
        let _guard = lock(&self.operation)?;
        self.stop(ServiceAction::Stop).and(downloads)
    }
}
impl Drop for KafkaModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
