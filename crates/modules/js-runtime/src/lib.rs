//! Per-runtime discovery and project bindings for the shared language project runner.
#![cfg(target_os = "macos")]
mod discovery;
mod releases;
mod static_packages;

use flyenv_core::{
    language_projects::{LanguageProject, LanguageProjects, ProjectEntitlement, ProjectRuntime},
    version_preferences,
};
use flyenv_module_api::{
    module::{
        ConfigProvider, InstallationProvider, LogProvider, ModuleManifest, ModuleOperation,
        SoftwareModule, VersionProvider,
    },
    package_catalog::CatalogSpec,
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::ServiceStatus,
};
use flyenv_platform::{
    discovery_env::DiscoveryEnvironment,
    scan::ScanControl,
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runtime {
    Bun,
    Deno,
}
impl Runtime {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Bun => "bun",
            Self::Deno => "deno",
        }
    }
}
pub mod bun {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "bun",
        capabilities: &[
            "installations",
            "versions",
            "projectServices",
            "config",
            "logs",
            "terminal",
        ],
    };
}
pub mod deno {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "deno",
        capabilities: &[
            "installations",
            "versions",
            "packageCatalog",
            "projectServices",
            "config",
            "logs",
            "terminal",
        ],
    };
}

struct Installed {
    version: String,
    dir: PathBuf,
    identity: Fingerprint,
}

pub struct JsRuntimeModule {
    runtime: Runtime,
    projects: Arc<LanguageProjects>,
    packages: static_packages::Packages,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, Installed>>,
    preferences_lock: Mutex<()>,
}
impl JsRuntimeModule {
    pub fn new(
        runtime: Runtime,
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
        entitlement: ProjectEntitlement,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, runtime.id())?;
        owner.create_subdirectory(Path::new("probe-home"))?;
        owner.mark_initialized()?;
        let packages = static_packages::Packages::new(runtime, &owner);
        let projects = Arc::new(LanguageProjects::with_entitlement(owner, entitlement));
        Ok(Self {
            runtime,
            packages: packages.with_projects(projects.clone()),
            projects,
            cache,
            environment,
            scans: Default::default(),
            verified: Default::default(),
            preferences_lock: Default::default(),
        })
    }
}

impl VersionPreferencesProvider for JsRuntimeModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(self.projects.root())
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _guard = lock(&self.preferences_lock)?;
        version_preferences::save(self.projects.root(), value, |bin| {
            self.known(bin).map(|_| true)
        })
    }
}

impl ProjectRuntime for JsRuntimeModule {
    fn known(&self, bin: &Path) -> Result<(String, PathBuf)> {
        let rows = lock(&self.verified)?;
        let row = rows
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified runtime"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&row.identity)
        {
            return Err(Error::new(
                "selection",
                "The runtime executable changed. Refresh installed versions",
            ));
        }
        Ok((row.version.clone(), row.dir.clone()))
    }
    fn verify<'a>(&self, project: &'a LanguageProject) -> Result<&'a Path> {
        let bin = Path::new(&project.bin_bin);
        if !lock(&self.verified)?.contains_key(bin) {
            self.scan(&self.get_preferences()?.dirs)?;
        }
        if self.known(bin)?.0 != project.bin_version {
            return Err(Error::new(
                "selection",
                "The bound runtime version changed. Select the runtime again",
            ));
        }
        Ok(bin)
    }
    fn aliases(&self, _: &LanguageProject) -> &[&str] {
        match self.runtime {
            Runtime::Bun => &["bun"],
            Runtime::Deno => &["deno"],
        }
    }
}

impl SoftwareModule for JsRuntimeModule {
    fn manifest(&self) -> ModuleManifest {
        match self.runtime {
            Runtime::Bun => bun::MANIFEST,
            Runtime::Deno => deno::MANIFEST,
        }
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(&self.packages)
    }
    fn package_catalog(&self) -> Option<CatalogSpec> {
        (self.runtime == Runtime::Deno).then_some(CatalogSpec {
            package: "deno",
            port_package: None,
            brew_lookup: flyenv_module_api::package_catalog::BrewLookup::ExactSearch,
            row_actions: true,
            official_brew: None,
            port_description: "",
            port_version: None,
            port_companions: None,
        })
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }
    fn picked_project_file(
        &self,
        project: &Path,
        kind: &str,
        path: &Path,
    ) -> Result<(PathBuf, String)> {
        self.projects.accept_picked_file(project, kind, path)
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self.projects.as_ref())
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self.projects.as_ref())
    }
    fn shutdown(&self) -> Result<()> {
        self.packages.shutdown().and(self.projects.shutdown())
    }
    fn owned_project_statuses(&self) -> Result<Vec<ServiceStatus>> {
        self.projects.owned_statuses()
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        self.projects.operations(self)
    }
}
