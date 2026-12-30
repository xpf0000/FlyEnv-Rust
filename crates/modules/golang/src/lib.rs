//! Installed Go toolchains and their independently bound project processes.
#[cfg(target_os = "macos")]
mod distributions;
#[cfg(unix)]
mod gvm;
mod releases;
#[cfg(not(target_os = "macos"))]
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
    command::{check_active, isolated_output},
    discovery::version_components,
    discovery_env::DiscoveryEnvironment,
    scan::{self, ScanControl},
    version_cache::VersionCache,
};
use flyenv_shared::{
    Error, Result, directory_batch::DirectoryBatch, lock, managed::ManagedDirectory,
};
#[cfg(unix)]
use std::env;
use std::{
    collections::BTreeMap,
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
    #[cfg(not(target_os = "macos"))]
    packages: static_packages::Packages,
    #[cfg(target_os = "macos")]
    packages: flyenv_core::download::managed_zip::Packages<distributions::Go>,
    #[cfg(target_os = "macos")]
    operation: Mutex<()>,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, (String, PathBuf)>>,
    preferences_lock: Mutex<()>,
    #[cfg(unix)]
    gvm: gvm::Manager,
}

impl GoModule {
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
        #[cfg(not(target_os = "macos"))]
        let packages = static_packages::Packages::new(&owner)?;
        #[cfg(target_os = "macos")]
        let packages = Default::default();
        owner.mark_initialized()?;
        Ok(Self {
            #[cfg(target_os = "macos")]
            scaffolder: flyenv_core::language_projects::Scaffolder::new(
                MANIFEST.type_flag,
                include_str!("../../../../contracts/golang-templates.json"),
                Arc::clone(&terminals),
            ),
            projects: LanguageProjects::with_entitlement(owner, entitlement)
                .with_runtime_defaults(),
            packages,
            #[cfg(target_os = "macos")]
            operation: Default::default(),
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
    #[cfg(target_os = "macos")]
    let output = scan::merge_version_streams(output);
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

#[cfg(windows)]
fn runtime_root(bin: &Path) -> Result<&Path> {
    flyenv_platform::discovery::windows::installation_root(bin)
        .ok_or_else(|| Error::new("selection", "Invalid Go toolchain path"))
}

#[cfg(not(windows))]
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
    #[cfg(windows)]
    let mut command = flyenv_platform::discovery::windows::probe(bin);
    #[cfg(not(windows))]
    let mut command = {
        let mut command = Command::new(bin);
        command.env_clear();
        command
    };
    command
        .arg("version")
        .env("GOENV", "off")
        .env("GOTOOLCHAIN", "local");
    #[cfg(target_os = "macos")]
    if let Some(parent) = bin.parent() {
        command.current_dir(parent);
    }
    #[cfg(target_os = "macos")]
    if gvm_root()
        .and_then(|root| root.join("gos").canonicalize().ok())
        .is_some_and(|gos| bin.starts_with(gos))
    {
        command.env("GOROOT", root);
    }
    #[cfg(not(target_os = "macos"))]
    command.env("GOROOT", root);
    command
}

#[cfg(unix)]
fn gvm_root() -> Option<PathBuf> {
    env::var_os("GVM_ROOT")
        .map(|value| {
            value
                .to_str()
                .map(|s| PathBuf::from(s.trim()))
                .unwrap_or_else(|| PathBuf::from(value))
        })
        .filter(|root| root.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".gvm")))
}

impl InstallationProvider for GoModule {
    #[cfg(target_os = "macos")]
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

impl GoModule {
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
        #[cfg(windows)]
        let candidates = flyenv_platform::discovery::windows::installations_with_packages(
            "go.exe",
            dirs,
            self.projects.installation_root()?,
            Some((self.packages.root()?, "go")),
            &permit,
            batch,
        )?;
        #[cfg(not(windows))]
        let candidates = {
            use flyenv_platform::discovery::{DiscoveryLayout, discover_with_layout};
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
            #[cfg(target_os = "macos")]
            let managed = self.projects.root().join("packages");
            #[cfg(not(target_os = "macos"))]
            let managed = self.packages.root()?.to_owned();
            discover_with_layout(
                layout,
                Some(&managed),
                dirs,
                &permit,
                &self.environment,
                batch,
            )?
        };
        let mut report = InstallationScan::default();
        for row in candidates {
            // The companion must still exist when returning a cached version.
            let (install_dir, version) = match runtime_root(&row.bin) {
                Ok(root) => (
                    root.to_owned(),
                    self.cache.version(
                        &row.bin,
                        if cfg!(windows) {
                            "go/windows/version/1"
                        } else if cfg!(target_os = "macos") {
                            "go/version/gvm-root/3"
                        } else {
                            "go/version/gvm-root/2"
                        },
                        || permit.check(),
                        |v| release(v).is_some(),
                        |bin| {
                            parse(permit.isolated_output(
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

/// The original Unix scanner stores gofmt, while launching the adjacent go.
/// This only normalizes the binding, it does not attest the executable.
pub fn original_executable(bin: &Path) -> PathBuf {
    if cfg!(unix) && bin.ends_with("gofmt") {
        bin.with_file_name("go")
    } else {
        bin.to_owned()
    }
}

fn go_preferences(root: &Path) -> version_preferences::Runtime<'_> {
    version_preferences::runtime(root).with_paths(original_executable, |bin| {
        let gofmt = bin.with_file_name("gofmt");
        if bin.ends_with("go") && gofmt.is_file() {
            gofmt
        } else {
            bin.to_owned()
        }
    })
}

impl GoModule {
    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        go_preferences(self.projects.root()).with_entries(
            &self.verified,
            |_, row| (&row.0, &row.1),
            |a, b| a == b,
        )
    }
}

impl VersionPreferencesProvider for GoModule {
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

impl ProjectRuntime for GoModule {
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
            self.discover_binding(bin)?;
        }
        if self.known(bin)?.0 != project.bin_version
            || bin.canonicalize()? != bin
            || parse(isolated_output(
                &mut probe_command(bin, runtime_root(bin)?),
                Duration::from_secs(5),
                check_active,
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
        #[cfg(target_os = "macos")]
        return Some(self);
        #[cfg(not(target_os = "macos"))]
        Some(&self.packages)
    }

    fn package_catalog(&self) -> Option<CatalogSpec> {
        Some(CatalogSpec {
            package: "go",
            port_package: Some(flyenv_module_api::package_catalog::PortQuery {
                exact: true,
                installed: Some(|_| Path::new("/opt/local/lib/go/bin/gofmt").exists()),
                .."go".into()
            }),
            brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Direct,
            row_actions: true,
            official_brew: None,
            port_description: "compiled, garbage-collected, concurrent programming language developed by Google Inc.",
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
        #[cfg(not(target_os = "macos"))]
        let transfer = self.packages.shutdown();
        #[cfg(target_os = "macos")]
        let transfer = self.packages.transfer.shutdown(Duration::from_secs(5));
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
                ModuleOperation::new("gvmCatalog", |_: gvm::Empty| self.gvm.catalog()),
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
