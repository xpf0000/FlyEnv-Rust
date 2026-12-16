//! macOS CLIProxyAPI discovery, official releases and owned service.
#![cfg(target_os = "macos")]

mod discovery;
mod document;
mod releases;
mod service;
use flyenv_module_api::package_catalog::{BrewLookup, CatalogSpec};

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
    type_flag: "cliproxyapi",
    capabilities: &[
        "installations",
        "service",
        "config",
        "logs",
        "versions",
        "packageCatalog",
    ],
};

pub struct CliProxyApiModule {
    owner: ManagedDirectory,
    chinese: Arc<dyn Fn() -> Result<bool> + Send + Sync>,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    packages: Packages<releases::CliProxyApiRelease>,
    verified: Mutex<BTreeMap<PathBuf, discovery::Installed>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    runtime: Mutex<Option<service::Runtime>>,
}

impl CliProxyApiModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
        chinese: Arc<dyn Fn() -> Result<bool> + Send + Sync>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, MANIFEST.type_flag)?;
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            chinese,
            cache,
            environment,
            scans: Default::default(),
            packages: Default::default(),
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
            .ok_or_else(|| Error::new("selection", "Select a verified CLIProxyAPI installation"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&installation.fingerprint)
        {
            return Err(Error::new(
                "selection",
                "The CLIProxyAPI executable changed. Refresh installed versions.",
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
            |directory, verify| {
                let active = self.status()?;
                if matches!(
                    active.state,
                    Phase::Starting | Phase::Running | Phase::Stopping
                ) && active
                    .bin
                    .as_ref()
                    .is_some_and(|bin| bin.starts_with(directory))
                {
                    if active.state != Phase::Running || identity.is_none() {
                        return Err(Error::new(
                            "running",
                            "Stop CLIProxyAPI before removing this version",
                        ));
                    }
                    verify()?;
                    self.stop_service(ServiceAction::Stop)?;
                }
                Ok(())
            },
        )
    }
}

impl SoftwareModule for CliProxyApiModule {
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
        version: Option<&str>,
        _bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        if !logs {
            return ["config", "config.default", "env"]
                .into_iter()
                .map(|name| {
                    Ok((
                        name.into(),
                        self.owner.path.join(document::file_name(name)?),
                    ))
                })
                .collect();
        }
        let version = version.unwrap_or_default().trim().replace(' ', "");
        if version.is_empty() {
            return Ok(Vec::new());
        }
        if version.contains(['/', '\\']) || version.chars().any(char::is_control) {
            return Err(Error::new("argument", "Invalid CLIProxyAPI version"));
        }
        Ok(vec![
            ("start-out".into(), self.launch_log(&version, "out")),
            ("start-error".into(), self.launch_log(&version, "error")),
        ])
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

    fn package_catalog(&self) -> Option<CatalogSpec> {
        Some(CatalogSpec {
            package: "cliproxyapi",
            port_package: None,
            brew_lookup: BrewLookup::Direct,
            row_actions: true,
            official_brew: None,
            port_description: "",
            port_version: None,
            port_companions: None,
        })
    }

    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Empty {}
        vec![ModuleOperation::new("webUrl", |_: Empty| self.web_url())]
    }

    fn shutdown(&self) -> Result<()> {
        let transfer = self.packages.transfer.shutdown(Duration::from_secs(5));
        let _operation = lock(&self.operation)?;
        self.stop_service(ServiceAction::Stop)?;
        transfer
    }
}

impl Drop for CliProxyApiModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

impl VersionPreferencesProvider for CliProxyApiModule {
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

impl VersionProvider for CliProxyApiModule {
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
mod tests;
