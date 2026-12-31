//! A supervised single-server Consul agent for installed releases.
#![cfg(any(unix, windows))]
#[cfg(unix)]
mod catalog;
mod discovery;
mod document;
mod packages;
#[cfg(unix)]
mod permissions;
mod plan;
mod service;
mod settings;
mod storage;

use flyenv_core::{service::OwnedService, version_preferences};
use flyenv_module_api::{
    module::{
        CheckProvider, ConfigProvider, InstallationProvider, LogProvider, ModuleManifest,
        ModuleOperation, ServiceProvider, SoftwareModule, VersionProvider,
    },
    preferences::{VersionPreferences, VersionPreferencesProvider},
};
use flyenv_platform::{
    discovery_env::DiscoveryEnvironment,
    scan::ScanControl,
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

#[cfg(unix)]
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TapState {
    attempted: bool,
}

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "consul",
    capabilities: &[
        "installations",
        "service",
        "check",
        "config",
        "logs",
        "versions",
        #[cfg(unix)]
        "packageCatalog",
        #[cfg(unix)]
        "terminal",
    ],
};
pub struct ConsulModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    packages: packages::Packages,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    runtime: Mutex<Option<service::Runtime>>,
}

impl ConsulModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "consul")?;
        #[cfg(unix)]
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        #[cfg(windows)]
        flyenv_platform::paths::check_profile(&owner.path)?;
        for name in ["runtime", "home"] {
            owner.create_subdirectory(Path::new(name))?;
        }
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            cache,
            environment,
            scans: Default::default(),
            packages: packages::Packages::per_version(),
            verified: Default::default(),
            files: Default::default(),
            operation: Default::default(),
            service: Default::default(),
            runtime: Default::default(),
        })
    }
    fn verified_installation(&self, bin: &Path) -> Result<discovery::Install> {
        let rows = lock(&self.verified)?;
        let install = rows
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified Consul installation"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&install.identity)
        {
            return Err(Error::new(
                "selection",
                "The Consul executable changed; refresh installed versions",
            ));
        }
        Ok(install.clone())
    }
}
impl ConsulModule {
    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        version_preferences::runtime(&self.owner.path)
            .with_versions(&self.verified, |row| &row.version)
    }
}

impl VersionPreferencesProvider for ConsulModule {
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
impl SoftwareModule for ConsulModule {
    fn managed_files(
        &self,
        version: Option<&str>,
        _bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        if logs {
            return Ok(vec![("log".into(), self.log_root()?.join("consul.log"))]);
        }
        let Some(major) = version
            .and_then(|v| v.split('.').next())
            .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
        else {
            return Ok(Vec::new());
        };
        let live = self.config_path(major)?;
        Ok(vec![
            ("config".into(), live.clone()),
            ("default".into(), live.with_extension("default")),
        ])
    }
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    #[cfg(unix)]
    fn package_catalog(&self) -> Option<flyenv_module_api::package_catalog::CatalogSpec> {
        Some(catalog::SPEC)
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
    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(self)
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn picked_service_data_directory(&self, bin: &Path, path: &Path) -> Result<PathBuf> {
        self.set_storage(bin, path)
    }
    fn service_data_directory(&self, bin: &Path) -> Result<PathBuf> {
        Ok(self.storage(bin)?.path)
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Selected {
            bin: PathBuf,
        }
        let mut operations = vec![
            #[cfg(unix)]
            ModuleOperation::new("brewInitiated", |args: TapState| {
                let _guard = lock(&self.files)?;
                catalog::brew_initiated(&self.owner.path, args)
            }),
            ModuleOperation::new("storage", |p: Selected| self.storage(&p.bin)),
            ModuleOperation::new("pendingStorage", |p: Selected| self.pending_storage(&p.bin)),
            ModuleOperation::new("consoleUrl", |p: Selected| self.console_url(&p.bin)),
        ];
        operations.extend(self.packages.transfer_operations(&self.owner));
        operations
    }

    fn shutdown(&self) -> Result<()> {
        let transfer = self
            .packages
            .shutdown_transfers(std::time::Duration::from_secs(5));
        let _guard = lock(&self.operation)?;
        self.stop(flyenv_module_api::service::ServiceAction::Stop)
            .and(transfer)
    }
}
impl Drop for ConsulModule {
    fn drop(&mut self) {
        if let Err(error) = self.shutdown() {
            eprintln!("Consul shutdown: {error}");
        }
    }
}

#[test]
fn managed_files_consul_are_read_only() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let home = temp.path().canonicalize()?;
    let module = ConsulModule::new(
        &home,
        Arc::new(VersionCache::new(home.join("versions"))),
        Default::default(),
    )?;
    let root = &module.owner.path;
    assert!(module.managed_files(None, None, false)?.is_empty());
    let files = module.managed_files(Some("1.20.1"), None, false)?;
    assert_eq!(files[0].1, root.join("consul-1.json"));
    assert_eq!(files[1].1, root.join("consul-1.default"));
    assert!(files.iter().all(|(_, p)| !p.exists()));
    assert_eq!(
        module.managed_files(None, None, true)?[0].1,
        root.join("consul.log")
    );
    Ok(())
}
