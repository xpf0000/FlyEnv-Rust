//! A supervised foreground R-Nacos service for installed releases.
#![cfg(any(unix, windows))]
mod discovery;
mod document;
mod packages;
mod plan;
mod releases;
mod service;
mod settings;
mod storage;

use flyenv_core::{service::OwnedService, version_preferences};
use flyenv_module_api::{
    module::{
        ConfigProvider, InstallationProvider, LogProvider, ModuleManifest, ModuleOperation,
        ServiceProvider, SoftwareModule, VersionProvider,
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

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "rnacos",
    capabilities: &[
        "installations",
        "service",
        "config",
        "logs",
        "versions",
        #[cfg(unix)]
        "packageCatalog",
        #[cfg(unix)]
        "terminal",
    ],
};
pub struct RnacosModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    packages: packages::Packages,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    runtime: Mutex<Option<Arc<plan::Plan>>>,
}

impl RnacosModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "rnacos")?;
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
    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        version_preferences::runtime(&self.owner.path)
            .with_versions(&self.verified, |row| &row.version)
    }

    fn verified_installation(&self, bin: &Path) -> Result<discovery::Install> {
        let rows = lock(&self.verified)?;
        let install = rows
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified R-Nacos installation"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&install.identity)
        {
            return Err(Error::new(
                "selection",
                "The R-Nacos executable changed; refresh installed versions",
            ));
        }
        Ok(install.clone())
    }
}
impl VersionPreferencesProvider for RnacosModule {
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
impl SoftwareModule for RnacosModule {
    fn managed_files(
        &self,
        _version: Option<&str>,
        _bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let root = self.file_root()?;
        if !logs {
            return Ok(vec![("R-Nacos Env".into(), root.join(document::LIVE))]);
        }
        let mut rows = Vec::new();
        if let Ok(entries) = fs::read_dir(root) {
            for entry in entries.flatten() {
                let Ok(name) = entry.file_name().into_string() else {
                    continue;
                };
                if name.starts_with("rnacos-") && name.ends_with(".log") {
                    rows.push((name.replacen(".log", "", 1), entry.path()));
                }
            }
        }
        rows.sort_unstable();
        Ok(rows)
    }
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(self)
    }
    #[cfg(unix)]
    fn package_catalog(&self) -> Option<flyenv_module_api::package_catalog::CatalogSpec> {
        use flyenv_module_api::package_catalog::{CatalogSpec, OfficialBrew};
        Some(CatalogSpec {
            package: "r-nacos",
            port_package: None,
            brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Direct,
            row_actions: true,
            official_brew: Some(OfficialBrew {
                tap: "r-nacos/r-nacos",
                families: &["r-nacos"],
            }),
            port_description: "",
            port_version: None,
            port_companions: None,
        })
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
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
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Selected {
            bin: PathBuf,
        }
        let mut operations = vec![ModuleOperation::new("consoleUrl", |p: Selected| {
            self.console_url(&p.bin)
        })];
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
impl Drop for RnacosModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

#[test]
fn managed_files_rnacos_are_read_only() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let home = temp.path().canonicalize()?;
    let module = RnacosModule::new(
        &home,
        Arc::new(VersionCache::new(home.join("versions"))),
        Default::default(),
    )?;
    let root = &module.owner.path;
    assert_eq!(
        module.managed_files(None, None, false)?[0].1,
        root.join("rnacos.env")
    );
    assert!(!root.join("rnacos.env").exists());
    assert!(module.managed_files(None, None, true)?.is_empty());
    for name in [
        "rnacos-b.log",
        "other.log",
        "rnacos-a.log",
        "rnacos-a.log.1",
    ] {
        fs::write(root.join(name), "")?;
    }
    assert_eq!(
        module.managed_files(Some("1.0.1"), None, true)?,
        ["rnacos-a", "rnacos-b"].map(|n| (n.to_string(), root.join(format!("{n}.log"))))
    );
    Ok(())
}
