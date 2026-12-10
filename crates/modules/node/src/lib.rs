//! Installed Node runtimes for projects and modules which require a Node executable.
#[cfg(unix)]
mod managers;
mod package;
mod projects;

use flyenv_core::version_preferences;
use flyenv_module_api::{
    module::{InstallationProvider, ModuleManifest, SoftwareModule},
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Installation, InstallationScan},
};
use flyenv_platform::{
    discovery::{discover, version_components},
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
        "projectServices",
        "config",
        "logs",
        "terminal",
    ],
};

pub struct NodeModule {
    owner: ManagedDirectory,
    scans: ScanControl,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    verified: Mutex<BTreeMap<PathBuf, (String, PathBuf)>>,
    project_lock: Mutex<()>,
    picked_files: Mutex<std::collections::VecDeque<projects::PickedBinding>>,
    runs: projects::run::ProjectRuns,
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
    pub fn with_discovery(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
        terminals: Arc<flyenv_terminal::TerminalManager>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "node")?;
        if !owner.initialized()? {
            owner.mark_initialized()?;
        }
        Ok(Self {
            owner,
            scans: Default::default(),
            cache,
            environment,
            verified: Default::default(),
            preferences_lock: Default::default(),
            picked_files: Default::default(),
            terminals,
            project_lock: Default::default(),
            runs: Default::default(),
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
        let permit = self.scans.start()?;
        #[cfg(unix)]
        let managers = managers::binaries(batch, &permit)?;
        #[cfg(not(unix))]
        let managers = std::collections::BTreeMap::<PathBuf, &str>::new();
        let mut roots = directories.to_vec();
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
        for item in discover(
            "node",
            "node",
            None,
            &roots,
            &permit,
            &self.environment,
            batch,
        )? {
            permit.check()?;
            let version = self.cache.version(
                &item.bin,
                "node/-v/1",
                || permit.check(),
                |s| version_components(s).is_some(),
                |path| parse_version(permit.version_output(path, "-v")?),
            );
            let source = if item.source == "Custom" {
                manager_sources
                    .get(&item.bin)
                    .copied()
                    .unwrap_or(item.source)
            } else {
                item.source
            };
            report.record(
                Installation {
                    bin: item.bin,
                    source: source.to_owned(),
                    version: String::new(),
                    in_path: item.in_path,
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

impl VersionPreferencesProvider for NodeModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _guard = lock(&self.preferences_lock)?;
        version_preferences::save(&self.owner.path, value, |path| {
            Ok(lock(&self.verified)?.contains_key(path))
        })
    }
}

impl SoftwareModule for NodeModule {
    fn picked_project_file(
        &self,
        project: &Path,
        kind: &str,
        path: &Path,
    ) -> Result<(PathBuf, String)> {
        self.accept_picked_file(project, kind, path)
    }
    fn config(&self) -> Option<&dyn flyenv_module_api::module::ConfigProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn flyenv_module_api::module::LogProvider> {
        Some(self)
    }
    fn shutdown(&self) -> Result<()> {
        self.runs.shutdown()
    }
    fn operations(&self) -> Vec<flyenv_module_api::module::ModuleOperation<'_>> {
        self.project_operations()
    }
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }
}
