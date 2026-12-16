//! n8n on macOS. The service, owner setup and npm PTY have separate lifetimes.
#![cfg(target_os = "macos")]
mod bootstrap;
mod db;
mod discovery;
mod document;
mod env;
mod manager;
mod reset;
mod service;
mod users;
use flyenv_core::{service::OwnedService, version_preferences};
use flyenv_module_api::{
    module::{
        ConfigProvider, InstallationProvider, LogProvider, ModuleManifest, ModuleOperation,
        ServiceProvider, SoftwareModule,
    },
    preferences::{VersionPreferences, VersionPreferencesProvider},
};
use flyenv_platform::{
    scan::ScanControl,
    version_cache::{Fingerprint, VersionCache},
};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use flyenv_terminal::TerminalManager;
use serde::Deserialize;
use std::ffi::OsString;
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "n8n",
    capabilities: &["installations", "service", "config", "logs", "terminal"],
};
fn invalid() -> Error {
    Error::new("argument", "Invalid n8n request")
}
fn conflict() -> Error {
    Error::new(
        "conflict",
        "The n8n configuration or database has changed. Refresh and try again.",
    )
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}
struct Profile {
    home: PathBuf,
    fixture: bool,
    search: OsString,
}
pub struct N8n {
    terminals: Arc<TerminalManager>,
    manager: manager::Manager,
    bootstrap: Mutex<Option<bootstrap::Bootstrap>>,
    search: Mutex<Option<OsString>>,
    owner: ManagedDirectory,
    cache: Arc<VersionCache>,

    scans: ScanControl,
    verified: Mutex<BTreeMap<PathBuf, discovery::Verified>>,
    files: Mutex<()>,
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    runtime: Mutex<Option<Arc<service::Plan>>>,
}

impl N8n {
    pub fn new(
        root: &Path,
        cache: Arc<VersionCache>,
        terminals: Arc<TerminalManager>,
    ) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "n8n")?;
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        owner.create_subdirectory(Path::new("runtime"))?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            cache,
            terminals,
            manager: Default::default(),
            bootstrap: Default::default(),
            search: Default::default(),
            scans: Default::default(),
            verified: Default::default(),
            files: Default::default(),
            operation: Default::default(),
            service: Default::default(),
            runtime: Default::default(),
        })
    }
    fn profile(&self, force: bool) -> Result<Profile> {
        if let Some(base) = std::env::var_os("FLYENV_POC_HOME") {
            let parent = PathBuf::from(base).canonicalize()?;
            if self.owner.path.parent() != Some(parent.as_path()) {
                return Err(invalid());
            }
            let home = self.owner.create_subdirectory(Path::new("home"))?;
            let search = std::env::join_paths([
                home.join("bin"),
                PathBuf::from("/usr/bin"),
                PathBuf::from("/bin"),
            ])
            .map_err(|_| invalid())?;
            return Ok(Profile {
                home,
                search,
                fixture: true,
            });
        }
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|h| h.is_absolute() && h.parent().is_some())
            .ok_or_else(invalid)?;
        let mut state = lock(&self.search)?;
        if force || state.is_none() {
            let (_, dirs) = flyenv_platform::macos_login::read(std::env::vars_os().collect())?;
            *state = Some(std::env::join_paths(dirs).map_err(|_| invalid())?);
        }
        Ok(Profile {
            home,
            fixture: false,
            search: state.clone().ok_or_else(invalid)?,
        })
    }
    fn verified_version(&self, bin: &Path) -> Result<String> {
        let rows = lock(&self.verified)?;
        let install = rows
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Select a verified n8n installation"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&install.identity)
        {
            return Err(Error::new(
                "selection",
                "The n8n executable changed; refresh installed versions",
            ));
        }
        Ok(install.version.clone())
    }
}
impl VersionPreferencesProvider for N8n {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        version_preferences::save(&self.owner.path, value, |path| {
            Ok(lock(&self.verified)?.contains_key(path))
        })
    }
}
impl SoftwareModule for N8n {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }
    fn picked_service_data_directory(&self, _: &Path, path: &Path) -> Result<PathBuf> {
        self.choose(path, false)
    }
    fn service(&self) -> Option<&dyn ServiceProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    fn managed_files(
        &self,
        version: Option<&str>,
        _bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        if !logs {
            return Ok([document::MAIN, document::DEFAULT]
                .into_iter()
                .map(|name| (name.into(), self.owner.path.join(name)))
                .collect());
        }
        let version = version.unwrap_or_default().trim().replace(' ', "");
        if version.is_empty() {
            return Ok(Vec::new());
        }
        ["start-out", "start-error"]
            .into_iter()
            .map(|stream| {
                Ok((
                    stream.into(),
                    self.log_path(&format!("{stream}:{version}"))?,
                ))
            })
            .collect()
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        let mut ops = self.manager_operations();
        ops.extend(self.user_operations());
        ops.push(ModuleOperation::new("webUrl", |_: Empty| self.web_url()));
        ops
    }
    fn shutdown(&self) -> Result<()> {
        let _guard = lock(&self.operation)?;
        self.stop(flyenv_module_api::service::ServiceAction::Stop)
            .map(|_| ())
    }
}
impl Drop for N8n {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
#[cfg(test)]
mod tests;
