//! macOS ZincSearch discovery, official releases and owned search indexes.
#![cfg(target_os = "macos")]

mod discovery;
mod document;
mod releases;
mod service;
mod settings;

use flyenv_core::{
    download::{Progress, managed_zip::Packages},
    service::OwnedService,
    version_preferences,
};
use flyenv_module_api::{
    download::ReleaseInfo,
    module::{
        ConfigProvider, InstallationProvider, LogProvider, ModuleManifest, ModuleOperation,
        ServiceProvider, SoftwareModule, VersionProvider,
    },
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::ServiceAction,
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
    sync::{Arc, Mutex},
    time::Duration,
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "zincsearch",
    capabilities: &["installations", "service", "config", "logs", "versions"],
};

pub struct ZincSearchModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    packages: Packages<releases::ZincRelease>,
    verified: Mutex<BTreeMap<PathBuf, discovery::Installed>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    runtime: Mutex<Option<service::Runtime>>,
}

impl ZincSearchModule {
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
            packages: Packages::per_version(),
            verified: Default::default(),
            files: Default::default(),
            operation: Default::default(),
            service: Default::default(),
            runtime: Default::default(),
        })
    }

    fn verified_installation(&self, bin: &Path) -> Result<discovery::Installed> {
        let verified = lock(&self.verified)?;
        let installation = verified
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified ZincSearch installation"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&installation.fingerprint)
        {
            return Err(Error::new(
                "selection",
                "The ZincSearch executable changed. Refresh installed versions.",
            ));
        }
        Ok(installation.clone())
    }

    fn selected_installation(&self) -> Result<Option<discovery::Installed>> {
        let selected = self.get_preferences()?.selected;
        if selected.is_empty() {
            return Ok(None);
        }
        self.verified_installation(Path::new(&selected)).map(Some)
    }

    fn remove(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        self.packages.remove(
            &self.owner,
            &self.operation,
            version,
            identity,
            |dir, verify| {
                flyenv_core::download::managed_zip::stop_owned_service(
                    dir,
                    identity,
                    self.status()?,
                    verify,
                    || self.stop_service(ServiceAction::Stop).map(|_| ()),
                )
            },
        )
    }
}

impl SoftwareModule for ZincSearchModule {
    fn managed_files(
        &self,
        version: Option<&str>,
        _bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let root = &self.files_root()?;
        if !logs {
            return Ok([document::ENV_FILE, document::DEFAULT_FILE]
                .into_iter()
                .map(|name| (name.into(), root.join(name)))
                .collect());
        }
        let Some(version) =
            version.filter(|v| !v.trim().is_empty() && !v.contains(['/', '\\', '\0']))
        else {
            return Ok(Vec::new());
        };
        let version = version.trim().replace(' ', "");

        Ok(["out", "error"]
            .into_iter()
            .map(|channel| {
                let path = Self::launch_log(root, &version, channel);
                (format!("start-{channel}"), path)
            })
            .collect())
    }
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn service(&self) -> Option<&dyn ServiceProvider> {
        Some(self)
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(self)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }

    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Empty {}
        let mut operations = vec![ModuleOperation::new("webUrl", |_: Empty| self.web_url())];
        operations.extend(self.packages.transfer_operations(&self.owner));
        operations
    }

    fn shutdown(&self) -> Result<()> {
        let transfer = self.packages.shutdown_transfers(Duration::from_secs(5));
        let _operation = lock(&self.operation)?;
        // Keep waiting for index closure when the host itself is leaving.
        self.stop_with_timeout(ServiceAction::Stop, std::time::Duration::from_secs(65))?;
        transfer
    }
}

impl Drop for ZincSearchModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

impl ZincSearchModule {
    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        version_preferences::runtime(&self.owner.path)
            .with_versions(&self.verified, |row| &row.version)
    }
}

impl VersionPreferencesProvider for ZincSearchModule {
    fn versioned_notes(&self) -> bool {
        true
    }

    fn get_preferences(&self) -> Result<VersionPreferences> {
        self.desktop_preferences().read()
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        self.desktop_preferences().save(value, |path| {
            Ok((
                self.verified_installation(path)?.version,
                version_preferences::installation_directory(path).to_owned(),
            ))
        })
    }
}

impl VersionProvider for ZincSearchModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.packages.catalog(&self.owner)
    }
    fn removal_identity(&self, version: &str) -> Result<Option<String>> {
        self.packages.removal_identity(&self.owner, version)
    }
    fn install(&self, version: &str) -> Result<Progress> {
        self.packages.install(&self.owner, version)
    }
    fn progress(&self) -> Result<Progress> {
        self.packages.transfer_for(None)?.snapshot()
    }
    fn progress_for(&self, version: &str) -> Result<Progress> {
        self.packages.transfer_for(Some(version))?.snapshot()
    }
    fn cancel(&self) -> Result<Progress> {
        self.packages.transfer_for(None)?.cancel()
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

#[test]
fn managed_files_zincsearch_are_read_only() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let home = temp.path().canonicalize()?;
    let module = ZincSearchModule::new(
        &home,
        Arc::new(VersionCache::new(home.join("versions"))),
        Default::default(),
    )?;
    let root = &module.owner.path;
    let expected = ["zincsearch.env", "zincsearch.env.default"].map(|p| root.join(p));
    for file in &expected {
        if file.exists() {
            std::fs::remove_file(file)?;
        }
    }
    let files = module.managed_files(None, None, false)?;
    assert_eq!(
        files.into_iter().map(|(_, p)| p).collect::<Vec<_>>(),
        expected
    );
    assert!(expected.iter().all(|p| !p.exists()));
    assert!(module.managed_files(None, None, true)?.is_empty());
    assert!(module.managed_files(Some("../1.2"), None, true)?.is_empty());
    let logs = module.managed_files(Some(" 1.2.3 "), None, true)?;
    assert_eq!(
        logs,
        ["out", "error"].map(|s| (
            format!("start-{s}"),
            root.join(format!("zincsearch-1.2.3-start-{s}.log"))
        ))
    );
    assert!(logs.iter().all(|(_, p)| !p.exists()));
    Ok(())
}
