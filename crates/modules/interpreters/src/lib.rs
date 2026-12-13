//! Per-runtime discovery and project bindings for the shared language project runner.
#![cfg(target_os = "macos")]
mod discovery;
mod toolchain;
mod zig_release;

use flyenv_core::{
    language_projects::{
        LanguageProject, LanguageProjects, ProjectEditor, ProjectEntitlement, ProjectRuntime,
    },
    version_preferences,
};
use flyenv_module_api::{
    module::{
        ConfigProvider, InstallationProvider, LogProvider, ModuleManifest, ModuleOperation,
        SoftwareModule,
    },
    package_catalog::{BrewLookup, CatalogSpec, PortQuery},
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
    Ruby,
    Perl,
    Erlang,
    Zig,
}
impl Runtime {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Ruby => "ruby",
            Self::Perl => "perl",
            Self::Erlang => "erlang",
            Self::Zig => "zig",
        }
    }
}
pub mod ruby {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "ruby",
        capabilities: &[
            "installations",
            "packageCatalog",
            "projectServices",
            "config",
            "logs",
            "terminal",
        ],
    };
}
pub mod zig {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "zig",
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
pub mod erlang {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "erlang",
        capabilities: &[
            "installations",
            "packageCatalog",
            "projectServices",
            "config",
            "logs",
            "terminal",
        ],
    };
}
pub mod perl {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "perl",
        capabilities: &[
            "installations",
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

pub struct InterpreterModule {
    runtime: Runtime,
    projects: LanguageProjects,
    archive: Option<toolchain::Toolchain<zig_release::Zig>>,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    scan_owner: Mutex<()>,
    verified: Mutex<BTreeMap<PathBuf, Installed>>,
    preferences_lock: Mutex<()>,
}
impl InterpreterModule {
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
        let archive = (runtime == Runtime::Zig).then(|| toolchain::Toolchain::new(&owner));
        let projects = LanguageProjects::with_entitlement(owner, entitlement);
        Ok(Self {
            runtime,
            projects,
            archive,
            cache,
            environment,
            scans: Default::default(),
            scan_owner: Default::default(),
            verified: Default::default(),
            preferences_lock: Default::default(),
        })
    }
}

impl VersionPreferencesProvider for InterpreterModule {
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

impl ProjectRuntime for InterpreterModule {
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
            self.discover_binding(bin)?;
        }
        if self.known(bin)?.0 != project.bin_version {
            return Err(Error::new(
                "selection",
                "The bound runtime version changed. Select the runtime again",
            ));
        }
        Ok(bin)
    }
    fn project_editor(&self) -> Option<ProjectEditor> {
        (self.runtime == Runtime::Ruby).then_some(ProjectEditor::RubyMine)
    }
    fn aliases(&self, _: &LanguageProject) -> &[&str] {
        match self.runtime {
            Runtime::Ruby => &["ruby"],
            Runtime::Perl => &["perl"],
            Runtime::Erlang => &["erl"],
            Runtime::Zig => &["zig"],
        }
    }
}

impl SoftwareModule for InterpreterModule {
    fn manifest(&self) -> ModuleManifest {
        match self.runtime {
            Runtime::Ruby => ruby::MANIFEST,
            Runtime::Perl => perl::MANIFEST,
            Runtime::Erlang => erlang::MANIFEST,
            Runtime::Zig => zig::MANIFEST,
        }
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn versions(&self) -> Option<&dyn flyenv_module_api::module::VersionProvider> {
        self.archive
            .as_ref()
            .map(|_| self as &dyn flyenv_module_api::module::VersionProvider)
    }
    fn package_catalog(&self) -> Option<CatalogSpec> {
        let (brew_lookup, category, port_description) = match self.runtime {
            Runtime::Ruby => (
                BrewLookup::Versioned,
                "lang ruby",
                "Powerful and clean object-oriented scripting language",
            ),
            Runtime::Zig => (BrewLookup::Versioned, "", "Zig programming language"),
            Runtime::Erlang => (BrewLookup::Versioned, "", "The Erlang Programming Language"),
            Runtime::Perl => (
                BrewLookup::Direct,
                "lang",
                "Practical Extraction and Report Language",
            ),
        };
        let package = self.runtime.id();
        Some(CatalogSpec {
            package,
            port_package: Some(PortQuery {
                category,
                dotted_version: self.runtime == Runtime::Perl,
                exact: self.runtime == Runtime::Zig,
                // Erlang/portinfo checks this same launcher for every OTP package.
                // Its emulator banner is an ERTS version, not the package version.
                installed: match self.runtime {
                    Runtime::Zig => Some(|_| Path::new("/opt/local/bin/zig").exists()),
                    Runtime::Erlang => {
                        Some(|_| Path::new("/opt/local/lib/erlang/bin/erl").exists())
                    }
                    _ => None,
                },
                ..package.into()
            }),
            brew_lookup,
            row_actions: true,
            official_brew: None,
            port_description,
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
        Some(&self.projects)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(&self.projects)
    }
    fn shutdown(&self) -> Result<()> {
        let stopped = self.projects.shutdown();
        if let Some(archive) = &self.archive {
            archive
                .packages
                .transfer
                .shutdown(std::time::Duration::from_secs(5))?;
        }
        stopped
    }
    fn owned_project_statuses(&self) -> Result<Vec<ServiceStatus>> {
        self.projects.owned_statuses()
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        self.projects.operations(self)
    }
}
