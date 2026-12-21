//! A supervised foreground Qdrant service for installed macOS releases.
#![cfg(target_os = "macos")]
mod discovery;
mod document;
mod packages;
mod plan;
mod releases;
mod service;
mod settings;
mod storage;
mod web_ui;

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
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "qdrant",
    capabilities: &["installations", "service", "config", "logs", "versions"],
};
pub struct QdrantModule {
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

impl QdrantModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "qdrant")?;
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        for name in ["runtime", "home"] {
            owner.create_subdirectory(Path::new(name))?;
        }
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
    fn verified_installation(&self, bin: &Path) -> Result<discovery::Install> {
        let rows = lock(&self.verified)?;
        let install = rows
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified Qdrant installation"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&install.identity)
        {
            return Err(Error::new(
                "selection",
                "The Qdrant executable changed; refresh installed versions",
            ));
        }
        Ok(install.clone())
    }
}
impl VersionPreferencesProvider for QdrantModule {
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
impl SoftwareModule for QdrantModule {
    fn managed_files(
        &self,
        version: Option<&str>,
        bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let root = &self.owner.path;
        if !logs {
            let Some(bin) = bin else {
                return Ok(Vec::new());
            };
            let install = self.verified_installation(bin)?;
            if version.is_some_and(|v| v != install.version) {
                return Err(Error::new("selection", "Qdrant installation changed"));
            }
            let dir = installation_dir(bin)?.join("config");
            return Ok(["config.yaml", "config.default.yaml"]
                .into_iter()
                .map(|name| (name.into(), dir.join(name)))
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
            .map(|s| {
                (
                    format!("start-{s}.log"),
                    root.join(format!("qdrant-{version}-start-{s}.log")),
                )
            })
            .collect())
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
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Registration {
            bin: PathBuf,
            revision: String,
        }
        vec![
            ModuleOperation::new("storagePreview", |p: Selected| self.preview(&p.bin)),
            ModuleOperation::new("registerStorage", |p: Registration| {
                self.register(&p.bin, &p.revision)
            }),
            ModuleOperation::new("dashboardUrl", |p: Selected| self.dashboard_url(&p.bin)),
        ]
    }
    fn shutdown(&self) -> Result<()> {
        let transfer = self
            .packages
            .transfer
            .shutdown(std::time::Duration::from_secs(5));
        let _guard = lock(&self.operation)?;
        self.stop(flyenv_module_api::service::ServiceAction::Stop)
            .and(transfer)
    }
}
impl Drop for QdrantModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

fn installation_dir(bin: &Path) -> Result<&Path> {
    bin.parent()
        .filter(|parent| parent.is_absolute() && parent.parent().is_some())
        .ok_or_else(|| Error::new("selection", "Missing Qdrant installation directory"))
}
fn static_dir(bin: &Path) -> Result<PathBuf> {
    Ok(installation_dir(bin)?.join("static"))
}

#[test]
fn managed_files_qdrant_are_read_only() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let home = temp.path().canonicalize()?;
    let module = QdrantModule::new(
        &home,
        Arc::new(VersionCache::new(home.join("versions"))),
        Default::default(),
    )?;
    let root = &module.owner.path;
    assert!(module.managed_files(Some("1.2.3"), None, false)?.is_empty());
    let bin = home.join("qdrant-bin");
    fs::write(&bin, "fixture")?;
    lock(&module.verified)?.insert(
        bin.clone(),
        discovery::Install {
            version: "1.2.3".into(),
            identity: Fingerprint::read(&bin)?,
        },
    );
    let files = module.managed_files(Some("1.2.3"), Some(&bin), false)?;
    assert_eq!(
        files,
        ["config.yaml", "config.default.yaml"]
            .map(|n| (n.to_string(), home.join("config").join(n)))
    );
    assert!(!home.join("config").exists());
    assert!(
        module
            .managed_files(Some("1.3.0"), Some(&bin), false)
            .is_err()
    );
    let logs = module.managed_files(Some("1.2.3"), None, true)?;
    assert_eq!(
        logs,
        ["out", "error"].map(|s| (
            format!("start-{s}.log"),
            root.join(format!("qdrant-1.2.3-start-{s}.log"))
        ))
    );
    Ok(())
}
