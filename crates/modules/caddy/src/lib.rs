//! A shared Caddyfile and one foreground Caddy owned by the application.
#![cfg(unix)]

mod archive;
mod discovery;
mod document;
pub mod frankenphp;
mod journal;
mod output;
#[cfg(target_os = "macos")]
mod packages;
#[cfg(target_os = "macos")]
mod releases;
mod runtime;
mod service;
mod tls;

#[cfg(target_os = "macos")]
use flyenv_core::download::{
    Progress,
    managed_zip::{Packages, Publisher},
};
use flyenv_core::{service::OwnedService, version_preferences};
#[cfg(target_os = "macos")]
use flyenv_module_api::{
    download::ReleaseInfo,
    module::VersionProvider,
    service::{Phase, ServiceAction},
};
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
#[cfg(target_os = "macos")]
use flyenv_shared::Error;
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
        "versions",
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

pub type SiteSource = Arc<
    dyn Fn(&Path, &std::collections::BTreeSet<String>) -> Result<SiteConfiguration> + Send + Sync,
>;

pub type FirstSiteCheck = Arc<dyn Fn(&str) -> Result<bool> + Send + Sync>;

pub struct CaddyModule {
    first_site: Option<FirstSiteCheck>,
    #[cfg(target_os = "macos")]
    packages: Packages<releases::CaddyRelease>,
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
    pub fn with_first_site_check(mut self, check: FirstSiteCheck) -> Self {
        self.first_site = Some(check);
        self
    }
    pub fn with_sites(mut self, source: SiteSource) -> Self {
        self.sites = Some(source);
        self
    }

    fn registered_sites(&self, imported: bool) -> Result<SiteConfiguration> {
        let Some(source) = &self.sites else {
            return Ok(SiteConfiguration::default());
        };
        // FlyEnv retains a site's existing <id>.conf. Let the wildcard load it
        // once, without also synthesizing routes or claiming its listeners.
        let mut existing = std::collections::BTreeSet::new();
        if imported {
            let dir = self.vhosts()?;
            if dir.try_exists()? {
                if dir.canonicalize()? != dir {
                    return Err(Error::new("ownership", "Linked Caddy vhost directory"));
                }
                for entry in std::fs::read_dir(dir)? {
                    let entry = entry?;
                    if let Some(id) = entry
                        .file_name()
                        .to_str()
                        .and_then(|s| s.strip_suffix(".conf"))
                    {
                        existing.insert(id.to_owned());
                    }
                }
            }
        }
        source(&self.owner.path.join("logs"), &existing)
    }

    fn for_engine(
        engine: Engine,
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, engine.manifest().type_flag)?;
        if engine == Engine::FrankenPhp {
            for directory in ["www", "storage", "home", "runtime"] {
                owner.create_subdirectory(Path::new(directory))?;
            }
            document::initialize_frankenphp(&owner.path)?;
        }
        owner.mark_initialized()?;
        Ok(Self {
            #[cfg(target_os = "macos")]
            packages: Default::default(),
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
            first_site: None,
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
    fn managed_files(
        &self,
        _version: Option<&str>,
        _bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let root = &self.owner.path;
        if !logs {
            let mut files = vec![("Caddyfile".into(), root.join("Caddyfile"))];
            if self.engine == Engine::FrankenPhp {
                files.push(("Caddyfile.default".into(), root.join("Caddyfile.default")));
            }
            return Ok(files);
        }
        let journal = self.engine.journal();
        if self.engine == Engine::Caddy {
            return Ok(vec![(journal.into(), self.private_log(journal)?)]);
        }
        frankenphp::existing_logs(self)
    }

    fn manifest(&self) -> ModuleManifest {
        self.engine.manifest()
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }
    #[cfg(target_os = "macos")]
    fn versions(&self) -> Option<&dyn VersionProvider> {
        (self.engine == Engine::Caddy && cfg!(target_os = "macos")).then_some(self)
    }
    fn package_catalog(&self) -> Option<CatalogSpec> {
        (self.engine == Engine::Caddy).then_some(CatalogSpec {
            package: "caddy",
            port_package: Some(flyenv_module_api::package_catalog::PortQuery {
                category: "www",
                .."caddy".into()
            }),
            brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Direct,
            row_actions: true,
            official_brew: None,
            port_description: "Fast, multi-platform web server with automatic HTTPS",
            port_version: Some(|name, timeout| {
                discovery::installed(Path::new("/opt/local/bin"), name, timeout)
            }),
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
    fn operations(&self) -> Vec<flyenv_module_api::module::ModuleOperation<'_>> {
        if self.engine != Engine::Caddy {
            return vec![];
        }
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Empty {}
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct SavedSite {
            revision: String,
        }
        use flyenv_module_api::module::ModuleOperation;
        vec![
            ModuleOperation::new("reloadChanged", |_: Empty| self.reload_changed()),
            ModuleOperation::new("firstSiteReady", |saved: SavedSite| {
                self.first_site
                    .as_ref()
                    .map_or(Ok(false), |check| check(&saved.revision))
            }),
        ]
    }
    fn shutdown(&self) -> Result<()> {
        #[cfg(target_os = "macos")]
        let transfer = self
            .packages
            .transfer
            .shutdown(std::time::Duration::from_secs(5));
        #[cfg(not(target_os = "macos"))]
        let transfer = Ok(());
        let _guard = lock(&self.operation)?;
        self.stop(flyenv_module_api::service::ServiceAction::Stop)
            .and(transfer)
    }
}

impl Drop for CaddyModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

#[test]
fn managed_files_caddy_and_frankenphp_have_distinct_log_rules() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let cache = Arc::new(VersionCache::new(root.clone()));
    let caddy = CaddyModule::new(&root, cache.clone(), Arc::default())?;
    assert_eq!(caddy.managed_files(None, None, false)?.len(), 1);
    let journal = root.join("caddy/caddy.log");
    assert_eq!(
        caddy.managed_files(None, None, true)?,
        [("caddy.log".into(), journal.clone())]
    );
    assert!(!journal.exists());
    let php = frankenphp::new(&root, cache, Arc::default())?;
    assert_eq!(php.managed_files(None, None, false)?.len(), 2);
    assert!(php.managed_files(None, None, true)?.is_empty());
    let dir = &php.owner.path;
    for name in [
        "frankenphp.log",
        "frankenphp-1-start-out.log",
        "unrelated.log",
        "frankenphp-1.log.old",
    ] {
        std::fs::write(dir.join(name), "fixture")?;
    }
    std::os::unix::fs::symlink(dir.join("unrelated.log"), dir.join("frankenphp-link.log"))?;
    assert_eq!(
        php.managed_files(None, None, true)?,
        [
            ("frankenphp".into(), dir.join("frankenphp.log")),
            (
                "frankenphp-1-start-out".into(),
                dir.join("frankenphp-1-start-out.log")
            ),
        ]
    );
    Ok(())
}

#[cfg(test)]
#[test]
fn caddy_retired_ids_do_not_remove_a_reused_hostname() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let caddy = CaddyModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Arc::default(),
    )?;
    let logs = root.join("caddy/logs");
    std::fs::create_dir_all(&logs)?;
    for name in ["first.log", "second.log", "same.test.log"] {
        std::fs::write(logs.join(name), name)?;
    }
    let retired = ["first".to_owned()].into_iter().collect();
    caddy.remove_retired_site_logs(&retired)?;
    caddy.remove_retired_site_logs(&retired)?;
    assert!(!logs.join("first.log").exists());
    for name in ["second.log", "same.test.log"] {
        assert_eq!(std::fs::read_to_string(logs.join(name))?, name);
    }
    Ok(())
}
