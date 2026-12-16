//! MongoDB server installations and module-owned data, independent of the shell client.
mod dbgate;
mod document;
pub use dbgate::{Opened as DbGateOpened, Status as DbGateStatus};
mod protocol;
mod service;
pub use document::Target;
use flyenv_core::version_preferences;
use flyenv_module_api::{
    module::{InstallationProvider, ModuleManifest, SoftwareModule},
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{Installation, InstallationScan},
};
use flyenv_platform::{
    discovery::{discover, version_components},
    discovery_env::DiscoveryEnvironment,
    scan::{self, ScanControl},
    version_cache::VersionCache,
};
use flyenv_shared::{
    Error, Result, directory_batch::DirectoryBatch, lock, managed::ManagedDirectory,
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "mongodb",
    capabilities: &[
        "installations",
        "packageCatalog",
        "service",
        "check",
        "config",
        "logs",
    ],
};

pub struct MongoModule {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, String>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    service: Mutex<flyenv_core::service::OwnedService>,
    runtime: Mutex<Option<service::Runtime>>,
    dbgate: dbgate::Panel,
}
impl MongoModule {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "mongodb")?;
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
            dbgate: dbgate::Panel::new(root),
        })
    }
    pub fn with_dbgate_node(mut self, node: flyenv_core::node_package::NodeSelection) -> Self {
        self.dbgate.node = Some(node);
        self
    }
    fn dbgate_parent(&self) -> Result<u32> {
        use flyenv_module_api::service::Phase;
        let status = lock(&self.service)?.observe("MongoDB")?;
        status
            .pid
            .filter(|_| status.state == Phase::Running)
            .ok_or_else(|| Error::new("mongoStopped", "Start MongoDB before opening DbGate"))
    }
}

fn server_version((ok, text): (bool, String)) -> Result<String> {
    let result = text
        .lines()
        .map(str::trim)
        .find_map(|line| line.strip_prefix("db version v"))
        .and_then(|version| version.split('-').next())
        .filter(|version| ok && version_components(version).is_some_and(|v| v.len() >= 2));
    result.map(str::to_owned).ok_or_else(|| {
        Error::new(
            "version",
            "Executable did not report a mongod server version",
        )
    })
}

impl InstallationProvider for MongoModule {
    fn scan(&self, dirs: &[PathBuf]) -> Result<Vec<Installation>> {
        scan::with_deadline(scan::deadline(), || {
            self.environment.generation();
            self.scan_in_batch(dirs, &Default::default())
        })
    }
    fn scan_in_batch(&self, dirs: &[PathBuf], batch: &DirectoryBatch) -> Result<Vec<Installation>> {
        self.scan_report_in_batch(dirs, batch)?.verified()
    }
    fn scan_report_in_batch(
        &self,
        dirs: &[PathBuf],
        batch: &DirectoryBatch,
    ) -> Result<InstallationScan> {
        let permit = self.scans.start()?;
        let mut report = InstallationScan::default();
        for candidate in discover(
            "mongod",
            "mongodb",
            None,
            dirs,
            &permit,
            &self.environment,
            batch,
        )? {
            let version = self.cache.version(
                &candidate.bin,
                "mongod/--version/1",
                || permit.check(),
                |v| version_components(v).is_some_and(|parts| parts.len() >= 2),
                |bin| server_version(permit.version_output(bin, "--version")?),
            );
            report.record(
                Installation {
                    components: Default::default(),
                    bin: candidate.bin,
                    version: String::new(),
                    source: candidate.source.into(),
                    in_path: candidate.in_path,
                    in_environment: candidate.in_environment,
                    install_dir: candidate.install_dir,
                    aliases: candidate.aliases,
                    paths: Default::default(),
                },
                version,
            );
        }
        report
            .items
            .sort_by_key(|row| std::cmp::Reverse(version_components(&row.version)));
        let mut verified = lock(&self.verified)?;
        permit.check()?;
        *verified = report
            .items
            .iter()
            .map(|i| (i.bin.clone(), i.version.clone()))
            .collect();
        Ok(report)
    }
}
impl VersionPreferencesProvider for MongoModule {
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

impl SoftwareModule for MongoModule {
    fn package_catalog(&self) -> Option<flyenv_module_api::package_catalog::CatalogSpec> {
        use flyenv_module_api::package_catalog::{CatalogSpec, OfficialBrew};
        Some(CatalogSpec {
            package: "mongodb",
            port_package: None,
            brew_lookup: flyenv_module_api::package_catalog::BrewLookup::Versioned,
            row_actions: true,
            official_brew: Some(OfficialBrew {
                tap: "mongodb/brew",
                families: &["mongodb-community", "mongodb-enterprise"],
            }),
            port_description: "high-performance, schema-free, document-oriented",
            port_version: None,
            port_companions: None,
        })
    }
    fn service(&self) -> Option<&dyn flyenv_module_api::module::ServiceProvider> {
        Some(self)
    }
    fn check_provider(&self) -> Option<&dyn flyenv_module_api::module::CheckProvider> {
        Some(self)
    }
    fn managed_files(
        &self,
        version: Option<&str>,
        bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let known = bin
            .map(|path| lock(&self.verified).map(|bins| bins.get(path).cloned()))
            .transpose()?
            .flatten();
        if bin.is_some()
            && (known.is_none() || version.is_some_and(|v| Some(v) != known.as_deref()))
        {
            return Err(Error::new("selection", "MongoDB installation changed"));
        }
        let Some(parts) = known.as_deref().or(version).and_then(version_components) else {
            return Ok(vec![]);
        };
        let series = format!("{}.{}", parts[0], parts[1]);
        let root = &self.owner.path;
        if !logs {
            return Ok(vec![(
                "main".into(),
                root.join(format!("mongodb-{series}.conf")),
            )]);
        }
        let mut result = vec![("log".into(), root.join(format!("mongodb-{series}.log")))];
        result.extend(self.dbgate.managed_logs());
        Ok(result)
    }
    fn config(&self) -> Option<&dyn flyenv_module_api::module::ConfigProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn flyenv_module_api::module::LogProvider> {
        Some(self)
    }
    fn operations(&self) -> Vec<flyenv_module_api::module::ModuleOperation<'_>> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Args {
            bin: Option<PathBuf>,
        }
        use flyenv_module_api::module::ModuleOperation;
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Empty {}
        vec![
            ModuleOperation::new("documentTarget", |args: Args| {
                self.document_target(args.bin.as_deref())
            }),
            ModuleOperation::new("dbGateOpen", |_: Empty| {
                self.dbgate.open(|| self.dbgate_parent())
            }),
            ModuleOperation::new("dbGateStatus", |_: Empty| self.dbgate.status()),
            ModuleOperation::new("dbGateStop", |_: Empty| self.dbgate.stop()),
        ]
    }
    fn shutdown(&self) -> Result<()> {
        self.stop_process(flyenv_module_api::service::ServiceAction::Stop)
            .map(|_| ())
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
}

impl Drop for MongoModule {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

#[test]
fn managed_files_do_not_open_dbgate_or_initialize_data() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let db = MongoModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Default::default(),
    )?;
    let bin = root.join("mongod");
    lock(&db.verified)?.insert(bin.clone(), "8.0.3".into());
    assert_eq!(
        db.managed_files(Some("8.0.3"), Some(&bin), false)?,
        vec![("main".into(), root.join("mongodb/mongodb-8.0.conf"))]
    );
    let logs = db.managed_files(Some("8.0"), None, true)?;
    assert_eq!(logs.len(), 4);
    assert_eq!(logs[0].1, root.join("mongodb/mongodb-8.0.log"));
    assert_eq!(logs[3].1, root.join("dbgate/log/dbgate.log"));
    assert!(db.managed_files(Some("../8.0"), None, false)?.is_empty());
    assert!(db.managed_files(Some("7.0"), Some(&bin), false).is_err());
    for name in ["mongodb/data-8.0", "mongodb/mongodb-8.0.conf", "dbgate"] {
        assert!(!root.join(name).exists());
    }
    Ok(())
}
