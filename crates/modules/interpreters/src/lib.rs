//! Per-runtime discovery and project bindings for the shared language project runner.
#[cfg(target_os = "macos")]
mod discovery;
#[cfg(any(target_os = "macos", windows))]
mod dotnet_probe;
#[cfg(target_os = "macos")]
mod dotnet_release;
#[cfg(target_os = "macos")]
mod flutter_android;
#[cfg(target_os = "macos")]
mod flutter_archive;
#[cfg(target_os = "macos")]
mod flutter_commands;
#[cfg(any(target_os = "macos", windows))]
mod flutter_files;
#[cfg(target_os = "macos")]
mod flutter_probe;
#[cfg(any(target_os = "macos", windows))]
mod flutter_project;
#[cfg(any(target_os = "macos", windows))]
mod flutter_pub;
#[cfg(target_os = "macos")]
mod flutter_release;
#[cfg(any(target_os = "macos", windows))]
mod flutter_version;
#[cfg(any(target_os = "macos", windows))]
mod roadrunner_probe;
#[cfg(any(target_os = "macos", windows))]
mod roadrunner_project;
#[cfg(target_os = "macos")]
mod roadrunner_release;
#[cfg(target_os = "macos")]
mod roadrunner_service;
#[cfg(target_os = "macos")]
mod rust_release;
#[cfg(target_os = "macos")]
mod rust_roots;
#[cfg(target_os = "macos")]
mod rustup;
#[cfg(target_os = "macos")]
mod rustup_actions;
#[cfg(any(target_os = "macos", windows))]
mod swoole_probe;
#[cfg(any(target_os = "macos", windows))]
mod swoole_project;
#[cfg(target_os = "macos")]
mod swoole_release;
#[cfg(target_os = "macos")]
mod toolchain;
#[cfg(target_os = "macos")]
mod zig_release;

#[cfg(target_os = "macos")]
use flyenv_core::{
    language_projects::{
        LanguageProject, LanguageProjects, ProjectEditor, ProjectEntitlement, ProjectRuntime,
    },
    version_preferences,
};
#[cfg(target_os = "macos")]
use flyenv_module_api::{
    module::{
        ConfigProvider, InstallationProvider, LogProvider, ModuleManifest, ModuleOperation,
        SoftwareModule,
    },
    package_catalog::{BrewLookup, CatalogSpec, PackageSource, PortQuery},
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::ServiceStatus,
};
#[cfg(target_os = "macos")]
use flyenv_platform::{
    discovery_env::DiscoveryEnvironment,
    scan::ScanControl,
    version_cache::{Fingerprint, VersionCache},
};
#[cfg(target_os = "macos")]
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
#[cfg(target_os = "macos")]
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg(target_os = "macos")]
pub enum Runtime {
    Ruby,
    Perl,
    Erlang,
    Flutter,
    RoadRunner,
    SwooleCli,
    Zig,
    DotNet,
    Rust,
}
#[cfg(target_os = "macos")]
impl Runtime {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Ruby => "ruby",
            Self::Perl => "perl",
            Self::Flutter => "flutter",
            Self::Erlang => "erlang",
            Self::RoadRunner => "roadrunner",
            Self::SwooleCli => "swoole-cli",
            Self::Zig => "zig",
            Self::DotNet => "dotnet",
            Self::Rust => "rust",
        }
    }
}
#[cfg(target_os = "macos")]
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
#[cfg(target_os = "macos")]
pub mod flutter {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "flutter",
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
#[cfg(target_os = "macos")]
pub mod roadrunner {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "roadrunner",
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
#[cfg(target_os = "macos")]
pub mod swoole_cli {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "swoole-cli",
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
#[cfg(target_os = "macos")]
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
#[cfg(target_os = "macos")]
pub mod dotnet {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "dotnet",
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
#[cfg(target_os = "macos")]
pub mod rust {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "rust",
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
#[cfg(target_os = "macos")]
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
#[cfg(target_os = "macos")]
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

#[cfg(target_os = "macos")]
struct Installed {
    version: String,
    dir: PathBuf,
    identity: Fingerprint,
    flutter_metadata: Option<Vec<Option<Fingerprint>>>,
}

#[cfg(target_os = "macos")]
pub struct InterpreterModule {
    runtime: Runtime,
    android: flutter_android::Android,
    standalone: roadrunner_service::Services,
    flutter_action: Mutex<()>,
    projects: Arc<LanguageProjects>,
    archive: Option<Box<dyn toolchain::Archive>>,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, Installed>>,
    preferences_lock: Mutex<()>,
    rustup_catalog: rustup::Catalog,
    rustup_actions: Option<rustup_actions::Actions>,
}
#[cfg(target_os = "macos")]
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
        let mut projects = LanguageProjects::with_entitlement(
            ManagedDirectory {
                path: owner.path.clone(),
                lease: Arc::clone(&owner.lease),
            },
            entitlement,
        )
        .with_runtime_defaults();
        if runtime == Runtime::SwooleCli {
            swoole_release::recover(&owner)?;
            projects = projects
                .with_row_preparation(swoole_project::prepare)
                .with_quick_environment();
        }
        if runtime == Runtime::RoadRunner {
            projects = projects
                .with_row_preparation(roadrunner_project::prepare)
                .with_quick_environment();
        }
        let projects = Arc::new(projects);
        let archive = match runtime {
            Runtime::Flutter => Some(toolchain::create::<flutter_release::Flutter>(
                owner, &projects,
            )),
            Runtime::RoadRunner => Some(toolchain::create::<roadrunner_release::RoadRunner>(
                owner, &projects,
            )),
            Runtime::SwooleCli => Some(toolchain::create::<swoole_release::SwooleCli>(
                owner, &projects,
            )),
            Runtime::Zig => Some(toolchain::create::<zig_release::Zig>(owner, &projects)),
            Runtime::DotNet => Some(toolchain::create::<dotnet_release::DotNet>(
                owner, &projects,
            )),
            Runtime::Rust => Some(toolchain::create::<rust_release::RustRelease>(
                owner, &projects,
            )),
            _ => None,
        };
        Ok(Self {
            runtime,
            android: if runtime == Runtime::Flutter {
                flutter_android::Android::new(root)
            } else {
                Default::default()
            },
            flutter_action: Default::default(),
            standalone: Default::default(),
            projects,
            archive,
            cache,
            environment,
            scans: Default::default(),
            verified: Default::default(),
            preferences_lock: Default::default(),
            rustup_catalog: Default::default(),
            rustup_actions: None,
        })
    }
}

#[cfg(target_os = "macos")]
impl InterpreterModule {
    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        version_preferences::runtime(self.projects.root()).with_entries(
            &self.verified,
            |_, row| (&row.version, &row.dir),
            |a, b| a == b,
        )
    }
}

#[cfg(target_os = "macos")]
impl VersionPreferencesProvider for InterpreterModule {
    fn versioned_notes(&self) -> bool {
        cfg!(target_os = "macos")
    }
    fn get_preferences(&self) -> Result<VersionPreferences> {
        self.desktop_preferences().read()
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _guard = lock(&self.preferences_lock)?;
        self.desktop_preferences()
            .save(value, |bin| self.known(bin))
    }
}

#[cfg(target_os = "macos")]
impl InterpreterModule {
    pub fn with_rustup_terminals(
        mut self,
        terminals: Arc<flyenv_terminal::TerminalManager>,
    ) -> Self {
        if self.runtime == Runtime::Rust {
            self.rustup_actions = Some(rustup_actions::Actions::new(terminals));
        }
        self
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg(target_os = "macos")]
struct EmptyRequest {}

#[cfg(target_os = "macos")]
impl ProjectRuntime for InterpreterModule {
    fn interactive_sudo(&self) -> bool {
        true
    }
    fn interactive_sudo_in_groups(&self) -> bool {
        true
    }
    fn interactive_sudo_on_edit(&self) -> bool {
        true
    }
    fn project_pid_file(&self) -> bool {
        !matches!(self.runtime, Runtime::RoadRunner | Runtime::SwooleCli)
    }
    fn primary_port_only(&self) -> bool {
        matches!(self.runtime, Runtime::RoadRunner | Runtime::SwooleCli)
    }
    fn restart_on_full_edit(&self) -> bool {
        true
    }
    fn known(&self, bin: &Path) -> Result<(String, PathBuf)> {
        if let Some(actions) = &self.rustup_actions {
            actions.guard_binding(bin)?;
        }
        let rows = lock(&self.verified)?;
        let row = rows
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified runtime"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&row.identity)
            || row.flutter_metadata.as_ref().is_some_and(|expected| {
                flutter_probe::metadata(bin).as_ref().ok() != Some(expected)
            })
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
    fn save_project_config(
        &self,
        row: &LanguageProject,
        full_edit: bool,
        revision: Option<&str>,
    ) -> Result<()> {
        if self.runtime == Runtime::RoadRunner {
            let item = serde_json::to_value(row).map_err(|e| Error::new("projects", e))?;
            roadrunner_project::save(&self.projects, &item, full_edit, revision)?;
        }
        Ok(())
    }
    fn project_defaults(&self, bin: &Path, vars: &mut BTreeMap<String, String>) -> Result<()> {
        if self.runtime == Runtime::SwooleCli {
            swoole_project::defaults(bin, vars)?;
        }
        Ok(())
    }
    fn project_editor(&self) -> Option<ProjectEditor> {
        match self.runtime {
            Runtime::Ruby => Some(ProjectEditor::RubyMine),
            Runtime::Rust => Some(ProjectEditor::RustRover),
            _ => None,
        }
    }
    fn aliases(&self, _: &LanguageProject) -> &[&str] {
        match self.runtime {
            // A private alias always execs the verified launcher. Resolve the SDK's
            // separate dart executable through the bin directory already on PATH.
            Runtime::Flutter => &["flutter"],
            Runtime::Ruby => &["ruby"],
            Runtime::Perl => &["perl"],
            Runtime::Erlang => &["erl"],
            Runtime::RoadRunner => &["rr"],
            Runtime::SwooleCli => &["swoole-cli"],
            Runtime::Zig => &["zig"],
            Runtime::DotNet => &["dotnet"],
            Runtime::Rust => &["rustc"],
        }
    }
}

#[cfg(target_os = "macos")]
impl SoftwareModule for InterpreterModule {
    fn mcp_service(&self) -> Option<&dyn flyenv_module_api::module::ServiceProvider> {
        (self.runtime == Runtime::RoadRunner).then_some(self)
    }
    fn managed_files(
        &self,
        version: Option<&str>,
        bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        match self.runtime {
            Runtime::RoadRunner => {
                let root = self.projects.root();
                if !logs {
                    return Ok(vec![
                        (".rr.yaml".into(), root.join(".rr.yaml")),
                        (".rr.yaml.default".into(), root.join(".rr.yaml.default")),
                    ]);
                }
                let Some(version) = version.filter(|v| !v.is_empty()) else {
                    return Ok(Vec::new());
                };
                if version.contains(['/', '\\']) || version.chars().any(char::is_control) {
                    return Err(Error::new("argument", "Invalid RoadRunner version"));
                }
                let version = version.trim().replace(' ', "");
                Ok(["start-out", "start-error"]
                    .into_iter()
                    .map(|label| {
                        (
                            label.into(),
                            root.join(format!("roadrunner-{version}-{label}.log")),
                        )
                    })
                    .collect())
            }
            Runtime::SwooleCli => {
                let Some(bin) = bin else {
                    return Ok(Vec::new());
                };
                let (_, root) = self.known(bin)?;
                Ok(if logs {
                    vec![
                        ("php-fpm.error.log".into(), root.join("log/php-fpm.log")),
                        ("php-fpm.slow.log".into(), root.join("log/www.log.slow")),
                    ]
                } else {
                    vec![
                        ("php.ini".into(), root.join("php.ini")),
                        ("php-fpm.conf".into(), root.join("php-fpm.conf")),
                    ]
                })
            }
            _ => Ok(Vec::new()),
        }
    }

    fn manifest(&self) -> ModuleManifest {
        match self.runtime {
            Runtime::Flutter => flutter::MANIFEST,
            Runtime::Ruby => ruby::MANIFEST,
            Runtime::Perl => perl::MANIFEST,
            Runtime::Erlang => erlang::MANIFEST,
            Runtime::RoadRunner => roadrunner::MANIFEST,
            Runtime::SwooleCli => swoole_cli::MANIFEST,
            Runtime::Zig => zig::MANIFEST,
            Runtime::DotNet => dotnet::MANIFEST,
            Runtime::Rust => rust::MANIFEST,
        }
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn versions(&self) -> Option<&dyn flyenv_module_api::module::VersionProvider> {
        self.archive
            .as_ref()
            .map(|source| source.as_ref() as &dyn flyenv_module_api::module::VersionProvider)
    }
    fn empty_package_catalog(&self, source: PackageSource) -> bool {
        self.runtime == Runtime::DotNet && source == PackageSource::Port
    }
    fn package_catalog(&self) -> Option<CatalogSpec> {
        let (brew_lookup, category, port_description) = match self.runtime {
            Runtime::Ruby => (
                BrewLookup::Versioned,
                "lang ruby",
                "Powerful and clean object-oriented scripting language",
            ),
            Runtime::SwooleCli | Runtime::RoadRunner | Runtime::Flutter => return None,
            Runtime::Zig => (BrewLookup::Versioned, "", "Zig programming language"),
            Runtime::DotNet => (BrewLookup::ExactSearch, "", ""),
            Runtime::Rust => (BrewLookup::Direct, "", ""),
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
            port_package: (!port_description.is_empty()).then_some(PortQuery {
                category,
                dotted_version: self.runtime == Runtime::Perl,
                exact: self.runtime == Runtime::Zig,
                // Erlang/portinfo checks this same launcher for every OTP package.
                // Its emulator banner is an ERTS version, not the package version.
                installed: match self.runtime {
                    Runtime::Perl => Some(|name| Path::new("/opt/local/bin").join(name).exists()),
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
        Some(self.projects.as_ref())
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self.projects.as_ref())
    }
    fn shutdown(&self) -> Result<()> {
        let stopped = self.projects.shutdown().and(self.standalone.shutdown());
        if let Some(archive) = &self.archive {
            archive.shutdown()?;
        }
        stopped
    }
    fn owned_project_statuses(&self) -> Result<Vec<ServiceStatus>> {
        self.projects.owned_statuses()
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        use flutter_project::ProjectCommands;
        let mut operations = self.projects.operations(self);
        if self.runtime == Runtime::Flutter {
            operations.extend([
                ModuleOperation::new("readProjectConfig", |args| self.read_flutter(args)),
                ModuleOperation::new("applyProjectConfig", |args| self.apply_flutter(args)),
                ModuleOperation::new("createFlutterProject", |args| self.create_flutter(args)),
                ModuleOperation::new("pubDevSearch", flutter_pub::search),
                ModuleOperation::new("pubPackageVersions", flutter_pub::versions),
                ModuleOperation::new("doctor", |_: EmptyRequest| self.doctor()),
                ModuleOperation::new("advancedAction", |args| self.advanced_action(args)),
                ModuleOperation::new("quickAction", |args| self.quick_action(args)),
                ModuleOperation::new("openDirectory", |args| self.open_flutter_directory(args)),
                ModuleOperation::new("androidReadiness", |_: EmptyRequest| {
                    self.android.readiness()
                }),
                ModuleOperation::new("androidDevices", |_: EmptyRequest| self.android.devices()),
                ModuleOperation::new("androidDeviceAction", |args| {
                    self.android.device_action(args)
                }),
                ModuleOperation::new("androidAutoFix", |args| self.android.fix(args)),
            ]);
            operations.push(ModuleOperation::new("sdkInfo", |_: EmptyRequest| {
                self.flutter_sdk_info()
            }));
        }
        if self.runtime == Runtime::RoadRunner {
            operations.push(ModuleOperation::new("inspectProject", |query| {
                roadrunner_project::inspect(&self.projects, query)
            }));
            operations.push(ModuleOperation::new("createConfig", |query| {
                roadrunner_project::create(&self.projects, query)
            }));
        }
        if self.runtime == Runtime::SwooleCli {
            operations.push(ModuleOperation::new(
                "inspectProject",
                swoole_project::inspect,
            ));
        }
        if self.runtime == Runtime::Rust {
            operations.push(ModuleOperation::new("rustupCatalog", |_: EmptyRequest| {
                self.rustup_catalog.read(&self.cache)
            }));
            operations.push(ModuleOperation::new(
                "rustupReveal",
                |request: rustup::Reveal| self.rustup_catalog.reveal(request),
            ));
            operations.push(ModuleOperation::new(
                "rustupOpen",
                |request: rustup_actions::Request| {
                    self.rustup_actions
                        .as_ref()
                        .ok_or_else(|| Error::new("terminal", "Rustup terminal is unavailable"))?
                        .open(self, request)
                },
            ));
        }
        operations
    }
}

#[test]
#[cfg(target_os = "macos")]
fn managed_files_roadrunner_and_swoole_only_use_bound_paths() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let create = |runtime| {
        InterpreterModule::new(
            runtime,
            &root,
            Arc::new(VersionCache::new(root.clone())),
            Arc::default(),
            Arc::new(|| Ok(false)),
        )
    };
    let rr = create(Runtime::RoadRunner)?;
    let files = rr.managed_files(None, None, false)?;
    assert_eq!(files[0].1, root.join("roadrunner/.rr.yaml"));
    assert_eq!(files[1].1, root.join("roadrunner/.rr.yaml.default"));
    assert!(files.iter().all(|(_, p)| !p.exists()));
    assert!(rr.managed_files(None, None, true)?.is_empty());
    assert!(rr.managed_files(Some("../../other"), None, true).is_err());
    let logs = rr.managed_files(Some(" 2.1 rc1 "), None, true)?;
    assert_eq!(
        logs[1].1,
        root.join("roadrunner/roadrunner-2.1rc1-start-error.log")
    );
    let swoole = create(Runtime::SwooleCli)?;
    assert!(swoole.managed_files(None, None, false)?.is_empty());
    let bin = root.join("swoole-cli-bin");
    std::fs::write(&bin, "fixture")?;
    assert!(swoole.managed_files(None, Some(&bin), true).is_err());
    lock(&swoole.verified)?.insert(
        bin.clone(),
        Installed {
            version: "6".into(),
            dir: root.clone(),
            identity: Fingerprint::read(&bin)?,
            flutter_metadata: None,
        },
    );
    assert_eq!(
        swoole.managed_files(None, Some(&bin), false)?[1].1,
        root.join("php-fpm.conf")
    );
    assert_eq!(
        swoole.managed_files(None, Some(&bin), true)?[1].1,
        root.join("log/www.log.slow")
    );
    assert!(!root.join("log").exists());
    Ok(())
}

#[cfg(any(windows, all(test, target_os = "macos")))]
pub mod windows;
