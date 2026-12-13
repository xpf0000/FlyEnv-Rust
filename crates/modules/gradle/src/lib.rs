//! Gradle installations, SDKMAN candidates and official distributions on macOS.
mod distributions;
use distributions::Gradle;
use flyenv_core::download::managed_zip::Packages;
use flyenv_core::version_preferences;
use flyenv_module_api::{
    module::{InstallationProvider, ModuleManifest, SoftwareModule},
    package_catalog::{BrewLookup, CatalogSpec, PortQuery},
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Installation, InstallationScan},
};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_layout, version_components},
    discovery_env::DiscoveryEnvironment,
    scan::{self, ScanControl},
    version_cache::VersionCache,
};
use flyenv_shared::{
    Error, Result, directory_batch::DirectoryBatch, lock, managed::ManagedDirectory,
};
use std::{
    collections::BTreeSet,
    env,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::{Arc, Mutex},
    time::Duration,
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "gradle",
    capabilities: &["installations", "versions", "packageCatalog"],
};

pub struct GradleModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    packages: Packages<Gradle>,
    operation: Mutex<()>,
    verified: Mutex<BTreeSet<PathBuf>>,
    preferences_lock: Mutex<()>,
}

impl GradleModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "gradle")?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            cache,
            environment,
            scans: Default::default(),
            packages: Packages::default(),
            operation: Mutex::new(()),
            verified: Default::default(),
            preferences_lock: Default::default(),
        })
    }
}

fn parse(output: Output) -> Result<String> {
    let text = String::from_utf8_lossy(&output.stdout);
    if output.status.success() {
        for (at, prefix) in text.match_indices("Gradle ") {
            let tail = &text[at + prefix.len()..];
            let end = tail
                .find(|c: char| !c.is_ascii_digit() && c != '.')
                .unwrap_or(tail.len());
            let version = tail[..end].trim_end_matches('.');
            if version_components(version).is_some() {
                return Ok(version.to_owned());
            }
        }
    }
    let err = String::from_utf8_lossy(&output.stderr);
    let reason = if err.trim().is_empty() {
        text.trim()
    } else {
        err.trim()
    };
    Err(Error::new(
        "version",
        format!(
            "gradle --version ({}): {}",
            output.status,
            reason.chars().take(256).collect::<String>()
        ),
    ))
}

fn sdkman_gradles() -> Option<PathBuf> {
    env::var_os("SDKMAN_DIR")
        .map(PathBuf::from)
        .filter(|root| root.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".sdkman")))
        .map(|root| root.join("candidates/gradle"))
}

impl InstallationProvider for GradleModule {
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
        let sdkman = sdkman_gradles();
        let mut roots = Vec::new();
        if let Some(sdkman) = sdkman.as_deref() {
            roots.push((sdkman, "SDKMAN"));
        }
        let layout = DiscoveryLayout {
            name: "gradle",
            formula: "gradle",
            alternatives: &["libexec/bin/gradle"],
            system_roots: &roots,
        };
        let packages = self.owner.path.join("packages");
        let mut report = InstallationScan::default();
        for row in discover_with_layout(
            layout,
            Some(&packages),
            dirs,
            &permit,
            &self.environment,
            batch,
        )? {
            if row.bin.to_string_lossy().contains("gradle-completion")
                || ((row.source == "PoC" || row.bin.starts_with(&packages))
                    && !Packages::<Gradle>::owned_bin(&packages, &row.bin))
            {
                continue;
            }
            let version = self.cache.version(
                &row.bin,
                "gradle/--version/1",
                || permit.check(),
                |v| version_components(v).is_some(),
                |bin| {
                    let mut command = Command::new(bin);
                    command.arg("--version");
                    if let Some(parent) = bin.parent() {
                        command.current_dir(parent);
                    }
                    parse(permit.command_output(&mut command, Duration::from_secs(6))?)
                },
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
        report
            .items
            .sort_by_cached_key(|row| std::cmp::Reverse(version_components(&row.version)));
        let mut verified = lock(&self.verified)?;
        permit.check()?;
        *verified = report.items.iter().map(|row| row.bin.clone()).collect();
        Ok(report)
    }
}

impl VersionPreferencesProvider for GradleModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }

    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _guard = lock(&self.preferences_lock)?;
        version_preferences::save(&self.owner.path, value, |bin| {
            Ok(lock(&self.verified)?.contains(bin))
        })
    }
}

impl SoftwareModule for GradleModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }

    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }

    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }

    fn versions(&self) -> Option<&dyn flyenv_module_api::module::VersionProvider> {
        Some(self)
    }

    fn shutdown(&self) -> Result<()> {
        self.packages.transfer.shutdown(Duration::from_secs(5))
    }

    fn package_catalog(&self) -> Option<CatalogSpec> {
        Some(CatalogSpec {
            package: "gradle",
            port_package: Some(PortQuery {
                exact: true,
                installed: Some(|_| Path::new("/opt/local/bin/gradle").exists()),
                .."gradle".into()
            }),
            brew_lookup: BrewLookup::ExactSearch,
            row_actions: true,
            official_brew: None,
            port_description: "An open-source build system that is based on the Groovy language",
            port_version: None,
            port_companions: None,
        })
    }
}
