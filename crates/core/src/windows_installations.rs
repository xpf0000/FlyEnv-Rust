//! Windows installed commands. Only explicit ProjectSource implementations
//! can register projects or request the application-owned shell installer.
mod projects;
pub use projects::{ProjectSource, Projects, project_manifest};

use crate::version_preferences;
use flyenv_module_api::{
    module::{InstallationProvider, ModuleManifest, SoftwareModule},
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Installation, InstallationScan},
};
use flyenv_platform::{
    discovery::{Candidate, version_components, windows::installations},
    scan::{self, ScanControl, ScanPermit},
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::{Result, directory_batch::DirectoryBatch, lock, managed::ManagedDirectory};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub trait Source: Send + Sync + 'static {
    const MODULE: ModuleManifest;
    const FILE: &'static str;
    const RULE: &'static str;
    fn version(bin: &Path, permit: &ScanPermit<'_>) -> Result<String>;
    fn valid(version: &str) -> bool {
        version_components(version).is_some()
    }
    fn candidates(
        root: &Path,
        dirs: &[PathBuf],
        permit: &ScanPermit<'_>,
        batch: &DirectoryBatch,
    ) -> Result<Vec<Candidate>> {
        Ok(installations(Self::FILE, dirs, root, permit, batch)?)
    }
    fn detect(
        cache: &VersionCache,
        permit: &ScanPermit<'_>,
        candidate: &Candidate,
        _root: &Path,
    ) -> Result<(String, Fingerprint)> {
        cache.probe_with_fingerprint(
            &candidate.bin,
            Self::RULE,
            || permit.check(),
            |value: &String| !value.trim().is_empty() && Self::valid(value),
            |bin| Self::version(bin, permit),
        )
    }
    fn dependencies(_bin: &Path) -> Result<Vec<Option<Fingerprint>>> {
        Ok(vec![])
    }
    fn accept(_: &Candidate) -> bool {
        true
    }
    fn companions(_item: &mut Installation) {}
    fn command(item: &Installation) -> Option<&Path> {
        Some(&item.bin)
    }
    fn interpreter() -> Option<&'static str> {
        None
    }
    fn committed(_owner: &ManagedDirectory, _item: &Installation) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone)]
struct Verified {
    row: Installation,
    identity: Fingerprint,
    companion: Option<Fingerprint>,
    dependencies: Vec<Option<Fingerprint>>,
}

// Version.ts versionFixed/versionSort reads the leading integer of each
// component. Never use that lossy display key for detection or authorization.
fn display_version(version: &str) -> Vec<u64> {
    let mut key: Vec<_> = version
        .split('.')
        .map(|part| {
            let digits = part.trim_start().trim_start_matches('+');
            let len = digits.bytes().take_while(u8::is_ascii_digit).count();
            digits[..len].parse::<u64>().unwrap_or_default()
        })
        .collect();
    while key.last() == Some(&0) {
        key.pop();
    }
    key
}

pub struct Commands<S> {
    owner: ManagedDirectory,
    root: PathBuf,
    cache: Arc<VersionCache>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, Verified>>,
    preferences: Mutex<()>,
    desktop_preferences: bool,
    source: std::marker::PhantomData<S>,
}

impl<S: Source> Commands<S> {
    pub fn with_desktop_preferences(mut self) -> Self {
        self.desktop_preferences = true;
        self
    }

    fn desktop(&self) -> version_preferences::Runtime<'_> {
        version_preferences::runtime(&self.owner.path).with_entries(
            &self.verified,
            |_, v| (&v.row.version, &v.row.install_dir),
            |a, b| a == b,
        )
    }
    pub fn new(root: &Path, cache: Arc<VersionCache>) -> Result<Self> {
        let owner = ManagedDirectory::open(root, S::MODULE.type_flag)?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            // Discovery returns canonical Windows paths. Keep the trusted
            // root in the same namespace (also for drive and UNC prefixes).
            root: root.canonicalize()?,
            cache,
            scans: Default::default(),
            verified: Default::default(),
            preferences: Default::default(),
            desktop_preferences: false,
            source: std::marker::PhantomData,
        })
    }
}

impl<S: Source> InstallationProvider for Commands<S> {
    fn scan(&self, dirs: &[PathBuf]) -> Result<Vec<Installation>> {
        scan::with_deadline(scan::deadline(), || {
            self.scan_report_in_batch(dirs, &DirectoryBatch::default())?
                .verified()
        })
    }
    fn scan_report_in_batch(
        &self,
        dirs: &[PathBuf],
        batch: &DirectoryBatch,
    ) -> Result<InstallationScan> {
        let permit = self.scans.start()?;
        let mut rows = InstallationScan::default();
        let mut bindings = BTreeMap::new();
        for candidate in S::candidates(&self.root, dirs, &permit, batch)? {
            if !S::accept(&candidate) {
                continue;
            }
            let detected = S::detect(&self.cache, &permit, &candidate, &self.root);
            let mut item = Installation {
                bin: candidate.bin,
                version: String::new(),
                install_dir: candidate.install_dir,
                in_path: candidate.in_path,
                in_environment: candidate.in_environment,
                aliases: candidate.aliases,
                source: candidate.source.into(),
                components: Default::default(),
                paths: Default::default(),
            };
            S::companions(&mut item);
            let version = detected.and_then(|(version, identity)| {
                let dependencies = S::dependencies(&item.bin)?;
                item.version = version.clone();
                let companion = S::command(&item)
                    .filter(|bin| *bin != item.bin)
                    .and_then(|bin| Fingerprint::read(bin).ok());
                bindings.insert(
                    item.bin.clone(),
                    Verified {
                        row: item.clone(),
                        identity,
                        companion,
                        dependencies,
                    },
                );
                Ok(version)
            });
            rows.record(item, version);
        }
        rows.items
            .sort_by_cached_key(|row| std::cmp::Reverse(display_version(&row.version)));
        let mut verified = lock(&self.verified)?;
        permit.check()?;
        *verified = bindings;
        Ok(rows)
    }
    fn alias_interpreter(&self) -> Option<&'static str> {
        S::interpreter()
    }
    fn command_path<'a>(&self, item: &'a Installation) -> Option<&'a Path> {
        S::command(item)
    }
    #[cfg(windows)]
    fn path_committed(&self, item: &Installation) -> Result<()> {
        let _guard = lock(&self.preferences)?;
        S::committed(&self.owner, item)
    }
}
impl<S: Source> VersionPreferencesProvider for Commands<S> {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        if self.desktop_preferences {
            return self.desktop().read();
        }
        version_preferences::read(&self.owner.path)
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _guard = lock(&self.preferences)?;
        if self.desktop_preferences {
            return self.desktop().save(value, |bin| {
                let rows = lock(&self.verified)?;
                let verified = rows.get(bin).ok_or_else(|| {
                    flyenv_shared::Error::new("selection", "Select a scanned executable")
                })?;
                Ok((
                    verified.row.version.clone(),
                    verified.row.install_dir.clone(),
                ))
            });
        }
        version_preferences::save(&self.owner.path, value, |bin| {
            Ok(lock(&self.verified)?.contains_key(bin))
        })
    }
}
impl<S: Source> SoftwareModule for Commands<S> {
    fn manifest(&self) -> ModuleManifest {
        S::MODULE
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }
}

#[test]
fn display_sort_treats_missing_segments_as_zero_and_retains_numeric_prefixes() {
    assert_eq!(display_version("1.20.0-dev"), display_version("1.20"));
    assert!(display_version("9.0.0-preview.2") > display_version("8.14.2"));
    assert!(display_version("0.15.0-dev.20+abc\r\n") > display_version("0.13.0\r\n"));
    assert!(version_components("9.0.0-preview.2").is_none());
}
