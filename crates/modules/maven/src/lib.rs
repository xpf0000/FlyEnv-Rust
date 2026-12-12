//! Maven installations serving the Java workspace's Maven tab.
use flyenv_core::version_preferences;
use flyenv_module_api::{
    module::{InstallationProvider, ModuleManifest, SoftwareModule},
    package_catalog::CatalogSpec,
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
    type_flag: "maven",
    capabilities: &["installations", "packageCatalog"],
};

pub struct MavenModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    verified: Mutex<BTreeSet<PathBuf>>,
    preferences_lock: Mutex<()>,
}

impl MavenModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "maven")?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            cache,
            environment,
            scans: Default::default(),
            verified: Default::default(),
            preferences_lock: Default::default(),
        })
    }
}

fn release_order(version: &str) -> Option<(Vec<u32>, u8, u32)> {
    let (name, suffix) = version.split_once('-').unwrap_or((version, ""));
    let parts = version_components(name)?;
    if suffix.is_empty() {
        return Some((parts, 5, 0));
    }
    if suffix.eq_ignore_ascii_case("snapshot") {
        return Some((parts, 0, 0));
    }
    let suffix = suffix.to_ascii_lowercase();
    for (prefix, stage) in [("alpha", 1), ("beta", 2), ("m", 3), ("rc", 4)] {
        if let Some(number) = suffix.strip_prefix(prefix) {
            return Some((parts, stage, number.trim_start_matches('-').parse().ok()?));
        }
    }
    None
}

fn parse(output: Output) -> Result<String> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_once("Apache Maven ").map(|(_, tail)| tail))
        .filter_map(|tail| {
            tail.split(|c: char| c.is_whitespace() || c == '\x1b')
                .next()
        })
        .find(|version| output.status.success() && release_order(version).is_some())
        .map(str::to_owned)
        .ok_or_else(|| {
            Error::new(
                "version",
                "Executable did not report an Apache Maven version",
            )
        })
}

fn sdkman_mavens() -> Option<PathBuf> {
    env::var_os("SDKMAN_DIR")
        .map(PathBuf::from)
        .filter(|root| root.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".sdkman")))
        .map(|root| root.join("candidates/maven"))
}

impl InstallationProvider for MavenModule {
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
        let sdkman = if cfg!(unix) { sdkman_mavens() } else { None };
        let mut roots = Vec::new();
        if let Some(sdkman) = sdkman.as_deref() {
            roots.push((sdkman, "SDKMAN"));
        }
        if cfg!(target_os = "macos") {
            roots.push((Path::new("/opt/local/share/java"), "MacPorts"));
        }
        let layout = DiscoveryLayout {
            name: "mvn",
            formula: "maven",
            alternatives: if cfg!(windows) {
                &["bin/mvn.cmd", "mvn.cmd"]
            } else {
                &["libexec/bin/mvn"]
            },
            system_roots: &roots,
        };
        let mut report = InstallationScan::default();
        for row in discover_with_layout(layout, None, dirs, &permit, &self.environment, batch)? {
            let version = self.cache.version(
                &row.bin,
                "maven/--version/1",
                || permit.check(),
                |v| release_order(v).is_some(),
                |bin| {
                    let mut command = Command::new(bin);
                    command
                        .arg("--version")
                        .env("MAVEN_SKIP_RC", "true")
                        .env_remove("MAVEN_ARGS")
                        .env_remove("MAVEN_OPTS")
                        .env_remove("MAVEN_PROJECTBASEDIR")
                        .env_remove("MAVEN_EXT_CLASS_PATH");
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
            .sort_by_cached_key(|row| std::cmp::Reverse(release_order(&row.version)));
        let mut verified = lock(&self.verified)?;
        permit.check()?;
        *verified = report.items.iter().map(|row| row.bin.clone()).collect();
        Ok(report)
    }
}

impl VersionPreferencesProvider for MavenModule {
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

impl SoftwareModule for MavenModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }

    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }

    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }

    fn package_catalog(&self) -> Option<CatalogSpec> {
        Some(CatalogSpec {
            package: "maven",
            port_package: None,
            brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Direct,
            row_actions: true,
            official_brew: None,
            port_description: "build and project management environment.",
            port_version: None,
            port_companions: None,
        })
    }
}
