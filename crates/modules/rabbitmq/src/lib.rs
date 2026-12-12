//! Isolated RabbitMQ broker and its private Erlang node registry.
#![cfg(unix)]
mod discovery;
mod document;
mod launch;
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
    type_flag: "rabbitmq",
    capabilities: &[
        "installations",
        "packageCatalog",
        "service",
        "check",
        "config",
        "logs",
    ],
};
pub struct RabbitMQModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    epmd: Mutex<Option<launch::Registry>>,
    runtime: Mutex<Option<Arc<service::Plan>>>,
}

impl RabbitMQModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "rabbitmq")?;
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        for name in ["runtime", "home"] {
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
            epmd: Default::default(),
            runtime: Default::default(),
        })
    }
    fn installation(&self, bin: &Path) -> Result<discovery::Install> {
        let rows = lock(&self.verified)?;
        let install = rows
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified RabbitMQ installation"))?;
        install.recheck()?;
        Ok(install.clone())
    }
}
impl VersionPreferencesProvider for RabbitMQModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        version_preferences::save(&self.owner.path, value, |path| {
            Ok(lock(&self.verified)?.contains_key(path))
        })
    }
}
impl SoftwareModule for RabbitMQModule {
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
    fn package_catalog(&self) -> Option<flyenv_module_api::package_catalog::CatalogSpec> {
        Some(flyenv_module_api::package_catalog::CatalogSpec {
            package: "rabbitmq",
            port_package: Some("rabbitmq-server".into()),
            brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Direct,
            row_actions: false,
            official_brew: None,
            port_description: "The RabbitMQ AMQP Server",
            port_version: None,
            port_companions: None,
        })
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Empty {}
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Selection {
            bin: PathBuf,
        }
        vec![
            ModuleOperation::new("webUrl", |_: Empty| self.web_url()),
            ModuleOperation::new("documentTarget", |r: Selection| {
                let _guard = lock(&self.files)?;
                let install = self.installation(&r.bin)?;
                let d = self.documents(&install)?;
                let text = flyenv_core::files::read_config(&d.config, &self.owner.path)?.text;
                let broker = settings::Settings::parse(&text, &d, &install)
                    .is_ok_and(|s| d.log_dir.join(format!("{}.log", s.name)).is_file());
                let log = if broker {
                    d.target.broker_kind
                } else if d.err.is_file() {
                    d.target.error_kind
                } else {
                    d.target.out_kind
                };
                Ok(serde_json::json!({"kind":d.target.kind,"logKind":log}))
            }),
        ]
    }
    fn shutdown(&self) -> Result<()> {
        let _guard = lock(&self.operation)?;
        self.stop(flyenv_module_api::service::ServiceAction::Stop)
            .map(|_| ())
    }
}
impl Drop for RabbitMQModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
