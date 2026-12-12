//! A shared Caddyfile and one foreground Caddy owned by the application.
#![cfg(unix)]

mod archive;
mod discovery;
mod document;
pub mod frankenphp;
mod journal;
mod output;
mod runtime;
mod service;
mod tls;

use flyenv_core::{service::OwnedService, version_preferences};
use flyenv_module_api::{
    module::{
        CheckProvider, ConfigProvider, InstallationProvider, LogProvider, ModuleManifest,
        ServiceProvider, SoftwareModule,
    },
    package_catalog::CatalogSpec,
    preferences::{VersionPreferences, VersionPreferencesProvider},
};
use flyenv_platform::{
    discovery_env::DiscoveryEnvironment,
    scan::ScanControl,
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::{Result, lock, managed::ManagedDirectory};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "caddy",
    capabilities: &[
        "installations",
        "packageCatalog",
        "service",
        "check",
        "config",
        "logs",
    ],
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Engine {
    Caddy,
    FrankenPhp,
}
impl Engine {
    fn manifest(self) -> ModuleManifest {
        match self {
            Self::Caddy => MANIFEST,
            Self::FrankenPhp => frankenphp::MANIFEST,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Caddy => "Caddy",
            Self::FrankenPhp => "FrankenPHP",
        }
    }
    fn journal(self) -> &'static str {
        match self {
            Self::Caddy => "caddy.log",
            Self::FrankenPhp => "frankenphp.log",
        }
    }
}
struct Verified {
    identity: Fingerprint,
    version: String,
}

pub struct SiteBinding {
    pub id: String,
    pub name: String,
    pub port: u16,
    pub https: bool,
}

#[derive(Default)]
pub struct SiteConfiguration {
    pub content: String,
    pub http_bindings: BTreeMap<String, (String, u16)>,
    pub tls: Vec<flyenv_module_api::sites::SiteTls>,
    pub warnings: Vec<String>,
}

pub type SiteSource = Arc<dyn Fn(&Path) -> Result<SiteConfiguration> + Send + Sync>;

pub struct CaddyModule {
    engine: Engine,
    owner: ManagedDirectory,
    environment: Arc<DiscoveryEnvironment>,
    cache: Arc<VersionCache>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, Verified>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    output: Mutex<Option<output::Output>>,
    runtime: Mutex<Option<runtime::Plan>>,
    sites: Option<SiteSource>,
}

impl CaddyModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        Self::for_engine(Engine::Caddy, root, cache, environment)
    }
    pub fn with_sites(mut self, source: SiteSource) -> Self {
        self.sites = Some(source);
        self
    }

    fn registered_sites(&self) -> Result<SiteConfiguration> {
        let Some(source) = &self.sites else {
            return Ok(SiteConfiguration::default());
        };
        source(&self.owner.path.join("logs"))
    }

    fn for_engine(
        engine: Engine,
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, engine.manifest().type_flag)?;
        for directory in ["www", "storage", "home", "runtime"] {
            owner.create_subdirectory(Path::new(directory))?;
        }
        document::initialize(&owner.path, engine)?;
        owner.mark_initialized()?;
        Ok(Self {
            engine,
            owner,
            environment,
            cache,
            scans: Default::default(),
            verified: Default::default(),
            files: Default::default(),
            operation: Default::default(),
            service: Default::default(),
            output: Default::default(),
            runtime: Default::default(),
            sites: None,
        })
    }
}

impl VersionPreferencesProvider for CaddyModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }

    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _guard = lock(&self.files)?;
        version_preferences::save(&self.owner.path, value, |path| {
            Ok(lock(&self.verified)?.contains_key(path))
        })
    }
}

impl SoftwareModule for CaddyModule {
    fn manifest(&self) -> ModuleManifest {
        self.engine.manifest()
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }
    fn package_catalog(&self) -> Option<CatalogSpec> {
        (self.engine == Engine::Caddy).then_some(CatalogSpec {
            package: "caddy",
            port_package: None,
            brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Direct,
            row_actions: true,
            official_brew: None,
            port_description: "Fast, multi-platform web server with automatic HTTPS",
            port_version: None,
            port_companions: None,
        })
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
    fn shutdown(&self) -> Result<()> {
        let _guard = lock(&self.operation)?;
        self.stop(flyenv_module_api::service::ServiceAction::Stop)
            .map(|_| ())
    }
}

impl Drop for CaddyModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
