//! Installed Meilisearch engines with one owned service and versioned databases.
#![cfg(unix)]
mod discovery;
mod document;
use flyenv_core::service_output as output;
mod redaction;
mod releases;
mod service;
mod settings;
mod storage;

use flyenv_core::download::{Progress, managed_zip::Packages};
use flyenv_core::{service::OwnedService, user_config::DirectoryUse, version_preferences};
use flyenv_module_api::{
    download::ReleaseInfo,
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
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "meilisearch",
    capabilities: &[
        "installations",
        "service",
        "check",
        "config",
        "logs",
        "versions",
        "packageCatalog",
        "terminal",
    ],
};
pub struct MeilisearchModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    packages: Packages<releases::Release>,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    runtime: Mutex<Option<Arc<service::Plan>>>,
    output: Mutex<Option<output::Capture>>,
}

impl MeilisearchModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "meilisearch")?;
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
            packages: Packages::per_version(),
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
            .ok_or_else(|| Error::new("selection", "Select a verified Meilisearch installation"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&install.identity)
        {
            return Err(Error::new(
                "selection",
                "The Meilisearch executable changed; refresh installed versions",
            ));
        }
        Ok(install.version.clone())
    }
}
impl MeilisearchModule {
    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        version_preferences::runtime(&self.owner.path)
            .with_versions(&self.verified, |row| &row.version)
    }
}

impl VersionPreferencesProvider for MeilisearchModule {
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
                self.verified_version(path)?,
                version_preferences::installation_directory(path).to_owned(),
            ))
        })
    }
}
impl MeilisearchModule {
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
                    || {
                        self.stop(flyenv_module_api::service::ServiceAction::Stop)
                            .map(|_| ())
                    },
                )
            },
        )
    }
}
impl SoftwareModule for MeilisearchModule {
    fn managed_files(
        &self,
        version: Option<&str>,
        _bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let root = &self.files_root()?;
        if !logs {
            return Ok(vec![
                ("MeiliSearch config".into(), root.join("meilisearch.toml")),
                (
                    "MeiliSearch default config".into(),
                    root.join("meilisearch.default.toml"),
                ),
            ]);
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
                let path = Self::log_name(root, &version, channel);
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
    fn picked_service_data_directory(&self, bin: &Path, path: &Path) -> Result<PathBuf> {
        self.choose_directory(bin, path)
    }
    fn service_data_directory(&self, bin: &Path) -> Result<PathBuf> {
        let _guard = lock(&self.files)?;
        self.directory_for(bin, &self.verified_version(bin)?, DirectoryUse::Access)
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
        let mut operations = vec![
            ModuleOperation::new("webUrl", |_: Empty| self.web_url()),
            ModuleOperation::new("documentTarget", |selected: Selected| {
                self.document_target(&selected.bin)
            }),
        ];
        operations.extend(self.packages.transfer_operations(&self.owner));
        operations
    }
    fn package_catalog(&self) -> Option<flyenv_module_api::package_catalog::CatalogSpec> {
        use flyenv_module_api::package_catalog::{BrewLookup, CatalogSpec};
        Some(CatalogSpec {
            package: "meilisearch",
            port_package: None,
            brew_lookup: BrewLookup::Direct,
            row_actions: true,
            official_brew: None,
            port_description: "",
            port_version: None,
            port_companions: None,
        })
    }
    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(self)
    }
    fn shutdown(&self) -> Result<()> {
        let transfer = self
            .packages
            .shutdown_transfers(std::time::Duration::from_secs(5));
        let _guard = lock(&self.operation)?;
        self.stop(flyenv_module_api::service::ServiceAction::Stop)?;
        transfer
    }
}
impl VersionProvider for MeilisearchModule {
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

impl Drop for MeilisearchModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

#[test]
fn managed_files_meilisearch_are_read_only() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let home = temp.path().canonicalize()?;
    let module = MeilisearchModule::new(
        &home,
        Arc::new(VersionCache::new(home.join("versions"))),
        Default::default(),
    )?;
    let root = &module.owner.path;
    let expected = ["meilisearch.toml", "meilisearch.default.toml"].map(|p| root.join(p));
    assert!(expected.iter().all(|p| !p.exists()));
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
            root.join(format!("meilisearch-1.2.3-start-{s}.log"))
        ))
    );
    assert!(logs.iter().all(|(_, p)| !p.exists()));
    Ok(())
}
