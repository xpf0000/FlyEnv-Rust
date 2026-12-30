//! macOS RustFS discovery, official packages and per-installation object storage.
#![cfg(target_os = "macos")]

mod discovery;
mod document;
mod releases;
mod service;
mod settings;
mod storage;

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
    type_flag: "rustfs",
    capabilities: &["installations", "service", "config", "logs", "versions"],
};

pub struct RustFsModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    packages: Packages<releases::RustFsRelease>,
    verified: Mutex<BTreeMap<PathBuf, discovery::Installed>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    runtime: Mutex<Option<service::Runtime>>,
}

impl RustFsModule {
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
            service: Default::default(),
            runtime: Default::default(),
        })
    }

    fn verified_installation(&self, bin: &Path) -> Result<discovery::Installed> {
        let verified = lock(&self.verified)?;
        let installation = verified
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified RustFS installation"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&installation.fingerprint)
        {
            return Err(Error::new(
                "selection",
                "The RustFS executable changed. Refresh installed versions.",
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
                            "Stop RustFS before removing this version",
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

impl SoftwareModule for RustFsModule {
    fn managed_files(
        &self,
        version: Option<&str>,
        _bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let root = &self.owner.path;
        if !logs {
            return Ok(vec![(
                document::CONFIG.into(),
                flyenv_core::user_config::server_config_path(root, document::CONFIG)?,
            )]);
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
                let path = self.launch_log(&version, channel);
                (format!("rustfs-{version}-start-{channel}.log"), path)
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

    fn service_data_directory(&self, bin: &Path) -> Result<PathBuf> {
        self.storage_directory(bin)
    }

    fn picked_service_data_directory(&self, bin: &Path, path: &Path) -> Result<PathBuf> {
        self.set_storage_directory(bin, path)
    }

    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Empty {}
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Target {
            bin: PathBuf,
        }
        vec![
            ModuleOperation::new("getDataDir", |target: Target| {
                self.display_directory(&target.bin)
            }),
            ModuleOperation::new("webUrl", |_: Empty| self.web_url()),
        ]
    }

    fn shutdown(&self) -> Result<()> {
        let transfer = self.packages.transfer.shutdown(Duration::from_secs(5));
        let _operation = lock(&self.operation)?;
        self.stop_service(ServiceAction::Stop)?;
        transfer
    }
}

impl Drop for RustFsModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

impl RustFsModule {
    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        version_preferences::runtime(&self.owner.path)
            .with_versions(&self.verified, |row| &row.version)
    }
}

impl VersionPreferencesProvider for RustFsModule {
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

impl VersionProvider for RustFsModule {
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

#[test]
fn managed_files_rustfs_are_read_only() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let home = temp.path().canonicalize()?;
    let module = RustFsModule::new(
        &home,
        Arc::new(VersionCache::new(home.join("versions"))),
        Default::default(),
    )?;
    let root = &module.owner.path;
    let expected = ["rustfs.conf"].map(|p| root.join(p));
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
            format!("rustfs-1.2.3-start-{s}.log"),
            root.join(format!("rustfs-1.2.3-start-{s}.log"))
        ))
    );
    assert!(logs.iter().all(|(_, p)| !p.exists()));
    Ok(())
}
