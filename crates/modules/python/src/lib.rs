//! Installed Python interpreters, including framework and keg layouts.
use flyenv_core::{
    language_projects::{LanguageProject, LanguageProjects, ProjectEntitlement, ProjectRuntime},
    version_preferences,
};
use flyenv_module_api::{
    module::{
        ConfigProvider, InstallationProvider, LogProvider, ModuleManifest, ModuleOperation,
        SoftwareModule,
    },
    package_catalog::CatalogSpec,
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Installation, InstallationScan},
};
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

/// Tool/path.ts::fetchPATH resolves these commands in the original env/python slot.
#[cfg(target_os = "macos")]
pub const DESKTOP_SHIMS: [&str; 2] = ["python", "python3"];

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "python",
    capabilities: &[
        "installations",
        "packageCatalog",
        "projectServices",
        "config",
        "logs",
    ],
};

pub struct PythonModule {
    projects: LanguageProjects,
    #[cfg(target_os = "macos")]
    scaffolder: flyenv_core::language_projects::Scaffolder,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, (String, PathBuf)>>,
    preferences_lock: Mutex<()>,
}
impl PythonModule {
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
        entitlement: ProjectEntitlement,
        #[cfg(target_os = "macos")] terminals: Arc<flyenv_terminal::TerminalManager>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "python")?;
        owner.mark_initialized()?;
        Ok(Self {
            #[cfg(target_os = "macos")]
            scaffolder: flyenv_core::language_projects::Scaffolder::new(
                MANIFEST.type_flag,
                include_str!("../../../../contracts/python-templates.json"),
                terminals,
            ),
            projects: LanguageProjects::with_entitlement(owner, entitlement)
                .with_runtime_defaults(),
            cache,
            environment,
            scans: Default::default(),
            verified: Default::default(),
            preferences_lock: Default::default(),
        })
    }
}
// CPython emits, for example, 3.14.0rc2. Keep its exact release string for consumers.
fn release(version: &str) -> Option<(Vec<u32>, u8, u32)> {
    let end = version
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(version.len());
    let parts = version_components(&version[..end])?;
    let suffix = &version[end..];
    if suffix.is_empty() {
        return Some((parts, 3, 0));
    }
    for (name, stage) in [("a", 0), ("b", 1), ("rc", 2)] {
        if let Some(number) = suffix.strip_prefix(name) {
            return Some((parts, stage, number.parse().ok()?));
        }
    }
    None
}
fn parse((ok, output): (bool, String)) -> Result<String> {
    output
        .lines()
        .filter_map(|line| line.trim().strip_prefix("Python "))
        .find(|version| ok && release(version).is_some())
        .map(str::to_owned)
        .ok_or_else(|| Error::new("version", "Executable did not report a Python version"))
}
#[cfg(windows)]
fn windows_version(
    bin: &Path,
    permit: Option<&flyenv_platform::scan::ScanPermit<'_>>,
) -> Result<String> {
    use flyenv_platform::discovery::windows::{probe, version_output};
    let mut command = probe(bin);
    command.arg("--version");
    let timeout = std::time::Duration::from_secs(5);
    let output = version_output(match permit {
        Some(scan) => scan.command_output(&mut command, timeout)?,
        None => flyenv_platform::command::command_output(&mut command, timeout)?,
    });
    parse((
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
    ))
}

#[cfg(target_os = "macos")]
fn macos_version(bin: &Path, permit: Option<&scan::ScanPermit<'_>>) -> Result<String> {
    let mut command = std::process::Command::new(bin);
    command.arg("--version");
    if let Some(parent) = bin.parent() {
        command.current_dir(parent);
    }
    let timeout = std::time::Duration::from_secs(5);
    let output = match permit {
        Some(permit) => {
            let output = permit.command_output(&mut command, timeout)?;
            if !output.status.success() {
                // Keep a concurrent removal distinct from an unusable interpreter.
                bin.metadata()?;
                return Err(std::io::Error::other(format!(
                    "Version command exited with {}",
                    output.status
                ))
                .into());
            }
            output
        }
        None => flyenv_platform::command::command_output(&mut command, timeout)?,
    };
    let output = scan::merge_version_streams(output);
    parse((
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
    ))
}
#[cfg(target_os = "macos")]
fn current_version(bin: &Path) -> Result<String> {
    macos_version(bin, None)
}
#[cfg(not(any(windows, target_os = "macos")))]
fn current_version(bin: &Path) -> Result<String> {
    parse(flyenv_platform::process::version_output(bin, "--version")?)
}
#[cfg(windows)]
fn current_version(bin: &Path) -> Result<String> {
    windows_version(bin, None)
}

impl InstallationProvider for PythonModule {
    fn needs_python_shims(&self) -> bool {
        true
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

impl PythonModule {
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
        let candidates = flyenv_platform::discovery::windows::installations(
            "python.exe",
            dirs,
            self.projects.installation_root()?,
            &permit,
            batch,
        )?;
        #[cfg(not(windows))]
        let candidates = {
            use flyenv_platform::discovery::{DiscoveryLayout, discover_with_layout};
            let roots = [(
                Path::new("/opt/local/Library/Frameworks/Python.framework/Versions"),
                "MacPorts",
            )];
            let layout = DiscoveryLayout {
                name: "python",
                formula: "python",
                alternatives: if cfg!(unix) {
                    &["libexec/bin/python", "bin/python3"]
                } else {
                    &[]
                },
                system_roots: if cfg!(target_os = "macos") {
                    &roots
                } else {
                    &[]
                },
            };
            discover_with_layout(layout, None, dirs, &permit, &self.environment, batch)?
        };
        let mut report = InstallationScan::default();
        for row in candidates {
            let version = self.cache.version(
                &row.bin,
                if cfg!(windows) {
                    "python/windows/--version/1"
                } else if cfg!(target_os = "macos") {
                    "python/--version/2"
                } else {
                    "python/--version/1"
                },
                || permit.check(),
                |v| release(v).is_some(),
                #[cfg(target_os = "macos")]
                |p| macos_version(p, Some(&permit)),
                #[cfg(not(any(windows, target_os = "macos")))]
                |p| parse(permit.version_output(p, "--version")?),
                #[cfg(windows)]
                |p| windows_version(p, Some(&permit)),
            );
            report.record(
                Installation {
                    components: Default::default(),
                    bin: row.bin,
                    install_dir: row.install_dir,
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
        // Python/index.ts chooses the first valid candidate for each home
        // before ordering releases. A failed sibling must not shadow it.
        let mut directories = std::collections::BTreeSet::new();
        report
            .items
            .retain(|row| directories.insert(row.install_dir.clone()));
        report
            .issues
            .retain(|issue| directories.insert(issue.install_dir.clone()));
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
impl PythonModule {
    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        version_preferences::runtime(self.projects.root()).with_entries(
            &self.verified,
            |_, row| (&row.0, &row.1),
            |a, b| a == b,
        )
    }
}

impl VersionPreferencesProvider for PythonModule {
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
impl ProjectRuntime for PythonModule {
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
        Some(flyenv_core::language_projects::ProjectEditor::PyCharm)
    }

    fn known(&self, bin: &Path) -> Result<(String, PathBuf)> {
        lock(&self.verified)?
            .get(bin)
            .cloned()
            .ok_or_else(|| Error::new("selection", "Select a verified Python interpreter"))
    }
    fn verify<'a>(&self, project: &'a LanguageProject) -> Result<&'a Path> {
        let bin = Path::new(&project.bin_bin);
        if !lock(&self.verified)?.contains_key(bin) {
            self.discover_binding(bin)?;
        }
        if self.known(bin)?.0 != project.bin_version
            || bin.canonicalize()? != bin
            || current_version(bin)? != project.bin_version
        {
            return Err(Error::new(
                "selection",
                "The bound Python interpreter changed. Select its version again",
            ));
        }
        Ok(bin)
    }
    #[cfg(unix)]
    fn aliases(&self, project: &LanguageProject) -> &[&str] {
        if project.bin_version.starts_with("2.") {
            &["python", "python2"]
        } else {
            &["python", "python3"]
        }
    }
    #[cfg(unix)]
    fn script_command(
        &self,
        project: &LanguageProject,
        path: &Path,
        bin: &Path,
    ) -> Result<Option<std::process::Command>> {
        use std::io::{BufRead, BufReader, Read};
        let mut header = Vec::new();
        BufReader::new(std::fs::File::open(path)?)
            .take(1024)
            .read_until(b'\n', &mut header)?;
        let Some(line) = header
            .strip_suffix(b"\n")
            .and_then(|h| h.strip_prefix(b"#!"))
        else {
            return Ok(None);
        };
        let Ok(line) = std::str::from_utf8(line) else {
            return Ok(None);
        };
        let Some((name, flag)) = python_shebang(line.trim()) else {
            return Ok(None);
        };
        let minor = project
            .bin_version
            .split('.')
            .take(2)
            .collect::<Vec<_>>()
            .join(".");
        if !self.aliases(project).contains(&name) && name != format!("python{minor}") {
            return Ok(None);
        }
        let mut command = std::process::Command::new(bin);
        command.args(flag).arg(path);
        Ok(Some(command))
    }
}

#[cfg(unix)]
fn python_shebang(line: &str) -> Option<(&str, Option<&str>)> {
    let (program, arguments) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    let arguments = arguments.trim();
    if program == "/usr/bin/env" {
        return (!arguments.is_empty() && !arguments.contains(char::is_whitespace))
            .then_some((arguments, None));
    }
    if !program.starts_with('/') || (!arguments.is_empty() && !arguments.starts_with('-')) {
        return None;
    }
    let name = Path::new(program).file_name()?.to_str()?;
    Some((name, (!arguments.is_empty()).then_some(arguments)))
}
fn port_python_installed(version: &str) -> bool {
    // Python/index.ts portinfo takes the first two parts of the catalog
    // version. The port name can be an alias and may contain other digits.
    let mut parts = version.split('.');
    let Some(major) = parts.next() else {
        return false;
    };
    let Some(minor) = parts.next() else {
        return false;
    };
    if [major, minor]
        .into_iter()
        .any(|part| part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    Path::new("/opt/local/Library/Frameworks/Python.framework/Versions")
        .join(format!("{major}.{minor}"))
        .join("Python")
        .exists()
}

impl SoftwareModule for PythonModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn package_catalog(&self) -> Option<CatalogSpec> {
        Some(CatalogSpec {
            package: "python",
            port_package: Some(flyenv_module_api::package_catalog::PortQuery {
                installed_release: Some(port_python_installed),
                .."python".into()
            }),
            brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Versioned,
            row_actions: true,
            official_brew: None,
            port_description: "An interpreted, object-oriented programming language",
            port_version: None,
            port_companions: Some(|name| {
                name.strip_prefix("python")
                    .filter(|suffix| !suffix.is_empty())
                    .map_or_else(Vec::new, |suffix| vec![format!("py{suffix}-pip")])
            }),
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
        self.projects.shutdown()
    }
    fn owned_project_statuses(&self) -> Result<Vec<flyenv_module_api::service::ServiceStatus>> {
        self.projects.owned_statuses()
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        let shared = self.projects.operations(self);
        #[cfg(target_os = "macos")]
        {
            let mut operations = shared;
            operations.extend(self.scaffolder.operations());
            operations
        }
        #[cfg(not(target_os = "macos"))]
        shared
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release_order_preserves_python_prerelease_identity() {
        assert!(release("3.14.0rc1") < release("3.14.0"));
        assert!(release("3.14.0b4") < release("3.14.0rc1"));
        assert!(release("3.14.0rc").is_none());
        assert!(parse((false, "Python 3.14.0".into())).is_err());
    }
}
