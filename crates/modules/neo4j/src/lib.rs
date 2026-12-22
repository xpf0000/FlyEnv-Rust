//! A Neo4j Community distribution, its per-installation instance and chosen JDK.
#![cfg(target_os = "macos")]

mod bindings;
mod discovery;
mod documents;
mod policy;
mod properties;
mod releases;
mod service;
mod settings;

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
        ConfigProvider, InstallationProvider, LogProvider, ModuleManifest, ModuleOperation,
        ServiceProvider, SoftwareModule, VersionProvider,
    },
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Installation, Phase, ServiceAction},
};
use flyenv_platform::{
    discovery_env::DiscoveryEnvironment, scan::ScanControl, version_cache::VersionCache,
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
    type_flag: "neo4j",
    capabilities: &["installations", "service", "config", "logs", "versions"],
};

#[derive(Clone, Copy)]
pub enum JavaQuery {
    Load,
    Refresh,
}

pub type JavaInstallations = Arc<dyn Fn(JavaQuery) -> Result<Vec<Installation>> + Send + Sync>;

pub struct Neo4jModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    java_installations: JavaInstallations,
    scans: ScanControl,
    packages: Packages<releases::Community>,
    verified: Mutex<BTreeMap<PathBuf, discovery::Distribution>>,
    files: Mutex<documents::DataDirectories>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    runtime: Mutex<Option<service::Runtime>>,
}

impl Neo4jModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
        java_installations: JavaInstallations,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, MANIFEST.type_flag)?;
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            cache,
            environment,
            java_installations,
            scans: Default::default(),
            packages: Default::default(),
            verified: Default::default(),
            files: Default::default(),
            operation: Default::default(),
            service: Default::default(),
            runtime: Default::default(),
        })
    }

    fn verified_installation(&self, bin: &Path) -> Result<discovery::Distribution> {
        let available = lock(&self.verified)?;
        let row = available
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified Neo4j installation"))?;
        if !row.matches(bin) {
            return Err(Error::new(
                "selection",
                "Neo4j installation changed. Refresh installed versions.",
            ));
        }
        Ok(row.clone())
    }

    fn selected_installation(&self) -> Result<discovery::Distribution> {
        let preferences = self.get_preferences()?;
        self.verified_installation(Path::new(&preferences.selected))
    }

    fn remove_package(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let mut warning = self.packages.remove(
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
                            "Stop Neo4j before removing this installation",
                        ));
                    }
                    verify()?;
                    self.stop_service(ServiceAction::Stop)?;
                }
                Ok(())
            },
        )?;
        let directory = self
            .owner
            .path
            .join(releases::Community::DIRECTORY)
            .join(releases::Community::dirname(version));
        if let Err(error) = self.forget_managed_bindings(&directory) {
            let detail = format!(
                "Neo4j was removed, but its Java choice could not be cleared: {}",
                error.message
            );
            warning = Some(match warning {
                Some(saved) => format!("{saved}. {detail}"),
                None => detail,
            });
        }
        Ok(warning)
    }
}

impl SoftwareModule for Neo4jModule {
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
        bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let Some(bin) = bin else { return Ok(vec![]) };
        let release = self.verified_installation(bin)?;
        if version.is_some_and(|v| v != release.version) {
            return Err(Error::new("selection", "Neo4j installation changed"));
        }
        let key = settings::instance_key(&release.root)?;
        let files = documents::InstanceFiles::paths(self.owner.path.join("instances").join(key));
        if !logs {
            return Ok(vec![("neo4j.conf".into(), files.config)]);
        }
        ["start-out", "start-error", "neo4j.log", "debug.log"]
            .into_iter()
            .map(|name| Ok((name.into(), files.log(name)?)))
            .collect()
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
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct JavaListing {
            #[serde(default)]
            refresh: Option<bool>,
        }
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase", deny_unknown_fields)]
        struct JavaChoice {
            bin: PathBuf,
            java_home: PathBuf,
        }
        vec![
            ModuleOperation::new("javaBindings", |request: JavaListing| {
                self.java_bindings(if request.refresh == Some(true) {
                    JavaQuery::Refresh
                } else {
                    JavaQuery::Load
                })
            }),
            ModuleOperation::new("setJavaBinding", |choice: JavaChoice| {
                self.select_java(&choice.bin, &choice.java_home)
            }),
            ModuleOperation::new("webUrl", |_: Empty| self.web_url()),
        ]
    }

    fn shutdown(&self) -> Result<()> {
        let package = self.packages.transfer.shutdown(Duration::from_secs(5));
        let _operation = lock(&self.operation)?;
        self.stop_service(ServiceAction::Stop)?;
        package
    }
}

impl Drop for Neo4jModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

impl VersionPreferencesProvider for Neo4jModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }

    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        version_preferences::save(&self.owner.path, value, |bin| {
            self.verified_installation(bin).map(|_| true)
        })
    }
}

impl VersionProvider for Neo4jModule {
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
        let identity = identity
            .ok_or_else(|| Error::new("ownership", "Refresh the Neo4j release before removal"))?;
        self.remove_package(version, Some(identity))
    }
}
