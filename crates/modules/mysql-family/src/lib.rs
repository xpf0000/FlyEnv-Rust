//! Independent MySQL and MariaDB foreground service owners.
#![cfg(unix)]
mod admin_site;
mod discovery;
mod document;
mod initialize;

mod management;
mod runtime;
mod service;
mod socket;
use flyenv_core::version_preferences;
use flyenv_module_api::{
    module::{
        CheckProvider, ConfigProvider, InstallationProvider, LogProvider, ModuleManifest,
        ModuleOperation, ServiceProvider, SoftwareModule,
    },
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

pub mod mysql {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "mysql",
        capabilities: &[
            "installations",
            "packageCatalog",
            "service",
            "check",
            "config",
            "logs",
        ],
    };
}
pub mod mariadb {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "mariadb",
        capabilities: &[
            "installations",
            "packageCatalog",
            "service",
            "check",
            "config",
            "logs",
        ],
    };
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Mysql,
    Mariadb,
}
impl Family {
    pub fn name(self) -> &'static str {
        match self {
            Self::Mysql => "mysql",
            Self::Mariadb => "mariadb",
        }
    }
    fn server(self) -> &'static str {
        match self {
            Self::Mysql => "mysqld",
            Self::Mariadb => "mariadbd",
        }
    }
    fn client(self) -> &'static str {
        self.name()
    }
    pub fn manifest(self) -> ModuleManifest {
        match self {
            Self::Mysql => mysql::MANIFEST,
            Self::Mariadb => mariadb::MANIFEST,
        }
    }
}
pub struct SqlModule {
    family: Family,
    owner: ManagedDirectory,
    environment: Arc<DiscoveryEnvironment>,
    cache: Arc<VersionCache>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, discovery::Install>>,
    files: Mutex<()>,
    service: Mutex<flyenv_core::service::OwnedService>,
    operation: Mutex<()>,
    admin_site: Arc<flyenv_core::download::Transfer>,
    last_backup: Mutex<Option<PathBuf>>,
    active_endpoint: Mutex<Option<(u16, PathBuf)>>,
    // Keep AF_UNIX paths short even when the application data directory is deeply nested.
    sockets: tempfile::TempDir,
    endpoints: socket::Sockets,
}
impl SqlModule {
    pub fn new(
        family: Family,
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, family.name())?;
        owner.mark_initialized()?;
        use std::os::unix::fs::PermissionsExt;
        let sockets = tempfile::Builder::new()
            .prefix("flyenv-sql-")
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir_in("/tmp")?;
        let endpoints = socket::Sockets::open(&owner.path)?;
        Ok(Self {
            owner,
            endpoints,
            family,
            cache,
            environment,
            sockets,
            scans: Default::default(),
            verified: Default::default(),
            files: Default::default(),
            service: Default::default(),
            operation: Default::default(),
            admin_site: Default::default(),
            last_backup: Default::default(),
            active_endpoint: Default::default(),
        })
    }
}
impl SqlModule {
    fn desktop_preferences(&self) -> version_preferences::Runtime<'_> {
        let prefs = version_preferences::runtime(&self.owner.path)
            .with_versions(&self.verified, |row| &row.version);
        match self.family {
            Family::Mysql => prefs.with_paths(
                |bin| {
                    if bin.ends_with("mysqld_safe") {
                        bin.with_file_name("mysqld")
                    } else {
                        bin.to_owned()
                    }
                },
                |bin| bin.with_file_name("mysqld_safe"),
            ),
            Family::Mariadb => prefs.with_paths(
                |bin| {
                    if bin.ends_with("mariadbd-safe") || bin.ends_with("mysqld_safe") {
                        bin.with_file_name("mariadbd")
                    } else {
                        bin.to_owned()
                    }
                },
                |bin| bin.with_file_name("mariadbd-safe"),
            ),
        }
    }
}

impl VersionPreferencesProvider for SqlModule {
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
impl SoftwareModule for SqlModule {
    fn manifest(&self) -> ModuleManifest {
        self.family.manifest()
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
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
    fn managed_files(
        &self,
        version: Option<&str>,
        bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        // Both families isolate error/slow logs by major.minor. Resolving the
        // document paths is read-only, unlike config_file (which seeds a file).
        let (config, error, slow) = if let Some(bin) = bin {
            let doc = self.documents(bin)?;
            if version.is_some_and(|v| v != doc.version) {
                return Err(flyenv_shared::Error::new(
                    "selection",
                    "SQL installation changed",
                ));
            }
            (doc.config, doc.error, doc.slow)
        } else {
            let Some(v) =
                version.filter(|v| flyenv_platform::discovery::version_components(v).is_some())
            else {
                return Ok(vec![]);
            };
            let series = v.split('.').take(2).collect::<Vec<_>>().join(".");
            let root = &self.owner.path;
            (
                self.series_paths(&series)?.1,
                root.join(format!("error-{series}.log")),
                root.join(format!("slow-{series}.log")),
            )
        };
        Ok(if logs {
            vec![("error".into(), error), ("slow".into(), slow)]
        } else {
            vec![("main".into(), config)]
        })
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    fn package_catalog(&self) -> Option<flyenv_module_api::package_catalog::CatalogSpec> {
        use flyenv_module_api::package_catalog::{BrewLookup, CatalogSpec, PortQuery};
        let port = match self.family {
            Family::Mariadb => PortQuery {
                dotted_version: true,
                supports_version: Some(|version| {
                    let mut parts = version.split('.');
                    let mut component = || parts.next()?.parse::<u32>().ok();
                    component()
                        .zip(component())
                        .is_some_and(|pair| pair >= (10, 5))
                }),
                installed: Some(|name| {
                    Path::new("/opt/local/lib")
                        .join(name)
                        .join("bin/mariadbd-safe")
                        .is_file()
                }),
                ..PortQuery::from("mariadb-")
            },
            Family::Mysql => PortQuery {
                installed: Some(|name| {
                    Path::new("/opt/local/lib")
                        .join(name)
                        .join("bin/mysqld_safe")
                        .is_file()
                }),
                ..PortQuery::from("mysql")
            },
        };
        Some(CatalogSpec {
            package: self.family.name(),
            brew_lookup: BrewLookup::IndependentVersions,
            official_brew: None,
            row_actions: true,
            port_description: "Multithreaded SQL database server",
            port_version: None,
            port_package: Some(port),
            port_companions: Some(|name| vec![format!("{name}-server")]),
        })
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Selected {
            bin: Option<PathBuf>,
        }
        let mut operations = vec![ModuleOperation::new("documentTarget", |r: Selected| {
            let _guard = lock(&self.files)?;
            let mut doc = match r.bin {
                Some(ref bin) => self.documents(bin)?,
                None => self.selected(None)?,
            };
            // The running MariaDB toolbar reports the endpoint in use even if
            // an external edit has already changed the next start's address.
            if self.family == Family::Mariadb && r.bin.is_some() {
                let state = lock(&self.service)?.observe(self.family.name())?;
                if state.bin.as_ref() == Some(&doc.bin)
                    && state.state == flyenv_module_api::service::Phase::Running
                    && let Some((_, socket)) = lock(&self.active_endpoint)?.as_ref()
                {
                    doc.target.socket.clone_from(socket);
                    return Ok(doc.target);
                }
            }
            let text = if doc.config.try_exists()? {
                self.config_file(&doc)?.text
            } else {
                String::new()
            };
            // An invalid document must still open in the source editor.
            doc.target.socket = doc.endpoint(&text).map(|e| e.1).unwrap_or_default();
            Ok(doc.target)
        })];
        operations.extend(self.management_operations());
        operations.extend(self.site_operations());
        operations
    }
    fn shutdown(&self) -> Result<()> {
        let download = self.admin_site.shutdown(std::time::Duration::from_secs(5));
        let _op = lock(&self.operation)?;
        self.stop(flyenv_module_api::service::ServiceAction::Stop)
            .and(download)
    }
}
impl Drop for SqlModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
