//! Installed Node runtimes for projects and modules which require a Node executable.
#[cfg(any(target_os = "macos", windows, test))]
mod local;
#[cfg(unix)]
mod managers;
#[cfg(target_os = "macos")]
mod npmrc;
mod package;
#[cfg(target_os = "macos")]
mod probe;
mod scripts;
#[cfg(target_os = "macos")]
mod tools;
#[cfg(target_os = "macos")]
mod unpack;
#[cfg(target_os = "macos")]
mod versions;
#[cfg(any(windows, test))]
mod windows;
use flyenv_core::language_projects::{
    LanguageProject, LanguageProjects, ProjectEntitlement, ProjectRuntime,
};

use flyenv_core::version_preferences;
use flyenv_module_api::{
    module::{InstallationProvider, ModuleManifest, SoftwareModule},
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Installation, InstallationScan},
};
#[cfg(not(windows))]
use flyenv_platform::discovery::discover;
use flyenv_platform::{
    discovery::version_components,
    discovery_env::DiscoveryEnvironment,
    scan::{self, ScanControl},
    version_cache::VersionCache,
};
use flyenv_shared::{
    Error, Result, directory_batch::DirectoryBatch, lock, managed::ManagedDirectory,
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

#[cfg(unix)]
pub const SCAN_ENVIRONMENT: &[&str] = &["FNM_DIR", "NVM_DIR", "XDG_DATA_HOME"];
#[cfg(not(unix))]
pub const SCAN_ENVIRONMENT: &[&str] = &[];

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "node",
    capabilities: &[
        "installations",
        "versions",
        "projectServices",
        "config",
        "logs",
        "terminal",
    ],
};

pub struct NodeModule {
    #[cfg(target_os = "macos")]
    packages: versions::Packages,
    #[cfg(target_os = "macos")]
    tools: tools::Operations,
    #[cfg(target_os = "macos")]
    updates: package::updates::Updates,
    projects: LanguageProjects,
    #[cfg(target_os = "macos")]
    scaffolder: flyenv_core::language_projects::Scaffolder,
    scans: ScanControl,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    verified: Mutex<BTreeMap<PathBuf, (String, PathBuf)>>,
    preferences_lock: Mutex<()>,
    terminals: Arc<flyenv_terminal::TerminalManager>,
}

/// Resolve a dependent tool's explicit Node preference after its registry refresh.
pub fn confirmed_selection(
    before: &VersionPreferences,
    current: &VersionPreferences,
    items: &[Installation],
) -> Result<PathBuf> {
    if current.selected != before.selected || current.dirs != before.dirs {
        return Err(Error::new(
            "superseded",
            "Node selection or scan directories changed",
        ));
    }
    items
        .iter()
        .find(|row| row.bin == Path::new(&current.selected))
        .map(|row| row.bin.clone())
        .ok_or_else(|| Error::new("nodeSelection", "Select an available Node.js installation"))
}

impl NodeModule {
    #[cfg(windows)]
    pub fn with_windows_shell(
        mut self,
        install: Option<flyenv_core::language_projects::StartShell>,
    ) -> Self {
        self.projects.set_windows_shell(install);
        self
    }

    #[cfg(target_os = "macos")]
    pub fn with_scaffold_verifier(
        mut self,
        verify: flyenv_core::language_projects::VerifySelection,
    ) -> Self {
        self.scaffolder.verifier = Some(verify);
        self
    }

    pub fn with_discovery(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
        terminals: Arc<flyenv_terminal::TerminalManager>,
        entitlement: ProjectEntitlement,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "node")?;
        if !owner.initialized()? {
            owner.mark_initialized()?;
        }
        Ok(Self {
            #[cfg(target_os = "macos")]
            scaffolder: flyenv_core::language_projects::Scaffolder::new(
                MANIFEST.type_flag,
                include_str!("../../../../contracts/node-templates.json"),
                Arc::clone(&terminals),
            )
            .with_environment(|directory, vars| {
                let home = std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .filter(|p| p.is_absolute())
                    .ok_or_else(|| Error::new("path", "Missing home directory"))?;
                vars.insert(
                    "npm_config_prefix".into(),
                    directory.to_string_lossy().into_owned(),
                );
                vars.insert(
                    "npm_config_cache".into(),
                    home.join(".npm").to_string_lossy().into_owned(),
                );
                Ok(())
            }),
            #[cfg(target_os = "macos")]
            packages: versions::Packages::new(&owner)?,
            #[cfg(target_os = "macos")]
            tools: Default::default(),
            #[cfg(target_os = "macos")]
            updates: Default::default(),
            projects: LanguageProjects::with_entitlement(owner, entitlement)
                .with_runtime_defaults(),
            scans: Default::default(),
            cache,
            environment,
            verified: Default::default(),
            preferences_lock: Default::default(),
            terminals,
        })
    }
}

fn parse_version((success, output): (bool, String)) -> Result<String> {
    output
        .lines()
        .map(str::trim)
        .filter_map(|line| line.strip_prefix('v'))
        .filter_map(|release| release.split('-').next())
        .find(|version| success && version_components(version).is_some())
        .map(str::to_owned)
        .ok_or_else(|| Error::new("version", output))
}

impl InstallationProvider for NodeModule {
    #[cfg(target_os = "macos")]
    fn check_command_target(&self, bin: &Path) -> Result<()> {
        self.check_tool_runtime(bin)
    }

    #[cfg(target_os = "macos")]
    fn installation_revision(&self) -> u64 {
        self.packages
            .revision
            .load(std::sync::atomic::Ordering::Acquire)
    }
    fn scan(&self, directories: &[PathBuf]) -> Result<Vec<Installation>> {
        scan::with_deadline(scan::deadline(), || {
            self.environment.generation();
            self.scan_in_batch(directories, &Default::default())
        })
    }
    fn scan_in_batch(
        &self,
        directories: &[PathBuf],
        batch: &DirectoryBatch,
    ) -> Result<Vec<Installation>> {
        self.scan_report_in_batch(directories, batch)?.verified()
    }
    fn scan_report_in_batch(
        &self,
        directories: &[PathBuf],
        batch: &DirectoryBatch,
    ) -> Result<InstallationScan> {
        self.scans.with_owner(|| self.discover(directories, batch))
    }
}

impl NodeModule {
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

    fn discover(
        &self,
        directories: &[PathBuf],
        batch: &DirectoryBatch,
    ) -> Result<InstallationScan> {
        let permit = self.scans.start()?;
        #[cfg(unix)]
        let managers = managers::binaries(
            batch,
            &permit,
            #[cfg(target_os = "macos")]
            self.detected_fnm_root()?,
        )?;
        #[cfg(not(unix))]
        let managers = std::collections::BTreeMap::<PathBuf, &str>::new();
        let mut roots = directories.to_vec();
        #[cfg(target_os = "macos")]
        let packages = self.packages.binaries()?;
        #[cfg(target_os = "macos")]
        roots.extend(
            packages
                .iter()
                .filter_map(|bin| bin.parent().map(Path::to_owned)),
        );
        roots.extend(
            managers
                .keys()
                .filter_map(|bin| bin.parent().map(Path::to_owned)),
        );
        // Discover via the original manager link even if its target is named differently.
        let manager_sources: std::collections::BTreeMap<_, _> = managers
            .into_iter()
            .filter_map(|(path, source)| Some((path.canonicalize().ok()?, source)))
            .collect();
        let mut report = InstallationScan::default();
        #[cfg(windows)]
        let candidates = flyenv_platform::discovery::windows::installations(
            "node.exe",
            &roots,
            self.projects.installation_root()?,
            &permit,
            batch,
        )?;
        #[cfg(not(windows))]
        let candidates = discover(
            "node",
            "node",
            None,
            &roots,
            &permit,
            &self.environment,
            batch,
        )?;
        for item in candidates {
            permit.check()?;
            let version = self.cache.version(
                &item.bin,
                if cfg!(target_os = "macos") {
                    "node/-v/2"
                } else {
                    "node/-v/1"
                },
                || permit.check(),
                |s| version_components(s).is_some(),
                |path| {
                    #[cfg(windows)]
                    {
                        use flyenv_platform::discovery::windows::{probe, version_output};
                        let value = version_output(permit.command_output(
                            probe(path).arg("-v"),
                            std::time::Duration::from_secs(5),
                        )?);
                        parse_version((
                            value.status.success(),
                            String::from_utf8_lossy(&value.stdout).into_owned(),
                        ))
                    }
                    #[cfg(target_os = "macos")]
                    {
                        probe::installed_version(&permit, path)
                    }
                    #[cfg(not(any(target_os = "macos", windows)))]
                    parse_version(permit.version_output(path, "-v")?)
                },
            );
            let source = if item.source == "Custom" {
                manager_sources
                    .get(&item.bin)
                    .copied()
                    .unwrap_or(item.source)
            } else {
                item.source
            };
            #[cfg(target_os = "macos")]
            let source = if packages.contains(&item.bin) {
                "FlyEnv"
            } else {
                source
            };
            report.record(
                Installation {
                    components: Default::default(),
                    bin: item.bin,
                    source: source.to_owned(),
                    version: String::new(),
                    in_path: item.in_path,
                    in_environment: item.in_environment,
                    aliases: item.aliases,
                    install_dir: item.install_dir,
                    paths: Default::default(),
                },
                version,
            );
        }
        report
            .items
            .sort_by_key(|row| std::cmp::Reverse(version_components(&row.version)));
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

impl NodeModule {
    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        version_preferences::runtime(self.projects.root()).with_entries(
            &self.verified,
            |_, row| (&row.0, &row.1),
            |a, b| a == b,
        )
    }
}

impl VersionPreferencesProvider for NodeModule {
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

impl ProjectRuntime for NodeModule {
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
    #[cfg(target_os = "macos")]
    fn inherited_runtime(&self, path: Option<&std::ffi::OsStr>) -> Result<Option<PathBuf>> {
        let inherited = std::env::var_os("PATH");
        let Some(path) = path.or(inherited.as_deref()) else {
            return Ok(None);
        };
        let Some(bin) = std::env::split_paths(path)
            .filter(|dir| dir.is_absolute())
            .map(|dir| dir.join("node"))
            .find(|file| scripts::executable(file))
        else {
            return Ok(None);
        };
        let bin = bin.canonicalize()?;
        self.check_tool_runtime(&bin)?;
        Ok(Some(bin))
    }
    fn known(&self, bin: &Path) -> Result<(String, PathBuf)> {
        lock(&self.verified)?
            .get(bin)
            .cloned()
            .ok_or_else(|| Error::new("selection", "Select a verified Node runtime"))
    }
    fn verify<'a>(&self, project: &'a LanguageProject) -> Result<&'a Path> {
        let bin = Path::new(&project.bin_bin);
        #[cfg(target_os = "macos")]
        self.check_tool_runtime(bin)?;
        if !lock(&self.verified)?.contains_key(bin) {
            self.discover_binding(bin)?;
        }
        let version = lock(&self.verified)?.get(bin).map(|x| x.0.clone());
        if version.as_deref() != Some(&project.bin_version)
            || crate::parse_version(flyenv_platform::process::version_output(bin, "-v")?)?
                != project.bin_version
        {
            return Err(Error::new(
                "selection",
                "The bound Node runtime changed. Select its version again",
            ));
        }
        Ok(bin)
    }
}

impl SoftwareModule for NodeModule {
    #[cfg(target_os = "macos")]
    fn picked_creation_directory(&self, path: &Path) -> Result<PathBuf> {
        self.scaffolder.pick(self.projects.root(), path)
    }

    fn picked_project_file(
        &self,
        project: &Path,
        kind: &str,
        path: &Path,
    ) -> Result<(PathBuf, String)> {
        self.projects.accept_picked_file(project, kind, path)
    }
    fn config(&self) -> Option<&dyn flyenv_module_api::module::ConfigProvider> {
        #[cfg(target_os = "macos")]
        let provider = self;
        #[cfg(not(target_os = "macos"))]
        let provider = &self.projects;
        Some(provider)
    }
    fn logs(&self) -> Option<&dyn flyenv_module_api::module::LogProvider> {
        Some(&self.projects)
    }
    fn shutdown(&self) -> Result<()> {
        #[cfg(target_os = "macos")]
        let downloads = self.packages.shutdown();
        #[cfg(target_os = "macos")]
        self.updates.shutdown()?;
        self.projects.shutdown()?;
        #[cfg(target_os = "macos")]
        downloads?;
        Ok(())
    }
    fn owned_project_statuses(&self) -> Result<Vec<flyenv_module_api::service::ServiceStatus>> {
        self.projects.owned_statuses()
    }
    fn operations(&self) -> Vec<flyenv_module_api::module::ModuleOperation<'_>> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct ProjectId {
            id: String,
        }
        use flyenv_module_api::module::ModuleOperation;
        let mut operations = self.projects.operations(self);
        #[cfg(windows)]
        operations.push(ModuleOperation::new(
            "localVersions",
            |_: windows::Empty| windows::list(self.projects.installation_root()?),
        ));
        #[cfg(target_os = "macos")]
        {
            operations.extend(
                self.scaffolder
                    .operations_with_launch(|bin, launch| self.runtime_terminal(bin, launch)),
            );
            operations.extend(self.tool_operations());
            operations.extend(self.version_operations());
            operations.extend(self.package_operations());
        }
        operations.push(ModuleOperation::new("package", |args: ProjectId| {
            #[cfg(target_os = "macos")]
            return self.open_package(args.id);
            #[cfg(not(target_os = "macos"))]
            package::read(&self.projects.project_directory(&args.id)?)
        }));
        operations.push(ModuleOperation::new("runScript", |args| {
            self.open_script(args)
        }));
        operations
    }
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    #[cfg(target_os = "macos")]
    fn versions(&self) -> Option<&dyn flyenv_module_api::module::VersionProvider> {
        Some(self)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }
}
