//! Installed MinIO engines with one owned service and versioned databases.
#![cfg(unix)]
mod discovery;
mod document;
use flyenv_core::service_output as output;
mod readiness;
mod releases;
mod service;
mod settings;
mod storage;

use flyenv_core::{
    download::{
        Progress,
        managed_zip::{Packages, Publisher},
    },
    service::OwnedService,
    version_preferences,
};

use flyenv_module_api::{
    download::ReleaseInfo,
    module::{
        CheckProvider, ConfigProvider, InstallationProvider, LogProvider, ModuleManifest,
        ModuleOperation, ServiceProvider, SoftwareModule, VersionProvider,
    },
    package_catalog::{BrewLookup, CatalogSpec},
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
    type_flag: "minio",
    capabilities: &[
        "installations",
        "service",
        "check",
        "config",
        "logs",
        "versions",
        "packageCatalog",
    ],
};
pub struct MinioModule {
    packages: Packages<releases::MinioRelease>,
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
    picked: Mutex<Option<storage::Grant>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    runtime: Mutex<Option<Arc<service::Plan>>>,
    output: Mutex<Option<output::Capture>>,
}

impl MinioModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "minio")?;
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        for name in ["runtime", "home", "volumes"] {
            owner.create_subdirectory(Path::new(name))?;
        }
        // On the desktop, resolve any per-bin storage choice before creating
        // the default. Keep the original checks on pre-existing directories.
        let data = owner.path.join("data");
        if !flyenv_platform::paths::is_desktop_profile(root)
            || data.is_symlink()
            || data.try_exists()?
        {
            owner.create_subdirectory(Path::new("data"))?;
        }
        document::initialize(&owner.path)?;
        owner.mark_initialized()?;
        Ok(Self {
            packages: Default::default(),
            owner,
            cache,
            environment,
            scans: Default::default(),
            verified: Default::default(),
            picked: Default::default(),
            files: Default::default(),
            operation: Default::default(),
            service: Default::default(),
            runtime: Default::default(),
            output: Default::default(),
        })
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
                        return Err(Error::new("running", "Stop MinIO before removal"));
                    }
                    verify()?;
                    self.stop(ServiceAction::Stop)?;
                }
                Ok(())
            },
        )
    }
    fn verified_version(&self, bin: &Path) -> Result<String> {
        let rows = lock(&self.verified)?;
        let install = rows
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified MinIO installation"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&install.identity)
        {
            return Err(Error::new(
                "selection",
                "The MinIO executable changed; refresh installed versions",
            ));
        }
        Ok(install.version.clone())
    }
}
impl MinioModule {
    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        version_preferences::runtime(&self.owner.path)
            .with_versions(&self.verified, |row| &row.version)
    }
}

impl VersionPreferencesProvider for MinioModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        self.desktop_preferences().read()
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        self.desktop_preferences().save(value, |path| {
            Ok((
                self.verified_version(path)?,
                version_preferences::installation_directory(path).to_owned(),
            ))
        })
    }
}
impl SoftwareModule for MinioModule {
    fn managed_files(
        &self,
        version: Option<&str>,
        _bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let root = &self.owner.path;
        if !logs {
            return Ok(vec![(
                "minio.conf".into(),
                flyenv_core::user_config::server_config_path(root, "minio.conf")?,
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
                let path = self.log_name(&version, channel);
                (format!("start-{channel}"), path)
            })
            .collect())
    }
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(self)
    }
    fn package_catalog(&self) -> Option<CatalogSpec> {
        Some(CatalogSpec {
            package: "minio",
            port_package: None,
            brew_lookup: BrewLookup::Direct,
            row_actions: true,
            official_brew: None,
            port_description: "",
            port_version: None,
            port_companions: None,
        })
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }
    fn check_provider(&self) -> Option<&dyn CheckProvider> {
        Some(self)
    }
    fn service(&self) -> Option<&dyn ServiceProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn picked_service_data_directory(&self, bin: &Path, path: &Path) -> Result<PathBuf> {
        self.pick_storage(bin, path)
    }
    fn service_data_directory(&self, bin: &Path) -> Result<PathBuf> {
        let _guard = lock(&self.files)?;
        self.selected_path(bin)
    }
    fn console_credential(&self, generation: u64, secret: bool) -> Result<String> {
        self.with_console(Some(generation), |_, settings| {
            if secret {
                settings.password.clone()
            } else {
                settings.user.clone()
            }
        })?
        .ok_or_else(|| Error::new("console", "The MinIO Console is not running"))
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Empty {}
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Selected {
            bin: PathBuf,
        }
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Picked {
            bin: PathBuf,
            path: PathBuf,
        }
        vec![
            ModuleOperation::new("storage", |p: Selected| self.storage(&p.bin)),
            ModuleOperation::new("setStorage", |p: Picked| self.set_storage(&p.bin, &p.path)),
            ModuleOperation::new("cancelStorage", |p: Picked| {
                self.cancel_storage(&p.bin, &p.path)
            }),
            ModuleOperation::new("consoleUrl", |_: Empty| self.web_url()),
        ]
    }
    fn shutdown(&self) -> Result<()> {
        let transfer = self.packages.transfer.shutdown(Duration::from_secs(5));
        let _guard = lock(&self.operation)?;
        self.stop(flyenv_module_api::service::ServiceAction::Stop)
            .and(transfer)
    }
}
impl Drop for MinioModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

impl VersionProvider for MinioModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        if !cfg!(target_os = "macos") {
            return Err(Error::new("unsupported_capability", "macOS releases"));
        }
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
        let identity = identity
            .ok_or_else(|| Error::new("ownership", "Refresh the MinIO release before removal"))?;
        self.remove_package(version, Some(identity))
    }
}

#[test]
fn managed_files_minio_are_read_only() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let home = temp.path().canonicalize()?;
    let module = MinioModule::new(
        &home,
        Arc::new(VersionCache::new(home.join("versions"))),
        Default::default(),
    )?;
    let root = &module.owner.path;
    let expected = ["minio.conf"].map(|p| root.join(p));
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
    let logs = module.managed_files(Some(" RELEASE.2025-09-07T16-13-09Z "), None, true)?;
    assert_eq!(
        logs,
        ["out", "error"].map(|s| (
            format!("start-{s}"),
            root.join(format!("minio-RELEASE.2025-09-07T16-13-09Z-start-{s}.log"))
        ))
    );
    assert!(logs.iter().all(|(_, p)| !p.exists()));
    Ok(())
}
