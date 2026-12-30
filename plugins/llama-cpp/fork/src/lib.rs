//! Native backend for the official llama.cpp Metal runtime and local models.
#![cfg(target_os = "macos")]
mod gguf;
mod hub;
mod launch;
mod legacy;
mod models;
mod operations;
mod options;
mod probes;
mod profiles;
mod runtime;
mod service;

use flyenv_core::{
    download::{Progress, Transfer},
    service::OwnedService,
    version_preferences,
};
use flyenv_module_api::{
    download::{ReleaseInfo, TransferState},
    module::{
        InstallationProvider, LogProvider, ModuleManifest, ModuleOperation, ServiceProvider,
        SoftwareModule, VersionProvider,
    },
    preferences::{VersionPreferences, VersionPreferencesProvider},
    service::Installation,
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
    type_flag: "llama-cpp",
    capabilities: &["installations", "service", "versions", "logs"],
};

pub struct LlamaModule {
    owner: ManagedDirectory,
    catalog: Arc<models::Catalogue>,
    profiles: profiles::Profiles,
    hub: Arc<hub::Hub>,
    download: hub::Download,
    probes: probes::Probes,
    legacy_plan: Mutex<Option<legacy::Plan>>,
    transfers: Mutex<BTreeMap<String, Arc<Transfer>>>,
    // Serializes installation admission, starts, stops, settings and deletion.
    // Independent transfers keep their own publication/cancellation locks.
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    running: Mutex<Option<service::Running>>,
    last: Mutex<Option<launch::Prepared>>,
    withdrawing: Box<dyn Fn() -> bool + Send + Sync>,
}

impl LlamaModule {
    pub fn new(root: &Path) -> Result<Self> {
        let owner = ManagedDirectory::open(root, MANIFEST.type_flag)?;
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        let profiles = profiles::Profiles::new(&owner.path)?;
        legacy::recover_at_startup(&owner.path, &profiles)?;
        legacy::adopt(&owner.path)?;
        let catalog = Arc::new(models::Catalogue::open(&owner.path)?);
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            catalog,
            profiles,
            hub: Arc::default(),
            download: Default::default(),
            probes: Default::default(),
            legacy_plan: Default::default(),
            transfers: Default::default(),
            operation: Default::default(),
            service: Default::default(),
            running: Default::default(),
            last: Default::default(),
            withdrawing: Box::new(|| false),
        })
    }

    pub fn with_withdrawal(
        mut self,
        withdrawing: impl Fn() -> bool + Send + Sync + 'static,
    ) -> Self {
        self.withdrawing = Box::new(withdrawing);
        self
    }

    fn live_transfer(task: &Transfer) -> Result<bool> {
        Ok(matches!(
            task.snapshot()?.state,
            TransferState::Downloading | TransferState::Verifying | TransferState::Installing
        ))
    }

    fn runtime_installing(&self) -> Result<bool> {
        for task in lock(&self.transfers)?.values() {
            if Self::live_transfer(task)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn runtime_transfer(&self, version: &str) -> Result<Arc<Transfer>> {
        runtime::target(&self.owner.path, version)?;
        let mut tasks = lock(&self.transfers)?;
        if let Some(task) = tasks.get(version) {
            return Ok(task.clone());
        }
        if tasks.len() >= 128 {
            let retired = tasks
                .iter()
                .find_map(|(version, task)| {
                    matches!(Self::live_transfer(task), Ok(false)).then(|| version.clone())
                })
                .ok_or_else(|| Error::new("busy", "Too many llama.cpp downloads"))?;
            tasks.remove(&retired);
        }
        Ok(tasks.entry(version.into()).or_default().clone())
    }

    fn stop_runtime_if_running(&self, path: &Path) -> Result<()> {
        let status = self.status()?;
        if status.bin.as_ref().is_some_and(|bin| bin.starts_with(path))
            && lock(&self.service)?.has_child()
        {
            self.stop_owned(status.bin.as_deref())?;
        }
        Ok(())
    }

    fn install_runtime(&self, version: &str, channel: runtime::Channel) -> Result<Progress> {
        let _guard = lock(&self.operation)?;
        let destination = runtime::target(&self.owner.path, version)?;
        let task = self.runtime_transfer(version)?;
        if Self::live_transfer(&task)? {
            return task.snapshot();
        }
        self.stop_runtime_if_running(&destination)?;
        let root = self.owner.path.clone();
        let release = version.to_owned();
        let lease = self.owner.lease.clone();
        task.start_replacement(version, &destination, move |ctx| {
            let _lease = lease;
            runtime::install(&root, &release, channel, ctx)
        })
    }

    fn remove_runtime(&self, version: &str, identity: Option<&str>) -> Result<()> {
        let _guard = lock(&self.operation)?;
        let identity = identity
            .ok_or_else(|| Error::new("ownership", "Refresh and confirm the installed runtime"))?;
        self.runtime_transfer(version)?.while_idle(|| {
            let destination = runtime::check_removal(&self.owner.path, version, identity)?;
            self.stop_runtime_if_running(&destination)?;
            runtime::remove(&self.owner.path, version, identity)
        })
    }
}

impl InstallationProvider for LlamaModule {
    fn scan(&self, _directories: &[PathBuf]) -> Result<Vec<Installation>> {
        Ok(runtime::scan(&self.owner.path)?
            .into_iter()
            .map(|item| Installation {
                version: item.release,
                source: "Static".into(),
                bin: item.bin,
                install_dir: item.path,
                in_path: false,
                in_environment: false,
                aliases: Vec::new(),
                paths: BTreeMap::new(),
                components: BTreeMap::from([
                    ("backend".into(), item.backend),
                    ("runtimeNote".into(), item.note),
                    ("identity".into(), item.identity),
                ]),
            })
            .collect())
    }
}

impl VersionPreferencesProvider for LlamaModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }

    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _guard = lock(&self.operation)?;
        version_preferences::save(&self.owner.path, value, |path| {
            Ok(runtime::verify(&self.owner.path, path).is_ok())
        })
    }
}

impl VersionProvider for LlamaModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        runtime::catalog(&self.owner.path, runtime::Channel::Stable, false)
    }

    fn install(&self, version: &str) -> Result<Progress> {
        self.install_runtime(version, runtime::Channel::Stable)
    }

    fn progress(&self) -> Result<Progress> {
        let tasks = lock(&self.transfers)?;
        let mut rows = tasks
            .values()
            .map(|task| task.snapshot())
            .collect::<Result<Vec<_>>>()?;
        Ok(rows.pop().unwrap_or_default())
    }

    fn cancel(&self) -> Result<Progress> {
        let tasks = lock(&self.transfers)?;
        let mut current = None;
        for task in tasks.values() {
            if Self::live_transfer(task)? {
                if current.is_some() {
                    return Err(Error::new(
                        "selection",
                        "Select the runtime download to cancel",
                    ));
                }
                current = Some(task);
            }
        }
        current.map_or(Ok(Progress::default()), |t| t.cancel())
    }

    fn uninstall(&self, version: &str) -> Result<()> {
        self.remove_runtime(version, None)
    }

    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        self.remove_runtime(version, identity).map(|()| None)
    }
}

impl SoftwareModule for LlamaModule {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn installations(&self) -> Option<&dyn InstallationProvider> {
        Some(self)
    }
    fn service(&self) -> Option<&dyn ServiceProvider> {
        Some(self)
    }
    fn versions(&self) -> Option<&dyn VersionProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    fn preferences(&self) -> Option<&dyn VersionPreferencesProvider> {
        Some(self)
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        self.actions()
    }

    fn shutdown(&self) -> Result<()> {
        let _guard = lock(&self.operation)?;
        let mut errors = Vec::new();
        if let Err(error) = self.stop_owned(None) {
            errors.push(error.message);
        }
        if let Err(error) = self.download.shutdown(Duration::from_secs(4)) {
            errors.push(error.message);
        }
        for transfer in lock(&self.transfers)?.values() {
            if let Err(error) = transfer.shutdown(Duration::from_secs(4)) {
                errors.push(error.message);
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(Error::new("shutdown", errors.join("\n")))
        }
    }
}
