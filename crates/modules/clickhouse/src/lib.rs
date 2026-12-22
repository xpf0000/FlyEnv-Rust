//! ClickHouse's macOS service and companion share the app's process supervision.
#![cfg(target_os = "macos")]

mod discovery;
mod document;
mod panel;
mod panel_release;
mod releases;
mod service;

use flyenv_core::{
    download::{Progress, managed_zip},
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
    service::{Phase, ServiceAction},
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
    type_flag: "clickhouse",
    capabilities: &["installations", "service", "config", "logs", "versions"],
};

type Packages = managed_zip::Packages<releases::ClickHouseRelease>;

pub struct ClickHouseModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    packages: Packages,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
    files: Mutex<()>,
    data_dirs: Mutex<BTreeMap<PathBuf, (u64, u64)>>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    runtime: Mutex<Option<service::Runtime>>,
    panel: panel::Panel,
}

impl ClickHouseModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "clickhouse")?;
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        let panel = panel::Panel::new(&owner)?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            cache,
            environment,
            panel,
            scans: Default::default(),
            packages: Default::default(),
            verified: Default::default(),
            files: Default::default(),
            data_dirs: Default::default(),
            operation: Default::default(),
            service: Default::default(),
            runtime: Default::default(),
        })
    }

    fn verified_installation(&self, bin: &Path) -> Result<discovery::Install> {
        let rows = lock(&self.verified)?;
        let expected = rows
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified ClickHouse installation"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&expected.identity)
        {
            return Err(Error::new(
                "selection",
                format!(
                    "ClickHouse {} changed. Refresh installed versions.",
                    expected.version
                ),
            ));
        }
        Ok(expected.clone())
    }

    fn remove_package(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        self.packages.remove(
            &self.owner,
            &self.operation,
            version,
            identity,
            |dir, verify| {
                let active = self.status()?;
                if matches!(
                    active.state,
                    Phase::Starting | Phase::Running | Phase::Stopping
                ) && active.bin.as_ref().is_some_and(|bin| bin.starts_with(dir))
                {
                    if active.state != Phase::Running || identity.is_none() {
                        return Err(Error::new(
                            "running",
                            "Stop this ClickHouse installation before removing it",
                        ));
                    }
                    verify()?;
                    self.stop_panel()?;
                    self.stop_server(ServiceAction::Stop)?;
                }
                Ok(())
            },
        )
    }
}

impl SoftwareModule for ClickHouseModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn service(&self) -> Option<&dyn ServiceProvider> {
        Some(self)
    }
    fn managed_files(
        &self,
        _version: Option<&str>,
        _bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        Ok(self.file_inventory(logs))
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
        vec![ModuleOperation::new("openPanel", |_: Empty| {
            self.open_panel()
        })]
    }
    fn shutdown(&self) -> Result<()> {
        let package = self.packages.transfer.shutdown(Duration::from_secs(5));
        let panel = self.stop_panel();
        let server = self.stop_server(ServiceAction::Stop);
        package.and(panel).and(server.map(|_| ()))
    }
}

impl Drop for ClickHouseModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

impl VersionPreferencesProvider for ClickHouseModule {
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

impl VersionProvider for ClickHouseModule {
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
        if let Some(warning) = self.remove_package(version, None)? {
            Err(Error::new("cleanup", warning))
        } else {
            Ok(())
        }
    }
    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let identity = identity.ok_or_else(|| {
            Error::new("ownership", "Refresh the ClickHouse release before removal")
        })?;
        self.remove_package(version, Some(identity))
    }
}
