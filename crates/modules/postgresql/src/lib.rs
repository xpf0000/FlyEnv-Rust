//! Verified PostgreSQL installations and a single foreground postmaster.
#![cfg(unix)]
mod discovery;
mod document;
mod extension;
mod pgadmin;
pub use pgadmin::{PythonBinding, compatible as pgadmin_python_version};

mod service;
use flyenv_core::version_preferences;
use flyenv_module_api::{
    module::{
        CheckProvider, ConfigProvider, InstallationProvider, LogProvider, ModuleManifest,
        ModuleOperation, ServiceProvider, SoftwareModule,
    },
    package_catalog::CatalogSpec,
    preferences::{VersionPreferences, VersionPreferencesProvider},
};
use flyenv_platform::{
    discovery_env::DiscoveryEnvironment, scan::ScanControl, version_cache::VersionCache,
};
use flyenv_shared::{Result, lock, managed::ManagedDirectory};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "postgresql",
    capabilities: &[
        "installations",
        "packageCatalog",
        "service",
        "check",
        "config",
        "logs",
    ],
};

pub struct PostgresModule {
    owner: ManagedDirectory,
    terminals: Option<Arc<flyenv_terminal::TerminalManager>>,
    panel: pgadmin::Panel,
    environment: Arc<DiscoveryEnvironment>,
    cache: Arc<VersionCache>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
    files: Mutex<()>,
    service: Mutex<flyenv_core::service::OwnedService>,
    operation: Mutex<()>,
    active_profile: Mutex<Option<service::ActiveProfile>>,
    // Keep AF_UNIX paths short even when the application data directory is deeply nested.
    sockets: tempfile::TempDir,
}
impl PostgresModule {
    pub fn with_pgadmin_python(
        mut self,
        resolve: Arc<dyn Fn() -> Result<PythonBinding> + Send + Sync>,
    ) -> Self {
        self.panel.resolver = Some(resolve);
        self
    }
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "postgresql")?;
        owner.create_subdirectory(Path::new("profiles"))?;
        owner.mark_initialized()?;
        use std::os::unix::fs::PermissionsExt;
        let sockets = tempfile::Builder::new()
            .prefix("flyenv-pg-")
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir_in("/tmp")?;
        Ok(Self {
            terminals: None,
            panel: pgadmin::Panel::new(owner.path.clone()),
            owner,
            cache,
            environment,
            sockets,
            scans: Default::default(),
            verified: Default::default(),
            files: Default::default(),
            service: Default::default(),
            operation: Default::default(),
            active_profile: Default::default(),
        })
    }
}
impl PostgresModule {
    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        version_preferences::runtime(&self.owner.path)
            .with_versions(&self.verified, |row| &row.version)
    }
}

impl VersionPreferencesProvider for PostgresModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        self.desktop_preferences().read()
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        self.desktop_preferences().save(value, |path| {
            let rows = lock(&self.verified)?;
            let row = rows.get(path).ok_or_else(|| {
                flyenv_shared::Error::new("selection", "Select a scanned executable")
            })?;
            Ok((
                row.version.clone(),
                version_preferences::installation_directory(path).to_owned(),
            ))
        })
    }
}
impl SoftwareModule for PostgresModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn package_catalog(&self) -> Option<CatalogSpec> {
        Some(CatalogSpec {
            package: "postgresql",
            port_package: None,
            brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Versioned,
            row_actions: true,
            official_brew: None,
            port_description: "The most advanced open-source database available anywhere",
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
    fn check_provider(&self) -> Option<&dyn CheckProvider> {
        Some(self)
    }
    fn service_data_directory(&self, bin: &Path) -> Result<PathBuf> {
        let _guard = lock(&self.files)?;
        let path = self.documents(bin)?.profile.directory;
        if !path.is_dir() {
            return Err(flyenv_shared::Error::new(
                "uninitialized",
                "Initialize the PostgreSQL directory first",
            ));
        }
        Ok(path)
    }
    fn picked_service_data_directory(&self, bin: &Path, path: &Path) -> Result<PathBuf> {
        Ok(self.set_directory(bin, Some(path), None, true)?.directory)
    }
    fn managed_files(
        &self,
        version: Option<&str>,
        bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let root = &self.owner.path;
        let dir = if let Some(bin) = bin {
            // The owner checks the registered profile and installation without
            // initializing a cluster or opening the pgAdmin workspace.
            let _guard = lock(&self.files)?;
            let doc = self.documents(bin)?;
            if version.is_some_and(|v| v != doc.version) {
                return Err(flyenv_shared::Error::new(
                    "selection",
                    "PostgreSQL installation changed",
                ));
            }
            doc.profile.directory
        } else {
            let Some(v) = version else { return Ok(vec![]) };
            let major = match flyenv_platform::discovery::version_components(v) {
                Some(parts) if parts[0] < 10 => format!("{}.{}", parts[0], parts[1]),
                Some(parts) => parts[0].to_string(),
                None if v.len() <= 5 && v.parse::<u32>().is_ok_and(|n| n >= 10) => v.to_string(),
                _ => return Ok(vec![]),
            };
            root.join(format!("postgresql{major}"))
        };
        if !logs {
            return Ok(vec![("main".into(), dir.join("postgresql.conf"))]);
        }
        let panel = root.join("pgadmin4/log");
        Ok(vec![
            ("log".into(), dir.join("pg.log")),
            ("pgadmin4".into(), panel.join("pgadmin4.log")),
            (
                "pgadmin4-start-out".into(),
                panel.join("pgadmin4.start.out.log"),
            ),
            (
                "pgadmin4-start-error".into(),
                panel.join("pgadmin4.start.err.log"),
            ),
        ])
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Selected {
            bin: Option<PathBuf>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Choose {
            bin: PathBuf,
            directory: Option<PathBuf>,
            target: Option<String>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Initialize {
            bin: Option<PathBuf>,
            target: Option<String>,
        }
        vec![
            ModuleOperation::new("pgVectorStatus", |r: extension::Row| {
                self.vector_installed(&r.bin)
            }),
            ModuleOperation::new("pgVectorInstall", |r: extension::Install| {
                self.vector_install(r)
            }),
            ModuleOperation::new("pgAdminOpen", |_: pgadmin::Empty| {
                self.panel.open(&|| self.panel_target())
            }),
            ModuleOperation::new("pgAdminStatus", |_: pgadmin::Empty| self.panel.status()),
            ModuleOperation::new("pgAdminStop", |_: pgadmin::Empty| self.panel.stop()),
            ModuleOperation::new("documentTarget", |r: Selected| {
                let _guard = lock(&self.files)?;
                Ok(self.document_for_read(r.bin.as_deref())?.target)
            }),
            ModuleOperation::new("dataProfile", |r: Selected| {
                let _guard = lock(&self.files)?;
                self.display_profile(r.bin.as_deref())
            }),
            ModuleOperation::new("setDataProfile", |r: Choose| {
                self.set_directory(&r.bin, r.directory.as_deref(), r.target.as_deref(), false)
            }),
            ModuleOperation::new("initialize", |r: Initialize| {
                let _guard = lock(&self.files)?;
                let doc = self.selected(r.bin.as_deref())?;
                doc.ensure_target(r.target.as_deref())?;
                self.prepare(&doc)?;
                Ok(doc.target)
            }),
        ]
    }
    fn shutdown(&self) -> Result<()> {
        let _op = lock(&self.operation)?;
        self.stop(flyenv_module_api::service::ServiceAction::Stop)
            .map(|_| ())
    }
}
impl Drop for PostgresModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
