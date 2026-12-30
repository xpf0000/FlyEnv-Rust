//! Only the enrolled Helper can own the per-account launchd job or systemd unit.
#![cfg(any(target_os = "macos", target_os = "linux"))]

#[cfg(target_os = "macos")]
const NOFOLLOW: libc::c_int = libc::O_NOFOLLOW_ANY;
#[cfg(target_os = "linux")]
const NOFOLLOW: libc::c_int = libc::O_NOFOLLOW;
#[cfg(target_os = "macos")]
const OPEN: &str = "/usr/bin/open";
#[cfg(target_os = "linux")]
const OPEN: &str = "/usr/bin/xdg-open";
mod config;
mod discovery;
mod helper;
mod service;
mod users;
use flyenv_core::version_preferences;
use flyenv_module_api::{
    module::{
        ConfigProvider, InstallationProvider, ModuleManifest, ModuleOperation, ServiceProvider,
        SoftwareModule,
    },
    package_catalog::{BrewLookup, CatalogSpec, PortQuery},
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::{ServiceAction, ServiceStatus},
};
use flyenv_platform::{
    command::command_output,
    discovery_env::DiscoveryEnvironment,
    interfaces,
    scan::ScanControl,
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use rand::distr::{Alphanumeric, SampleString};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    net::Ipv4Addr,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex},
    time::Duration,
};
use users::User;

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "pure-ftpd",
    capabilities: &["installations", "service", "config", "packageCatalog"],
};
pub struct PureFtpd {
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,
    environment: Arc<DiscoveryEnvironment>,
    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, discovery::Installed>>,
    files: Mutex<()>,
    service: Mutex<service::ManagedJob>,
    inspect_job: fn() -> Result<Option<service::Job>>,
    helper: Box<dyn helper::Helper>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}
#[derive(Serialize)]
struct State {
    users: Vec<User>,
    revision: String,
    port: u16,
    addresses: Vec<Ipv4Addr>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Save {
    bin: PathBuf,
    item: User,
    revision: String,
    editing: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    user: String,
    revision: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Remove {
    bin: PathBuf,
    user: String,
    revision: String,
}

impl PureFtpd {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        environment: Arc<DiscoveryEnvironment>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, MANIFEST.type_flag)?;
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            cache,
            environment,
            scans: Default::default(),
            verified: Default::default(),
            files: Default::default(),
            service: Default::default(),
            inspect_job: service::inspect_job,
            helper: Box::new(helper::System),
        })
    }
    fn verify(&self, bin: &Path) -> Result<discovery::Installed> {
        let rows = lock(&self.verified)?;
        let item = rows
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified Pure-FTPd installation"))?;
        if item.version.is_empty()
            || bin.canonicalize()?.as_path() != bin
            || Fingerprint::read(bin)? != item.fingerprint
        {
            return Err(Error::new(
                "selection",
                "Refresh the Pure-FTPd installation list",
            ));
        }
        Ok(item.clone())
    }
    fn accounts(&self) -> Result<State> {
        let _files = lock(&self.files)?;
        let (users, revision) = users::list(&self.owner.path)?;
        Ok(State {
            users,
            revision,
            port: self.port()?,
            addresses: interfaces::addresses(),
        })
    }
    fn update(&self, bin: &Path, apply: impl FnOnce(&Path, &Path) -> Result<()>) -> Result<bool> {
        let service = self.account_guard(bin)?;
        let _files = lock(&self.files)?;
        let installed = self.verify(bin)?;
        if self.get_preferences()?.selected != bin.to_string_lossy() {
            return Err(Error::new(
                "selection",
                "Selected Pure-FTPd installation changed",
            ));
        }
        self.init_config()?;
        apply(&self.owner.path, &installed.install_dir)?;
        // A stopped module has no online database. Start sends this snapshot.
        // Never refresh another application's per-UID job.
        let refreshed = users::inputs(&self.owner.path).and_then(|data| {
            if self.can_refresh(&service, bin)? {
                self.helper.refresh(&data)
            } else {
                Ok(())
            }
        });
        refreshed.map_err(refresh_failure)?;
        Ok(true)
    }
    fn open(&self, target: Target) -> Result<bool> {
        let (rows, revision) = users::list(&self.owner.path)?;
        let directory = rows
            .into_iter()
            .find(|row| row.user == target.user && revision == target.revision)
            .ok_or_else(|| Error::new("stale", "Refresh FTP accounts"))?
            .dir;
        let dir = Path::new(&directory);
        if !dir.is_absolute() || !dir.is_dir() {
            return Err(Error::new("directory", "Expected a directory"));
        }
        Ok(command_output(
            Command::new(OPEN).arg(dir.canonicalize()?),
            Duration::from_secs(8),
        )?
        .status
        .success())
    }
}
// Preserve the one error that identifies a pre-dispatch failure. The bridge
// can offer installation while the editor still reports the local save.
fn refresh_failure(error: Error) -> Error {
    let code = if error.code == "helperUnavailable" {
        "helperUnavailable"
    } else {
        "ftpRefresh"
    };
    Error::new(
        code,
        "Account saved locally. The Helper could not confirm the active user database.",
    )
}
impl VersionPreferencesProvider for PureFtpd {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        version_preferences::save(&self.owner.path, value, |bin| {
            self.verify(bin).map(|_| true)
        })
    }
}
impl SoftwareModule for PureFtpd {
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
        _version: Option<&str>,
        _bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        if !logs {
            return Ok([config::ACTIVE, config::DEFAULT]
                .into_iter()
                .map(|name| (name.into(), self.owner.path.join(name)))
                .collect());
        }
        // Pure-FTPd uses syslog.
        Ok(Vec::new())
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }
    fn package_catalog(&self) -> Option<CatalogSpec> {
        Some(CatalogSpec {
            package: "pure-ftpd",
            port_package: Some(PortQuery {
                installed: Some(|_| {
                    Path::new("/opt/local/bin/pure-pw").exists()
                        || Path::new("/opt/local/sbin/pure-ftpd").exists()
                }),
                ..PortQuery::from("pure-ftpd")
            }),
            brew_lookup: BrewLookup::Direct,
            row_actions: true,
            official_brew: None,
            port_description: "Pure-FTPd is a fast, production-quality, standard-conformant FTP (SSL/TLS) server, based upon Troll-FTPd.",
            port_version: None,
            port_companions: None,
        })
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("accounts", |_: Empty| self.accounts()),
            ModuleOperation::new("password", |_: Empty| {
                Ok(Alphanumeric.sample_string(&mut rand::rng(), 16))
            }),
            ModuleOperation::new("open", |req: Target| self.open(req)),
            ModuleOperation::new("save", |req: Save| {
                self.update(&req.bin, |root, install_dir| {
                    users::save(root, install_dir, &req.revision, req.item, req.editing)
                })
            }),
            ModuleOperation::new("remove", |req: Remove| {
                self.update(&req.bin, |root, install_dir| {
                    users::remove(root, install_dir, &req.revision, &req.user)
                })
            }),
        ]
    }
    fn shutdown(&self) -> Result<()> {
        self.shutdown_owned()
    }
}
#[cfg(test)]
mod tests;
