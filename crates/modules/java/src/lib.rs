//! Installed Java toolchains and projects bound to an exact JVM.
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
use flyenv_platform::{
    command::command_output,
    discovery::{DiscoveryLayout, discover_with_layout},
    discovery_env::DiscoveryEnvironment,
    java::{jdk_home, probe, release_order, version},
    scan::{self, ScanControl},
    version_cache::VersionCache,
};
use flyenv_shared::{
    Error, Result, directory_batch::DirectoryBatch, lock, managed::ManagedDirectory,
};
use std::{
    collections::BTreeMap,
    env,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "java",
    capabilities: &["installations", "projectServices", "config", "logs"],
};

pub struct JavaModule {
    projects: LanguageProjects,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, (String, PathBuf)>>,
    preferences_lock: Mutex<()>,
}

impl JavaModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
        entitlement: ProjectEntitlement,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "java")?;
        owner.mark_initialized()?;
        Ok(Self {
            projects: LanguageProjects::with_entitlement(owner, entitlement),
            cache,
            environment,
            scans: Default::default(),
            verified: Default::default(),
            preferences_lock: Default::default(),
        })
    }
}

fn sdkman_jdks() -> Option<PathBuf> {
    env::var_os("SDKMAN_DIR")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".sdkman")))
        .map(|root| root.join("candidates/java"))
}

impl InstallationProvider for JavaModule {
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
        let permit = self.scans.start()?;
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
        let mut report = InstallationScan::default();
        for row in discover_with_layout(layout, None, dirs, &permit, &self.environment, batch)? {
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
                            "java/-version/2",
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

impl VersionPreferencesProvider for JavaModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(self.projects.root())
    }

    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _guard = lock(&self.preferences_lock)?;
        version_preferences::save(self.projects.root(), value, |bin| {
            Ok(lock(&self.verified)?.contains_key(bin))
        })
    }
}

impl ProjectRuntime for JavaModule {
    fn project_editor(&self) -> Option<flyenv_core::language_projects::ProjectEditor> {
        Some(flyenv_core::language_projects::ProjectEditor::IntelliJ)
    }

    fn known(&self, bin: &Path) -> Result<(String, PathBuf)> {
        lock(&self.verified)?
            .get(bin)
            .cloned()
            .ok_or_else(|| Error::new("selection", "Select a verified Java runtime"))
    }

    fn verify<'a>(&self, project: &'a LanguageProject) -> Result<&'a Path> {
        let bin = Path::new(&project.bin_bin);
        if !lock(&self.verified)?.contains_key(bin) {
            self.scan(&self.get_preferences()?.dirs)?;
        }
        let (known, home) = self.known(bin)?;
        if known != project.bin_version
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

    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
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
        self.projects.shutdown()
    }

    fn owned_project_statuses(&self) -> Result<Vec<flyenv_module_api::service::ServiceStatus>> {
        self.projects.owned_statuses()
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        self.projects.operations(self)
    }
}
