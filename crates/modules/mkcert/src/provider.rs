use super::releases::MkCert;
use flyenv_core::download::{
    Progress,
    managed_zip::{Packages, Publisher},
};
use flyenv_core::version_preferences;
use flyenv_module_api::download::ReleaseInfo;
use flyenv_module_api::{
    module::{InstallationProvider, VersionProvider},
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Installation, InstallationScan},
};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_layout, version_components},
    discovery_env::DiscoveryEnvironment,
    scan::{self, ScanControl},
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::{
    Error, Result, directory_batch::DirectoryBatch, lock, managed::ManagedDirectory,
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::{Arc, LazyLock, Mutex},
    time::Duration,
};

pub(super) struct Provider {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    packages: Packages<MkCert>,
    operation: Mutex<()>,
    active: Arc<Mutex<BTreeMap<PathBuf, usize>>>,
    verified: Mutex<BTreeMap<PathBuf, Fingerprint>>,
    preferences_lock: Mutex<()>,
}

#[must_use = "keep the executable leased through terminal cleanup"]
pub(super) struct Lease {
    bin: PathBuf,
    active: Arc<Mutex<BTreeMap<PathBuf, usize>>>,
}

impl Drop for Lease {
    fn drop(&mut self) {
        let mut active = self
            .active
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if let Some(count) = active.get_mut(&self.bin) {
            *count -= 1;
            if *count == 0 {
                active.remove(&self.bin);
            }
        }
    }
}

impl Provider {
    pub(super) fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "mkcert")?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            cache,
            environment,
            scans: Default::default(),
            packages: Packages::default(),
            operation: Mutex::new(()),
            active: Default::default(),
            verified: Default::default(),
            preferences_lock: Default::default(),
        })
    }

    pub(super) fn lease(&self, bin: &Path) -> Result<Lease> {
        // Packages::remove holds this same lock from validation through rename.
        let _operation = lock(&self.operation)?;
        let bin = self.verified_bin(bin)?;
        let packages = self.owner.path.join(MkCert::DIRECTORY);
        if bin.starts_with(&packages) && !Packages::<MkCert>::owned_bin(&packages, &bin) {
            return Err(Error::new("ownership", "The mkcert installation changed"));
        }
        *lock(&self.active)?.entry(bin.clone()).or_default() += 1;
        Ok(Lease {
            bin,
            active: Arc::clone(&self.active),
        })
    }

    pub(super) fn verified_bin(&self, bin: &Path) -> Result<PathBuf> {
        let bin = bin.to_path_buf();
        let identity = Fingerprint::read(&bin)?;
        if bin.canonicalize()? != bin || lock(&self.verified)?.get(&bin) != Some(&identity) {
            return Err(Error::new(
                "selection",
                "Refresh the selected mkcert installation",
            ));
        }
        Ok(bin)
    }

    pub(super) fn shutdown(&self) -> Result<()> {
        self.packages.transfer.shutdown(Duration::from_secs(5))
    }
}

pub(super) fn parse(output: Output) -> Result<String> {
    static VERSION: LazyLock<std::result::Result<regex::Regex, regex::Error>> =
        LazyLock::new(|| regex::Regex::new(r"v([0-9]+(?:\.[0-9]+){1,4})"));
    let version = VERSION.as_ref().map_err(|e| Error::new("version", e))?;
    let text = String::from_utf8_lossy(&output.stdout);
    let err = String::from_utf8_lossy(&output.stderr);
    if output.status.success()
        && let Some(value) = version.captures(&text).or_else(|| version.captures(&err))
        && version_components(&value[1]).is_some()
    {
        return Ok(value[1].to_owned());
    }
    let reason = if err.trim().is_empty() {
        text.trim()
    } else {
        err.trim()
    };
    Err(Error::new(
        "version",
        format!(
            "mkcert --version ({}): {}",
            output.status,
            reason.chars().take(256).collect::<String>()
        ),
    ))
}

impl InstallationProvider for Provider {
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
        let layout = DiscoveryLayout {
            name: "mkcert",
            formula: "mkcert",
            alternatives: &[],
            system_roots: &[],
        };
        let packages = self.owner.path.join("packages");
        let mut identities = BTreeMap::new();
        let mut report = InstallationScan::default();
        for row in discover_with_layout(
            layout,
            Some(&packages),
            dirs,
            &permit,
            &self.environment,
            batch,
        )? {
            if (row.source == "PoC" || row.bin.starts_with(&packages))
                && !Packages::<MkCert>::owned_bin(&packages, &row.bin)
            {
                continue;
            }
            let version = self
                .cache
                .probe_with_fingerprint(
                    &row.bin,
                    "mkcert/--version/1",
                    || permit.check(),
                    |v: &String| version_components(v).is_some(),
                    |bin| {
                        let mut command = Command::new(bin);
                        command
                            .env_clear()
                            .env("PATH", "/usr/bin:/bin")
                            .env("HOME", &self.owner.path)
                            .arg("--version");
                        if let Some(parent) = bin.parent() {
                            command.current_dir(parent);
                        }
                        parse(permit.command_output(&mut command, Duration::from_secs(6))?)
                    },
                )
                .map(|(version, identity)| {
                    identities.insert(row.bin.clone(), identity);
                    version
                });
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
        *verified = identities;
        Ok(report)
    }
}

impl VersionPreferencesProvider for Provider {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }

    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _guard = lock(&self.preferences_lock)?;
        version_preferences::save(&self.owner.path, value, |bin| {
            self.verified_bin(bin).map(|_| true)
        })
    }
}

impl VersionProvider for Provider {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.packages.catalog(&self.owner)
    }
    fn install(&self, version: &str) -> Result<Progress> {
        self.packages.install(&self.owner, version)
    }
    fn progress(&self) -> Result<Progress> {
        self.packages.transfer.snapshot()
    }
    fn cancel(&self) -> Result<Progress> {
        self.packages.transfer.cancel()
    }
    fn requires_delete_phrase(&self) -> bool {
        true
    }
    fn uninstall(&self, _: &str) -> Result<()> {
        Err(Error::new(
            "ownership",
            "Confirm the selected MkCert installation",
        ))
    }
    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let Some(token) = identity.filter(|v| !v.is_empty()) else {
            return self.uninstall(version).map(|_| None);
        };
        self.packages.remove(
            &self.owner,
            &self.operation,
            version,
            Some(token),
            |dir, _| {
                if lock(&self.active)?.contains_key(&dir.join(MkCert::EXECUTABLE)) {
                    return Err(Error::new("busy", "This mkcert installation is in use"));
                }
                Ok(())
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt};

    #[test]
    fn removal_waits_for_the_last_lease_of_that_installation_only() {
        use flyenv_core::download::managed_zip::RECEIPT;
        use std::os::unix::fs::MetadataExt;

        let root = tempfile::tempdir().unwrap();
        let provider = Provider::new(
            root.path(),
            Arc::new(VersionCache::new(root.path().join("cache"))),
            Arc::default(),
        )
        .unwrap();
        let fixture = |version: &str| {
            let dir = provider
                .owner
                .path
                .join(MkCert::DIRECTORY)
                .join(MkCert::dirname(version));
            fs::create_dir_all(&dir).unwrap();
            let bin = dir.join(MkCert::EXECUTABLE);
            fs::write(&bin, format!("#!/bin/sh\necho v{version}\n")).unwrap();
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
            let meta = dir.metadata().unwrap();
            let receipt = serde_json::json!({
                "url": MkCert::url(version),
                "directory": [meta.dev(), meta.ino()],
                "executable": Fingerprint::read(&bin).unwrap(),
                "sha256": "1".repeat(64)
            });
            fs::write(dir.join(RECEIPT), receipt.to_string()).unwrap();
            let identity = provider
                .packages
                .inspect_release(&provider.owner, version)
                .unwrap()
                .unwrap();
            (bin, identity)
        };
        let (bin, token) = fixture("1.4.4");
        let (other, other_token) = fixture("1.3.0");
        assert!(provider.lease(&bin).is_err());
        provider.scan(&[]).unwrap();
        let first = provider.lease(&bin).unwrap();
        let second = provider.lease(&bin).unwrap();
        let remove = || provider.uninstall_confirmed("1.4.4", Some(&token));
        assert_eq!(remove().unwrap_err().code, "busy");
        provider
            .uninstall_confirmed("1.3.0", Some(&other_token))
            .unwrap();
        assert!(!other.exists());
        drop(first);
        assert_eq!(remove().unwrap_err().code, "busy");
        assert!(bin.is_file());
        drop(second);
        remove().unwrap();
        assert!(!bin.exists());
        assert!(provider.lease(&bin).is_err());
    }

    #[test]
    fn caches_only_verified_versions_and_rejects_replaced_binaries() {
        let root = tempfile::tempdir().unwrap();
        let external = tempfile::tempdir().unwrap();
        let dir = external.path().canonicalize().unwrap();
        let bin = dir.join("mkcert");
        let provider = Provider::new(
            root.path(),
            Arc::new(VersionCache::new(root.path().join("cache"))),
            Arc::default(),
        )
        .unwrap();
        fs::write(
            &bin,
            r#"#!/bin/sh
echo "$*" >> calls
if test -f broken; then echo "bad install" >&2; exit 1; fi
echo "v1.4.4" >&2
"#,
        )
        .unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        let scan = || {
            provider
                .scan_report_in_batch(std::slice::from_ref(&dir), &Default::default())
                .unwrap()
        };
        fs::write(dir.join("broken"), "").unwrap();
        assert!(scan().issues.iter().any(|item| item.bin == bin));
        assert!(provider.verified_bin(&bin).is_err());
        fs::remove_file(dir.join("broken")).unwrap();
        for _ in 0..2 {
            assert!(
                scan()
                    .items
                    .iter()
                    .any(|item| item.bin == bin && item.version == "1.4.4")
            );
            assert_eq!(provider.verified_bin(&bin).unwrap(), bin);
        }
        assert_eq!(
            fs::read_to_string(dir.join("calls")).unwrap(),
            "--version\n--version\n"
        );
        let replacement = dir.join("replacement");
        fs::write(&replacement, "#!/bin/sh\necho v2.3.4.5.6\n").unwrap();
        fs::set_permissions(&replacement, fs::Permissions::from_mode(0o755)).unwrap();
        fs::rename(replacement, &bin).unwrap();
        assert!(provider.verified_bin(&bin).is_err());
        assert!(provider.lease(&bin).is_err());
        assert!(
            scan()
                .items
                .iter()
                .any(|item| item.bin == bin && item.version == "2.3.4.5.6")
        );
        provider.shutdown().unwrap();
    }
}
