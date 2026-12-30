//! Owned Typesense search engine, private indexes and loopback peering.
#![cfg(unix)]
mod discovery;
mod document;
mod plan;
mod releases;
mod service;
mod settings;

use flyenv_core::download::{Progress, managed_zip::Packages};
use flyenv_core::{service::OwnedService, version_preferences};
use flyenv_module_api::{
    download::ReleaseInfo,
    module::{
        CheckProvider, ConfigProvider, InstallationProvider, LogProvider, ModuleManifest,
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
    type_flag: "typesense",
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
pub struct TypesenseModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    packages: Packages<releases::Release>,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    runtime: Mutex<Option<Arc<plan::Plan>>>,
}

impl TypesenseModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "typesense")?;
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
        })
    }
    fn verified_version(&self, bin: &Path) -> Result<String> {
        let rows = lock(&self.verified)?;
        let install = rows
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified Typesense installation"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&install.identity)
        {
            return Err(Error::new(
                "selection",
                "The Typesense executable changed; refresh installed versions",
            ));
        }
        Ok(install.version.clone())
    }
}
impl TypesenseModule {
    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        version_preferences::runtime(&self.owner.path)
            .with_versions(&self.verified, |row| &row.version)
    }
}

impl VersionPreferencesProvider for TypesenseModule {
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

impl TypesenseModule {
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
impl SoftwareModule for TypesenseModule {
    fn managed_files(
        &self,
        _version: Option<&str>,
        _bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let root = &self.files_root()?;
        if logs {
            return Ok(vec![(
                "Typesense server log".into(),
                root.join("log/typesense.log"),
            )]);
        }
        Ok(vec![
            ("Typesense server config".into(), root.join(document::LIVE)),
            (
                "Typesense server config default".into(),
                root.join(document::DEFAULT),
            ),
        ])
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
    fn package_catalog(&self) -> Option<flyenv_module_api::package_catalog::CatalogSpec> {
        use flyenv_module_api::package_catalog::{BrewLookup, CatalogSpec};
        Some(CatalogSpec {
            package: "typesense/tap/typesense-server",
            port_package: None,
            brew_lookup: BrewLookup::TappedVersions {
                tap_command: "typesense/homebrew-tap",
            },
            row_actions: true,
            official_brew: Some(flyenv_module_api::package_catalog::OfficialBrew {
                tap: "typesense/tap",
                families: &["typesense-server"],
            }),
            port_description: "",
            port_version: None,
            port_companions: None,
        })
    }
    fn operations(&self) -> Vec<flyenv_module_api::module::ModuleOperation<'_>> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct TapState {
            attempted: bool,
        }

        let mut operations = vec![flyenv_module_api::module::ModuleOperation::new(
            "brewInitiated",
            |args: TapState| {
                use flyenv_core::user_config;
                let _guard = lock(&self.files)?;
                if let Some(root) = self
                    .owner
                    .path
                    .parent()
                    .filter(|p| user_config::supports(p))
                {
                    if args.attempted {
                        user_config::edit(root, |data| {
                            user_config::set(
                                data,
                                &["setup", "typesenseBrewInitiated"],
                                true.into(),
                            )
                        })?;
                        return Ok(true);
                    }
                    return Ok(user_config::read(root)?.is_some_and(|data| {
                        data["setup"]["typesenseBrewInitiated"].as_bool() == Some(true)
                    }));
                }
                let file = "brew-initiated.json";
                if args.attempted {
                    flyenv_shared::preferences::write(&self.owner.path, file, true)
                } else {
                    flyenv_shared::preferences::read(&self.owner.path, file)
                }
                .map_err(|e| Error::new("preferences", e))
            },
        )];
        operations.extend(self.packages.transfer_operations(&self.owner));
        operations
    }
    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(self)
    }
    fn shutdown(&self) -> Result<()> {
        let transfer = self
            .packages
            .shutdown_transfers(std::time::Duration::from_secs(5));
        let _guard = lock(&self.operation)?;
        // Host shutdown still waits for the existing index flush budget.
        self.stop_with_timeout(
            flyenv_module_api::service::ServiceAction::Stop,
            std::time::Duration::from_secs(30),
        )?;
        transfer
    }
}
impl VersionProvider for TypesenseModule {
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

impl Drop for TypesenseModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

#[test]
fn managed_files_typesense_are_read_only() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let home = temp.path().canonicalize()?;
    let module = TypesenseModule::new(
        &home,
        Arc::new(VersionCache::new(home.join("versions"))),
        Default::default(),
    )?;
    let root = &module.owner.path;
    assert!(!root.join("log").exists() && !root.join("data").exists());
    let files = module.managed_files(None, None, false)?;
    assert_eq!(files[0].1, root.join("typesense-server.ini"));
    assert_eq!(files[1].1, root.join("typesense-server.ini.default"));
    assert!(!files[0].1.exists());
    assert_eq!(
        module.managed_files(None, None, true)?[0].1,
        root.join("log/typesense.log")
    );
    assert!(!root.join("log").exists());
    Ok(())
}
