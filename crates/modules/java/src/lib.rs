//! Installed Java toolchains and projects bound to an exact JVM.
#[cfg(unix)]
mod distributions;
#[cfg(unix)]
use distributions::Jdk;
#[cfg(unix)]
use flyenv_core::download::managed_zip::Packages;
use flyenv_core::{
    language_projects::{LanguageProject, LanguageProjects, ProjectEntitlement, ProjectRuntime},
    version_preferences,
};
use flyenv_module_api::{
    module::{
        ConfigProvider, InstallationProvider, LogProvider, ModuleManifest, ModuleOperation,
        SoftwareModule,
    },
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Installation, InstallationScan},
};
#[cfg(windows)]
use flyenv_platform::discovery::windows::installation_root as jdk_home;
#[cfg(not(windows))]
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_layout},
    java::jdk_home,
};
#[cfg(any(test, windows))]
mod windows;
#[cfg(not(target_os = "macos"))]
use flyenv_platform::java::probe;
#[cfg(not(any(target_os = "macos", windows)))]
use flyenv_platform::java::version;
use flyenv_platform::{
    command::command_output,
    discovery_env::DiscoveryEnvironment,
    java::release_order,
    scan::{self, ScanControl},
    version_cache::VersionCache,
};
use flyenv_shared::{
    Error, Result, directory_batch::DirectoryBatch, lock, managed::ManagedDirectory,
};
#[cfg(not(windows))]
use std::env;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};
#[cfg(windows)]
use windows::version;

#[cfg(target_os = "macos")]
fn probe(bin: &Path, home: &Path) -> std::process::Command {
    let mut command = flyenv_platform::java::probe(bin, home);
    if let Some(parent) = bin.parent() {
        command.current_dir(parent);
    }
    command
}

#[cfg(target_os = "macos")]
fn version(output: std::process::Output) -> Result<String> {
    flyenv_platform::java::version(scan::merge_version_streams(output))
}

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "java",
    capabilities: &[
        "installations",
        #[cfg(unix)]
        "versions",
        #[cfg(unix)]
        "packageCatalog",
        "projectServices",
        "config",
        "logs",
    ],
};

pub struct JavaModule {
    projects: LanguageProjects,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, (String, PathBuf)>>,
    preferences_lock: Mutex<()>,
    #[cfg(unix)]
    packages: Packages<Jdk>,
    #[cfg(unix)]
    operation: Mutex<()>,
}

impl JavaModule {
    #[cfg(windows)]
    pub fn with_windows_shell(
        mut self,
        install: Option<flyenv_core::language_projects::StartShell>,
    ) -> Self {
        self.projects.set_windows_shell(install);
        self
    }

    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
        entitlement: ProjectEntitlement,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "java")?;
        owner.mark_initialized()?;
        Ok(Self {
            projects: LanguageProjects::with_entitlement(owner, entitlement)
                .with_runtime_defaults(),
            cache,
            environment,
            scans: Default::default(),
            verified: Default::default(),
            preferences_lock: Default::default(),
            #[cfg(unix)]
            packages: Default::default(),
            #[cfg(unix)]
            operation: Default::default(),
        })
    }
}

#[cfg(not(windows))]
fn sdkman_jdks() -> Option<PathBuf> {
    env::var_os("SDKMAN_DIR")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".sdkman")))
        .map(|root| root.join("candidates/java"))
}

impl InstallationProvider for JavaModule {
    #[cfg(unix)]
    fn installation_revision(&self) -> u64 {
        self.packages
            .revision
            .load(std::sync::atomic::Ordering::Acquire)
    }

    fn scan(&self, dirs: &[PathBuf]) -> Result<Vec<Installation>> {
        scan::with_deadline(scan::deadline(), || {
            self.environment.generation();
            self.scan_in_batch(dirs, &Default::default())
        })
    }

    fn scan_in_batch(&self, dirs: &[PathBuf], batch: &DirectoryBatch) -> Result<Vec<Installation>> {
        self.scan_report_in_batch(dirs, batch)?.verified()
    }

    fn scan_report_in_batch(
        &self,
        dirs: &[PathBuf],
        batch: &DirectoryBatch,
    ) -> Result<InstallationScan> {
        self.scans.with_owner(|| self.discover(dirs, batch))
    }
}

impl JavaModule {
    fn discover_binding(&self, bin: &Path) -> Result<()> {
        self.scans.with_owner(|| {
            if !lock(&self.verified)?.contains_key(bin) {
                self.environment.generation();
                self.discover(&self.get_preferences()?.dirs, &Default::default())?
                    .verified()?;
            }
            Ok(())
        })
    }

    fn discover(&self, dirs: &[PathBuf], batch: &DirectoryBatch) -> Result<InstallationScan> {
        let permit = self.scans.start()?;
        #[cfg(unix)]
        let packages = self.projects.root().join("packages");
        #[cfg(windows)]
        let candidates = flyenv_platform::discovery::windows::installations(
            "java.exe",
            dirs,
            self.projects.installation_root()?,
            &permit,
            batch,
        )?;
        #[cfg(not(windows))]
        let candidates = {
            let sdkman = if cfg!(unix) { sdkman_jdks() } else { None };
            let mut roots = Vec::new();
            if let Some(sdkman) = sdkman.as_deref() {
                roots.push((sdkman, "SDKMAN"));
            }
            if cfg!(target_os = "macos") {
                roots.extend([
                    (Path::new("/Library/Java/JavaVirtualMachines"), "System"),
                    (
                        Path::new("/opt/local/Library/Java/JavaVirtualMachines"),
                        "MacPorts",
                    ),
                ]);
            }
            if cfg!(target_os = "linux") {
                roots.push((Path::new("/usr/lib/jvm"), "System"));
            }
            roots.push((packages.as_path(), "PoC"));
            let layout = DiscoveryLayout {
                name: "java",
                formula: "jdk",
                alternatives: if cfg!(unix) {
                    &[
                        "Contents/Home/bin/java",
                        "libexec/openjdk.jdk/Contents/Home/bin/java",
                        "libexec/bin/java",
                    ]
                } else {
                    &[]
                },
                system_roots: &roots,
            };
            discover_with_layout(layout, None, dirs, &permit, &self.environment, batch)?
        };
        let mut report = InstallationScan::default();
        for row in candidates {
            #[cfg(unix)]
            if (row.source == "PoC" || row.bin.starts_with(&packages))
                && !Packages::<Jdk>::owned_bin(&packages, &row.bin)
            {
                continue;
            }
            // macOS's /usr/bin/java is an installer stub, not a runtime.
            if cfg!(target_os = "macos") && row.bin == Path::new("/usr/bin/java") {
                continue;
            }
            let (home, release) =
                match jdk_home(&row.bin) {
                    Some(home) => (
                        home.to_owned(),
                        self.cache.version(
                            &row.bin,
                            if cfg!(windows) {
                                "java/windows/-version/1"
                            } else if cfg!(target_os = "macos") {
                                "java/-version/3"
                            } else {
                                "java/-version/2"
                            },
                            || permit.check(),
                            |v| release_order(v).is_some(),
                            |bin| {
                                version(permit.command_output(
                                    &mut probe(bin, home),
                                    Duration::from_secs(6),
                                )?)
                            },
                        ),
                    ),
                    None => (
                        row.install_dir,
                        Err(Error::new("java", "Invalid Java installation path")),
                    ),
                };
            report.record(
                Installation {
                    components: Default::default(),
                    install_dir: home,
                    bin: row.bin,
                    version: String::new(),
                    in_path: row.in_path,
                    in_environment: row.in_environment,
                    source: row.source.into(),
                    aliases: row.aliases,
                    paths: Default::default(),
                },
                release,
            );
        }
        report
            .items
            .sort_by_cached_key(|row| std::cmp::Reverse(release_order(&row.version)));
        let mut verified = lock(&self.verified)?;
        permit.check()?;
        *verified = report
            .items
            .iter()
            .map(|row| {
                (
                    row.bin.clone(),
                    (row.version.clone(), row.install_dir.clone()),
                )
            })
            .collect();
        Ok(report)
    }
}

impl JavaModule {
    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        version_preferences::runtime(self.projects.root()).with_entries(
            &self.verified,
            |_, row| (&row.0, &row.1),
            flyenv_platform::java::same_original_version,
        )
    }
}

impl VersionPreferencesProvider for JavaModule {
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

impl ProjectRuntime for JavaModule {
    #[cfg(target_os = "macos")]
    fn interactive_sudo(&self) -> bool {
        true
    }
    #[cfg(target_os = "macos")]
    fn interactive_sudo_in_groups(&self) -> bool {
        true
    }
    #[cfg(target_os = "macos")]
    fn interactive_sudo_on_edit(&self) -> bool {
        true
    }
    #[cfg(target_os = "macos")]
    fn project_pid_file(&self) -> bool {
        true
    }
    #[cfg(target_os = "macos")]
    fn restart_on_full_edit(&self) -> bool {
        true
    }
    fn project_editor(&self) -> Option<flyenv_core::language_projects::ProjectEditor> {
        Some(flyenv_core::language_projects::ProjectEditor::IntelliJ)
    }

    fn known(&self, bin: &Path) -> Result<(String, PathBuf)> {
        lock(&self.verified)?
            .get(bin)
            .cloned()
            .ok_or_else(|| Error::new("selection", "Select a verified Java runtime"))
    }

    fn same_version(&self, stored: &str, current: &str) -> bool {
        flyenv_platform::java::same_original_version(stored, current)
    }

    fn verify<'a>(&self, project: &'a LanguageProject) -> Result<&'a Path> {
        let bin = Path::new(&project.bin_bin);
        if !lock(&self.verified)?.contains_key(bin) {
            self.discover_binding(bin)?;
        }
        let (known, home) = self.known(bin)?;
        if !self.same_version(&project.bin_version, &known)
            || (known != project.bin_version && home != Path::new(&project.bin_path))
            || bin.canonicalize()? != bin
            || version(command_output(
                &mut probe(bin, &home),
                Duration::from_secs(6),
            )?)? != known
        {
            return Err(Error::new(
                "selection",
                "The bound Java runtime changed. Select its version again",
            ));
        }
        Ok(bin)
    }

    #[cfg(unix)]
    fn aliases(&self, _project: &LanguageProject) -> &[&str] {
        &["java"]
    }

    #[cfg(unix)]
    fn configure_environment(
        &self,
        bin: &Path,
        environment: &mut BTreeMap<std::ffi::OsString, std::ffi::OsString>,
    ) -> Result<()> {
        let (_, home) = self.known(bin)?;
        environment.insert("JAVA_HOME".into(), home.into_os_string());
        Ok(())
    }
}

impl SoftwareModule for JavaModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }

    #[cfg(unix)]
    fn versions(&self) -> Option<&dyn flyenv_module_api::module::VersionProvider> {
        Some(self)
    }

    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }

    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }

    #[cfg(unix)]
    fn package_catalog(&self) -> Option<flyenv_module_api::package_catalog::CatalogSpec> {
        use flyenv_module_api::package_catalog::{BrewLookup, CatalogSpec, PortQuery};
        Some(CatalogSpec {
            package: "jdk",
            brew_lookup: BrewLookup::VersionedFamilies(&["jdk", "openjdk"]),
            row_actions: true,
            official_brew: None,
            port_package: Some(PortQuery {
                family: Some((r"^((open)?)jdk([0-9.]*)$", |name| {
                    name.strip_prefix("open")
                        .unwrap_or(name)
                        .strip_prefix("jdk")
                        .is_some_and(|tail| {
                            tail.is_empty()
                                || tail.split('.').all(|part| {
                                    !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())
                                })
                        })
                })),
                description: Some(|text| {
                    text.contains("OpenJDK ") || text.contains("Oracle Java SE Development Kit ")
                }),
                installed: Some(|name| {
                    Path::new("/Library/Java/JavaVirtualMachines")
                        .join(name)
                        .join("Contents/Home/bin/java")
                        .exists()
                }),
                .."jdk".into()
            }),
            port_description: "OpenJDK ",
            port_version: None,
            port_companions: None,
        })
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
        #[cfg(unix)]
        self.packages.transfer.shutdown(Duration::from_secs(5))?;
        stopped
    }

    fn owned_project_statuses(&self) -> Result<Vec<flyenv_module_api::service::ServiceStatus>> {
        self.projects.owned_statuses()
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        self.projects.operations(self)
    }
}
