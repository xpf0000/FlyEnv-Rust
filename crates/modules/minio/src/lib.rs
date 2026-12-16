//! Installed MinIO engines with one owned service and versioned databases.
#![cfg(unix)]
mod discovery;
mod document;
use flyenv_core::service_output as output;
mod readiness;
mod service;
mod settings;
mod storage;

use flyenv_core::{service::OwnedService, version_preferences};
use flyenv_module_api::{
    module::{
        CheckProvider, ConfigProvider, InstallationProvider, LogProvider, ModuleManifest,
        ModuleOperation, ServiceProvider, SoftwareModule,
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
    type_flag: "minio",
    capabilities: &["installations", "service", "check", "config", "logs"],
};
pub struct MinioModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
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
        for name in ["runtime", "home", "data", "volumes"] {
            owner.create_subdirectory(Path::new(name))?;
        }
        document::initialize(&owner.path)?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            cache,
            environment,
            scans: Default::default(),
            verified: Default::default(),
            files: Default::default(),
            operation: Default::default(),
            service: Default::default(),
            runtime: Default::default(),
            output: Default::default(),
        })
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
impl VersionPreferencesProvider for MinioModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        version_preferences::save(&self.owner.path, value, |path| {
            self.verified_version(path).map(|_| true)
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
            return Ok(vec![("minio.conf".into(), root.join("minio.conf"))]);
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
    fn service_data_directory(&self, bin: &Path) -> Result<PathBuf> {
        Ok(self.storage(bin)?.path)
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
            ModuleOperation::new("consoleUrl", |_: Empty| self.web_url()),
        ]
    }
    fn shutdown(&self) -> Result<()> {
        let _guard = lock(&self.operation)?;
        self.stop(flyenv_module_api::service::ServiceAction::Stop)
            .map(|_| ())
    }
}
impl Drop for MinioModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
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
