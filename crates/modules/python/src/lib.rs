//! Installed Python interpreters, including framework and keg layouts.
use flyenv_core::version_preferences;
use flyenv_module_api::{
    module::{InstallationProvider, ModuleManifest, SoftwareModule},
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
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "python",
    capabilities: &["installations"],
};

pub struct PythonModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, (String, PathBuf)>>,
    preferences_lock: Mutex<()>,
}
impl PythonModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "python")?;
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
impl InstallationProvider for PythonModule {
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
        let mut report = InstallationScan::default();
        for row in discover_with_layout(layout, None, dirs, &permit, &self.environment, batch)? {
            let version = self.cache.version(
                &row.bin,
                "python/--version/1",
                || permit.check(),
                |v| release(v).is_some(),
                |p| parse(permit.version_output(p, "--version")?),
            );
            report.record(
                Installation {
                    bin: row.bin,
                    install_dir: row.install_dir,
                    version: String::new(),
                    in_path: row.in_path,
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
        let mut directories = std::collections::BTreeSet::new();
        report
            .items
            .retain(|r| directories.insert(r.install_dir.clone()));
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
impl VersionPreferencesProvider for PythonModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _guard = lock(&self.preferences_lock)?;
        version_preferences::save(&self.owner.path, value, |bin| {
            Ok(lock(&self.verified)?.contains_key(bin))
        })
    }
}
impl SoftwareModule for PythonModule {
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
