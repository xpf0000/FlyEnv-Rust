//! macOS Cloudflared discovery, official releases and client leases.
#![cfg(target_os = "macos")]

mod discovery;
mod releases;
use flyenv_module_api::package_catalog::{BrewLookup, CatalogSpec};

use flyenv_core::{
    download::{Progress, managed_zip::Packages},
    version_preferences,
};
use flyenv_module_api::{
    download::ReleaseInfo,
    module::{InstallationProvider, ModuleManifest, SoftwareModule, VersionProvider},
    preferences::{VersionPreferences, VersionPreferencesProvider},
};
use flyenv_platform::{
    discovery_env::DiscoveryEnvironment,
    scan::ScanControl,
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, Weak},
    time::Duration,
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "cloudflared",
    capabilities: &["installations", "versions", "packageCatalog"],
};

/// Keep this alive from validation through confirmed process exit.
/// Refreshing scans cannot invalidate an in-flight lease or authorize a replacement.
pub struct ClientLease {
    bin: PathBuf,
    fingerprint: Fingerprint,
    _active: Arc<()>,
}

impl ClientLease {
    pub fn validate(&self) -> Result<()> {
        if self.bin.canonicalize().ok().as_ref() != Some(&self.bin)
            || Fingerprint::read(&self.bin).ok().as_ref() != Some(&self.fingerprint)
        {
            return Err(Error::new(
                "selection",
                "The Cloudflared executable changed. Refresh installed versions.",
            ));
        }
        Ok(())
    }
}

pub struct CloudflaredModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    packages: Packages<releases::CloudflaredRelease>,
    verified: Mutex<BTreeMap<PathBuf, discovery::Installed>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    leases: Mutex<BTreeMap<PathBuf, Weak<()>>>,
}

impl CloudflaredModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, MANIFEST.type_flag)?;
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            cache,
            environment,
            scans: Default::default(),
            packages: Default::default(),
            verified: Default::default(),
            files: Default::default(),
            operation: Default::default(),
            leases: Default::default(),
        })
    }

    fn verified_installation(&self, bin: &Path) -> Result<discovery::Installed> {
        let verified = lock(&self.verified)?;
        let installation = verified
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified Cloudflared installation"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&installation.fingerprint)
        {
            return Err(Error::new(
                "selection",
                "The Cloudflared executable changed. Refresh installed versions.",
            ));
        }
        Ok(installation.clone())
    }

    pub fn lease(&self, bin: &Path) -> Result<ClientLease> {
        let _operation = lock(&self.operation)?;
        let installation = self.verified_installation(bin)?;
        let mut leases = lock(&self.leases)?;
        leases.retain(|_, v| v.strong_count() > 0);
        let token = leases.entry(bin.into()).or_default();
        let active = token.upgrade().unwrap_or_default();
        *token = Arc::downgrade(&active);
        Ok(ClientLease {
            bin: bin.into(),
            fingerprint: installation.fingerprint,
            _active: active,
        })
    }

    fn check_removable(&self, directory: &Path) -> Result<()> {
        if lock(&self.leases)?
            .iter()
            .any(|(bin, active)| bin.starts_with(directory) && active.strong_count() > 0)
        {
            return Err(Error::new(
                "running",
                "Stop tunnels using this Cloudflared version first",
            ));
        }
        Ok(())
    }

    fn remove(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        self.packages.remove(
            &self.owner,
            &self.operation,
            version,
            identity,
            |directory, _| self.check_removable(directory),
        )
    }
}

impl SoftwareModule for CloudflaredModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(self)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }

    fn package_catalog(&self) -> Option<CatalogSpec> {
        Some(CatalogSpec {
            package: "cloudflared",
            port_package: None,
            brew_lookup: BrewLookup::Direct,
            row_actions: lock(&self.leases).is_ok_and(|leases| {
                !leases.iter().any(|(path, active)| {
                    active.strong_count() > 0
                        && path.ancestors().any(|p| p.ends_with("Cellar/cloudflared"))
                })
            }),
            official_brew: None,
            port_description: "",
            port_version: None,
            port_companions: None,
        })
    }

    fn shutdown(&self) -> Result<()> {
        self.packages.transfer.shutdown(Duration::from_secs(5))
    }
}

impl Drop for CloudflaredModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

impl VersionPreferencesProvider for CloudflaredModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }

    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        version_preferences::save(&self.owner.path, value, |path| {
            self.verified_installation(path).map(|_| true)
        })
    }
}

impl VersionProvider for CloudflaredModule {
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

    fn uninstall(&self, version: &str) -> Result<()> {
        match self.remove(version, None)? {
            Some(warning) => Err(Error::new("cleanup", warning)),
            None => Ok(()),
        }
    }

    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let identity = identity
            .ok_or_else(|| Error::new("ownership", "Refresh the release before removal"))?;
        self.remove(version, Some(identity))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flyenv_core::download::managed_zip::{Publisher, RECEIPT};
    use flyenv_module_api::package_catalog::PackageSource;
    use releases::CloudflaredRelease;
    use std::os::unix::fs::MetadataExt;

    fn fixture(root: &Path) -> Result<CloudflaredModule> {
        CloudflaredModule::new(
            root,
            Arc::new(VersionCache::new(root.into())),
            Arc::default(),
        )
    }

    // This fixture simulates a successful scan without starting any processes.
    fn record(module: &CloudflaredModule, bin: &Path) -> Result<()> {
        fs::create_dir_all(bin.parent().unwrap())?;
        fs::write(bin, "fixture")?;
        fs::set_permissions(bin, fs::Permissions::from_mode(0o755))?;
        lock(&module.verified)?.insert(
            bin.to_owned(),
            discovery::Installed {
                version: "2026.12.0".into(),
                fingerprint: Fingerprint::read(bin)?,
            },
        );
        Ok(())
    }

    #[test]
    fn reference_counted_lease_survives_rescan_and_blocks_only_its_release() -> Result<()> {
        let root = tempfile::tempdir()?;
        let module = fixture(root.path())?;
        let version = "2026.12.0";
        let dir = module
            .owner
            .path
            .join("packages")
            .join(CloudflaredRelease::dirname(version));
        let bin = dir.join("cloudflared");
        assert!(module.lease(&bin).is_err());
        record(&module, &bin)?;
        let meta = dir.metadata()?;
        let receipt = serde_json::json!({
            "url":CloudflaredRelease::url(version),"sha256":"0".repeat(64),
            "directory":[meta.dev(),meta.ino()],"executable":Fingerprint::read(&bin)?,
        });
        fs::write(dir.join(RECEIPT), receipt.to_string())?;
        let token = module
            .packages
            .inspect_release(&module.owner, version)?
            .unwrap();
        let first = module.lease(&bin)?;
        let second = module.lease(&bin)?;
        lock(&module.verified)?.clear();
        first.validate()?;
        assert!(module.lease(&bin).is_err());
        module.check_removable(&module.owner.path.join("packages/cloudflared-2026.11.2"))?;
        assert_eq!(
            module
                .uninstall_confirmed(version, Some(&token))
                .unwrap_err()
                .code,
            "running"
        );
        drop(first);
        assert_eq!(module.uninstall(version).unwrap_err().code, "running");
        assert!(bin.exists());
        drop(second);
        assert!(module.uninstall_confirmed(version, Some("stale")).is_err());
        module.uninstall_confirmed(version, Some(&token))?;
        assert!(!bin.exists());
        Ok(())
    }

    #[test]
    fn brew_actions_follow_leases_and_replacement_is_not_trusted() -> Result<()> {
        let root = tempfile::tempdir()?;
        let module = fixture(root.path())?;
        let bin = root
            .path()
            .canonicalize()?
            .join("Cellar/cloudflared/2026.12.0/bin/cloudflared");
        record(&module, &bin)?;
        let spec = module.package_catalog().unwrap();
        assert!(spec.supports(PackageSource::Brew) && spec.row_actions);
        assert!(!spec.supports(PackageSource::Port));
        assert!(module.service().is_none() && module.config().is_none() && module.logs().is_none());
        let lease = module.lease(&bin)?;
        assert!(!module.package_catalog().unwrap().row_actions);
        fs::rename(&bin, bin.with_extension("old"))?;
        fs::write(&bin, "fixture")?;
        assert!(lease.validate().is_err());
        assert!(module.check_command_target(&bin).is_err());
        assert!(module.lease(&bin).is_err());
        drop(lease);
        assert!(module.package_catalog().unwrap().row_actions);
        Ok(())
    }
}
