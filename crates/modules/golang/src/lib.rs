//! Installed Go toolchains and their independently bound project processes.
#[cfg(unix)]
mod gvm;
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
    service::{Installation, InstallationScan},
};
use flyenv_platform::{
    command::command_output,
    discovery::{DiscoveryLayout, discover_with_layout, version_components},
    discovery_env::DiscoveryEnvironment,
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
    process::{Command, Output},
    sync::{Arc, Mutex},
    time::Duration,
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "golang",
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

pub struct GoModule {
    projects: LanguageProjects,
    #[cfg(target_os = "macos")]
    scaffolder: flyenv_core::language_projects::Scaffolder,
    packages: static_packages::Packages,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, (String, PathBuf)>>,
    preferences_lock: Mutex<()>,
    #[cfg(unix)]
    gvm: gvm::Manager,
}

impl GoModule {
    #[cfg(target_os = "macos")]
    pub fn with_scaffold_verifier(
        mut self,
        verify: flyenv_core::language_projects::VerifySelection,
    ) -> Self {
        self.scaffolder.verifier = Some(verify);
        self
    }

    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
        terminals: Arc<flyenv_terminal::TerminalManager>,
        entitlement: ProjectEntitlement,
    ) -> Result<Self> {
        #[cfg(not(unix))]
        let _ = terminals;
        let owner = ManagedDirectory::open(root, "golang")?;
        let packages = static_packages::Packages::new(&owner)?;
        owner.mark_initialized()?;
        Ok(Self {
            #[cfg(target_os = "macos")]
            scaffolder: flyenv_core::language_projects::Scaffolder::new(
                MANIFEST.type_flag,
                include_str!("../../../../contracts/golang-templates.json"),
                Arc::clone(&terminals),
            ),
            projects: LanguageProjects::with_entitlement(owner, entitlement),
            packages,
            cache,
            environment,
            scans: Default::default(),
            verified: Default::default(),
            preferences_lock: Default::default(),
            #[cfg(unix)]
            gvm: gvm::Manager::new(terminals),
        })
    }
}

fn release(version: &str) -> Option<(Vec<u32>, u8, u32)> {
    let end = version
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(version.len());
    let parts = version_components(&version[..end])?;
    let suffix = &version[end..];
    if suffix.is_empty() {
        return Some((parts, 2, 0));
    }
    for (name, stage) in [("beta", 0), ("rc", 1)] {
        if let Some(number) = suffix.strip_prefix(name) {
            return Some((parts, stage, number.parse().ok()?));
        }
    }
    None
}

fn parse(output: Output) -> Result<String> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.strip_prefix("go version go"))
        .filter_map(|line| line.split_once(' '))
        .find(|(version, target)| {
            output.status.success()
                && release(version).is_some()
                && target
                    .split_once('/')
                    .is_some_and(|(os, arch)| !os.is_empty() && !arch.is_empty())
        })
        .map(|(version, _)| version.to_owned())
        .ok_or_else(|| Error::new("version", "Executable did not report a Go version"))
}

fn runtime_root(bin: &Path) -> Result<&Path> {
    let dir = bin
        .parent()
        .ok_or_else(|| Error::new("selection", "Invalid Go toolchain path"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let formatter = dir.join("gofmt");
        if !formatter
            .metadata()
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        {
            return Err(Error::new(
                "version",
                "The Go toolchain has no executable gofmt",
            ));
        }
    }
    dir.parent()
        .ok_or_else(|| Error::new("selection", "Invalid Go toolchain root"))
}

fn probe_command(bin: &Path, root: &Path) -> Command {
    let mut command = Command::new(bin);
    command
        .arg("version")
        .env_clear()
        .env("GOENV", "off")
        .env("GOROOT", root)
        .env("GOTOOLCHAIN", "local");
    command
}

#[cfg(unix)]
fn gvm_root() -> Option<PathBuf> {
    env::var_os("GVM_ROOT")
        .map(PathBuf::from)
        .filter(|root| root.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".gvm")))
}

impl InstallationProvider for GoModule {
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
        let mut roots = Vec::new();
        #[cfg(unix)]
        let gvm = gvm_root().map(|root| root.join("gos"));
        #[cfg(unix)]
        if let Some(root) = gvm.as_deref() {
            roots.push((root, "GVM"));
        }
        if cfg!(target_os = "macos") {
            roots.push((Path::new("/opt/local/lib/go"), "MacPorts"));
        }
        let layout = DiscoveryLayout {
            name: "go",
            formula: "go",
            alternatives: &[],
            system_roots: &roots,
        };
        let mut report = InstallationScan::default();
        for row in discover_with_layout(
            layout,
            Some(self.packages.root()?),
            dirs,
            &permit,
            &self.environment,
            batch,
        )? {
            // The companion must still exist when returning a cached version.
            let (install_dir, version) = match runtime_root(&row.bin) {
                Ok(root) => (
                    root.to_owned(),
                    self.cache.version(
                        &row.bin,
                        "go/version/scoped-root/1",
                        || permit.check(),
                        |v| release(v).is_some(),
                        |bin| {
                            parse(permit.command_output(
                                &mut probe_command(bin, root),
                                Duration::from_secs(5),
                            )?)
                        },
                    ),
                ),
                Err(error) => (row.install_dir, Err(error)),
            };
            report.record(
                Installation {
                    components: Default::default(),
                    install_dir,
                    bin: row.bin,
                    version: String::new(),
                    in_path: row.in_path,
                    in_environment: row.in_environment,
                    source: row.source.into(),
                    aliases: row.aliases,
                    paths: Default::default(),
                },
                version,
            );
        }
        report
            .items
            .sort_by_key(|r| std::cmp::Reverse(release(&r.version)));
        let mut verified = lock(&self.verified)?;
        permit.check()?;
        *verified = report
            .items
            .iter()
            .map(|r| (r.bin.clone(), (r.version.clone(), r.install_dir.clone())))
            .collect();
        Ok(report)
    }
}

impl VersionPreferencesProvider for GoModule {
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

impl ProjectRuntime for GoModule {
    fn project_editor(&self) -> Option<flyenv_core::language_projects::ProjectEditor> {
        Some(flyenv_core::language_projects::ProjectEditor::GoLand)
    }

    fn known(&self, bin: &Path) -> Result<(String, PathBuf)> {
        lock(&self.verified)?
            .get(bin)
            .cloned()
            .ok_or_else(|| Error::new("selection", "Select a verified Go toolchain"))
    }

    fn verify<'a>(&self, project: &'a LanguageProject) -> Result<&'a Path> {
        let bin = Path::new(&project.bin_bin);
        if !lock(&self.verified)?.contains_key(bin) {
            self.scan(&self.get_preferences()?.dirs)?;
        }
        if self.known(bin)?.0 != project.bin_version
            || bin.canonicalize()? != bin
            || parse(command_output(
                &mut probe_command(bin, runtime_root(bin)?),
                Duration::from_secs(5),
            )?)? != project.bin_version
        {
            return Err(Error::new(
                "selection",
                "The bound Go toolchain changed. Select its version again",
            ));
        }
        Ok(bin)
    }

    #[cfg(unix)]
    fn aliases(&self, _project: &LanguageProject) -> &[&str] {
        &["go"]
    }

    #[cfg(unix)]
    fn configure_environment(
        &self,
        bin: &Path,
        environment: &mut BTreeMap<std::ffi::OsString, std::ffi::OsString>,
    ) -> Result<()> {
        environment.insert("GOROOT".into(), runtime_root(bin)?.into());
        environment.insert("GOTOOLCHAIN".into(), "local".into());
        Ok(())
    }
}

impl SoftwareModule for GoModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }

    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }

    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(&self.packages)
    }

    fn package_catalog(&self) -> Option<CatalogSpec> {
        Some(CatalogSpec {
            package: "go",
            port_package: None,
            brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Direct,
            row_actions: true,
            official_brew: None,
            port_description: "compiled, garbage-collected, concurrent programming language",
            port_version: None,
            port_companions: None,
        })
    }

    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }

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

    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(&self.projects)
    }

    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(&self.projects)
    }

    fn shutdown(&self) -> Result<()> {
        let transfer = self.packages.shutdown();
        self.projects.shutdown().and(transfer)
    }

    fn owned_project_statuses(&self) -> Result<Vec<flyenv_module_api::service::ServiceStatus>> {
        self.projects.owned_statuses()
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        let shared = self.projects.operations(self);
        #[cfg(unix)]
        {
            let mut operations = shared;
            #[cfg(target_os = "macos")]
            operations.extend(self.scaffolder.operations());
            operations.extend([
                ModuleOperation::new("gvmStatus", |_: gvm::Empty| self.gvm.status()),
                ModuleOperation::new("gvmReleases", |_: gvm::Empty| self.gvm.releases()),
                ModuleOperation::new("gvmSetDefault", |request: gvm::DefaultRequest| {
                    self.gvm.set_default(request)
                }),
                ModuleOperation::new("gvmOpen", |request: gvm::OpenRequest| {
                    self.gvm.open(request)
                }),
            ]);
            operations
        }
        #[cfg(not(unix))]
        shared
    }
}
