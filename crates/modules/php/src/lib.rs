//! Verified PHP-FPM installations and private foreground pools on Unix.
#[cfg(target_os = "macos")]
mod catalog;
#[cfg(target_os = "macos")]
mod create;
mod disabled;
#[cfg(unix)]
mod discovery;
#[cfg(unix)]
mod document;
#[cfg(target_os = "macos")]
mod extension_catalog;
#[cfg(target_os = "macos")]
mod extension_copy;
#[cfg(target_os = "macos")]
mod extension_folder;
#[cfg(target_os = "macos")]
mod extension_ini;
#[cfg(target_os = "macos")]
mod extension_packages;
#[cfg(target_os = "macos")]
mod extensions;
#[cfg(unix)]
mod fastcgi;
mod ini;
#[cfg(target_os = "macos")]
mod projects;
#[cfg(target_os = "macos")]
mod releases;
#[cfg(unix)]
mod service;
#[cfg(unix)]
use flyenv_core::version_preferences;
#[cfg(unix)]
use flyenv_module_api::{
    module::{
        CheckProvider, ConfigProvider, InstallationProvider, LogProvider, ModuleManifest,
        ModuleOperation, ServiceProvider, SoftwareModule,
    },
    preferences::{VersionPreferences, VersionPreferencesProvider},
};
#[cfg(unix)]
use flyenv_platform::{
    discovery_env::DiscoveryEnvironment, scan::ScanControl, version_cache::VersionCache,
};
#[cfg(unix)]
use flyenv_shared::{Result, lock, managed::ManagedDirectory};
#[cfg(unix)]
use serde::Deserialize;
#[cfg(unix)]
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

#[cfg(target_os = "macos")]
pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "php",
    capabilities: &[
        "installations",
        "service",
        "check",
        "config",
        "logs",
        "versions",
        "packageCatalog",
        "projectServices",
        "terminal",
    ],
};
#[cfg(not(target_os = "macos"))]
#[cfg(unix)]
pub const MANIFEST: ModuleManifest = BASE_MANIFEST;
#[cfg(not(target_os = "macos"))]
#[cfg(unix)]
const BASE_MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "php",
    capabilities: &["installations", "service", "check", "config", "logs"],
};

#[cfg(target_os = "macos")]
type PublishNginxInclude = dyn Fn(&Path) -> Result<()> + Send + Sync;

#[cfg(unix)]
pub struct PhpModule {
    owner: Arc<ManagedDirectory>,
    #[cfg(target_os = "macos")]
    packages: releases::Packages,
    #[cfg(target_os = "macos")]
    creator: Option<create::Creator>,
    #[cfg(target_os = "macos")]
    publish_nginx_include: Option<Box<PublishNginxInclude>>,
    #[cfg(target_os = "macos")]
    projects: flyenv_core::language_projects::LanguageProjects,
    #[cfg(target_os = "macos")]
    scan_owner: Mutex<()>,
    environment: Arc<DiscoveryEnvironment>,
    cache: Arc<VersionCache>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
    files: Arc<Mutex<()>>,
    instances: Mutex<BTreeMap<PathBuf, Arc<service::Instance>>>,
    // Keep AF_UNIX paths short even when the application data directory is deeply nested.
    sockets: tempfile::TempDir,
}
#[cfg(unix)]
impl PhpModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        Self::with_entitlement(
            root,
            cache,
            environment,
            #[cfg(target_os = "macos")]
            Arc::new(|| Ok(false)),
        )
    }
    pub fn with_entitlement(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
        #[cfg(target_os = "macos")] entitlement: flyenv_core::language_projects::ProjectEntitlement,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "php")?;
        owner.mark_initialized()?;
        use std::os::unix::fs::PermissionsExt;
        let sockets = tempfile::Builder::new()
            .prefix("flyenv-fpm-")
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir_in("/tmp")?;
        Ok(Self {
            #[cfg(target_os = "macos")]
            creator: None,
            #[cfg(target_os = "macos")]
            publish_nginx_include: None,
            // Project records, settings and pool files share a directory lease,
            // but have independent document locks and process registries.
            #[cfg(target_os = "macos")]
            projects: flyenv_core::language_projects::LanguageProjects::with_entitlement(
                ManagedDirectory {
                    path: owner.path.clone(),
                    lease: Arc::clone(&owner.lease),
                },
                entitlement,
            ),
            #[cfg(target_os = "macos")]
            scan_owner: Default::default(),
            owner: Arc::new(owner),
            #[cfg(target_os = "macos")]
            packages: Default::default(),
            cache,
            environment,
            sockets,
            scans: Default::default(),
            verified: Default::default(),
            files: Default::default(),
            instances: Default::default(),
        })
    }

    #[cfg(target_os = "macos")]
    pub fn with_nginx_include(
        mut self,
        publish: impl Fn(&Path) -> Result<()> + Send + Sync + 'static,
    ) -> Self {
        self.publish_nginx_include = Some(Box::new(publish));
        self
    }
}
#[cfg(unix)]
impl VersionPreferencesProvider for PhpModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        version_preferences::save(&self.owner.path, value, |bin| {
            Ok(lock(&self.verified)?.contains_key(bin))
        })
    }
}
#[cfg(unix)]
impl SoftwareModule for PhpModule {
    fn managed_files(
        &self,
        _version: Option<&str>,
        bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        // paths() verifies the selected installation without preparing a pool.
        let base = match bin {
            Some(bin) => self.paths(bin)?.dir,
            None => self
                .owner
                .path
                .parent()
                .ok_or_else(|| {
                    flyenv_shared::Error::new("ownership", "Missing PHP base directory")
                })?
                .to_owned(),
        };
        Ok(if logs {
            vec![
                ("php-fpm.error.log".into(), base.join("var/log/php-fpm.log")),
                (
                    "php-fpm.access.log".into(),
                    base.join("var/log/fpm-access.log"),
                ),
            ]
        } else {
            vec![
                ("php.ini".into(), base.join("etc/php.ini")),
                ("php.ini".into(), base.join("php.ini")),
            ]
        })
    }

    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    #[cfg(target_os = "macos")]
    fn versions(&self) -> Option<&dyn flyenv_module_api::module::VersionProvider> {
        Some(self)
    }
    #[cfg(target_os = "macos")]
    fn package_catalog(&self) -> Option<flyenv_module_api::package_catalog::CatalogSpec> {
        Some(catalog::spec())
    }
    #[cfg(target_os = "macos")]
    fn related_packages(
        &self,
    ) -> Option<&dyn flyenv_module_api::package_catalog::related::Provider> {
        Some(self)
    }
    #[cfg(target_os = "macos")]
    fn additional_taps(&self) -> &'static [&'static str] {
        &[extension_catalog::TAP]
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }
    fn service(&self) -> Option<&dyn ServiceProvider> {
        Some(self)
    }
    fn check_provider(&self) -> Option<&dyn CheckProvider> {
        Some(self)
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    #[cfg(target_os = "macos")]
    fn picked_creation_directory(&self, path: &Path) -> Result<PathBuf> {
        self.select_destination(path)
    }
    #[cfg(target_os = "macos")]
    fn picked_project_file(
        &self,
        project: &Path,
        kind: &str,
        path: &Path,
    ) -> Result<(PathBuf, String)> {
        self.projects.accept_picked_file(project, kind, path)
    }
    #[cfg(target_os = "macos")]
    fn owned_project_statuses(&self) -> Result<Vec<flyenv_module_api::service::ServiceStatus>> {
        self.projects.owned_statuses()
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Empty {}
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct TapState {
            attempted: bool,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Select {
            bin: Option<PathBuf>,
            document: Option<document::Document>,
        }
        let operations = vec![
            #[cfg(target_os = "macos")]
            ModuleOperation::new("extensionCatalog", |query| self.extension_catalog(query)),
            #[cfg(target_os = "macos")]
            ModuleOperation::new("extensionFiles", |row: extensions::Row| {
                self.extension_files(&row.bin)
            }),
            #[cfg(target_os = "macos")]
            ModuleOperation::new("extensionFolder", |query| self.extension_folder(query)),
            #[cfg(target_os = "macos")]
            ModuleOperation::new("loadedExtensions", |row| self.loaded_extensions(row)),
            ModuleOperation::new("initCaCert", |_: Empty| self.init_ca_cert()),
            ModuleOperation::new("brewInitiated", |args: TapState| {
                let _files = lock(&self.files)?;
                let file = "brew-initiated.json";
                if args.attempted {
                    flyenv_shared::preferences::write(&self.owner.path, file, true)
                } else {
                    flyenv_shared::preferences::read(&self.owner.path, file)
                }
                .map_err(|e| flyenv_shared::Error::new("preferences", e))
            }),
            ModuleOperation::new("disabledFunctions", |row| self.disabled(row)),
            ModuleOperation::new("saveDisabledFunctions", |edit| self.save_disabled(edit)),
            ModuleOperation::new("saveFunctionCandidates", |edit| self.save_candidates(edit)),
            ModuleOperation::new("serviceStatuses", |_: Empty| self.statuses()),
            ModuleOperation::new("documentTarget", |req: Select| {
                let _files = lock(&self.files)?;
                let bin = match req.bin {
                    Some(bin) => bin,
                    None => PathBuf::from(self.get_preferences()?.selected),
                };
                Ok(self.paths(&bin)?.target(req.document.unwrap_or_default()))
            }),
        ];
        #[cfg(target_os = "macos")]
        let operations = {
            let mut ops = operations;
            ops.extend(self.projects.operations(self));
            ops.push(ModuleOperation::new(
                "retryPublication",
                |req: create::Request| self.retry_publication(req),
            ));
            ops.push(ModuleOperation::new(
                "createProject",
                |request: create::Request| self.create_project(request),
            ));
            ops
        };
        operations
    }
    fn shutdown(&self) -> Result<()> {
        #[cfg(target_os = "macos")]
        let download = self
            .packages
            .transfer
            .shutdown(std::time::Duration::from_secs(5));
        #[cfg(target_os = "macos")]
        let projects = self.projects.shutdown();
        self.stop_all()?;
        #[cfg(target_os = "macos")]
        {
            projects?;
            download?;
        }
        Ok(())
    }
}

#[test]
#[cfg(unix)]
fn managed_files_php_keeps_both_ini_candidates_without_preparing_a_pool() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let module = PhpModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Arc::default(),
    )?;
    assert_eq!(
        module.managed_files(None, None, false)?[0].1,
        root.join("etc/php.ini")
    );
    let bin = root.join("php-fpm");
    std::fs::write(&bin, "fixture")?;
    lock(&module.verified)?.insert(
        bin.clone(),
        discovery::Install {
            version: "8.4.0".into(),
            prefix: root.clone(),
            #[cfg(target_os = "macos")]
            source: "fixture",
            fingerprint: flyenv_platform::version_cache::Fingerprint::read(&bin)?,
            #[cfg(target_os = "macos")]
            cli_fingerprint: None,
        },
    );
    let paths = module.paths(&bin)?;
    assert_eq!(
        module.managed_files(None, Some(&bin), false)?,
        [
            ("php.ini".into(), paths.dir.join("etc/php.ini")),
            ("php.ini".into(), paths.ini),
        ]
    );
    assert_eq!(
        module.managed_files(None, Some(&bin), true)?,
        [
            ("php-fpm.error.log".into(), paths.log),
            (
                "php-fpm.access.log".into(),
                paths.dir.join("var/log/fpm-access.log")
            ),
        ]
    );
    assert!(!paths.dir.exists());
    Ok(())
}

#[cfg(any(windows, test))]
pub mod windows;
