use flyenv_module_api::module::{ModuleManifest, SoftwareModule};
use flyenv_shared::{Error, Result, lock};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

type Module = Arc<dyn SoftwareModule>;
type Factory = Box<dyn Fn() -> Result<Module> + Send + Sync>;

struct Entry {
    lists: crate::installed::ListCache,
    scan_environment: &'static [&'static str],
    manifest: ModuleManifest,
    create: Factory,
    instance: Mutex<Option<Module>>,
    lifecycle: std::sync::RwLock<()>,
    preferences: Mutex<()>,
}

#[derive(Default)]
pub struct ModuleRegistry {
    pub(crate) admission: Arc<crate::admission::Admission>,
    restarts: std::sync::RwLock<()>,
    entries: BTreeMap<&'static str, Entry>,
    pub(crate) environment: Option<Arc<flyenv_platform::discovery_env::DiscoveryEnvironment>>,
}

fn identifier(value: &str) -> bool {
    value.starts_with(|c: char| c.is_ascii_alphabetic())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
impl ModuleRegistry {
    pub(crate) fn with_environment(
        environment: Arc<flyenv_platform::discovery_env::DiscoveryEnvironment>,
    ) -> Self {
        Self {
            environment: Some(environment),
            ..Self::default()
        }
    }

    pub fn register(
        &mut self,
        manifest: ModuleManifest,
        create: impl Fn() -> Result<Module> + Send + Sync + 'static,
    ) -> Result<()> {
        self.register_with_scan_environment(manifest, &[], create)
    }

    pub(crate) fn register_with_scan_environment(
        &mut self,
        manifest: ModuleManifest,
        scan_environment: &'static [&'static str],
        create: impl Fn() -> Result<Module> + Send + Sync + 'static,
    ) -> Result<()> {
        if self.entries.contains_key(manifest.type_flag) {
            return Err(Error::new("duplicate_module", manifest.type_flag));
        }
        let id = manifest.type_flag;
        if !identifier(id)
            || matches!(id, "terminal" | "settings" | "application")
            || id.ends_with("Preferences")
        {
            return Err(Error::new("manifest", id));
        }
        for (index, cap) in manifest.capabilities.iter().enumerate() {
            if !matches!(
                *cap,
                "installations"
                    | "service"
                    | "projectServices"
                    | "check"
                    | "versions"
                    | "packageCatalog"
                    | "config"
                    | "logs"
                    | "terminal"
            ) || manifest.capabilities[..index].contains(cap)
            {
                return Err(Error::new("manifest", cap));
            }
        }
        if manifest.capabilities.contains(&"packageCatalog") {
            self.environment.get_or_insert_with(Default::default);
        }
        self.entries.insert(
            manifest.type_flag,
            Entry {
                lists: Default::default(),
                scan_environment,
                manifest,
                create: Box::new(create),
                instance: Mutex::default(),
                lifecycle: Default::default(),
                preferences: Default::default(),
            },
        );
        Ok(())
    }

    pub fn manifests(&self) -> Vec<ModuleManifest> {
        self.entries.values().map(|entry| entry.manifest).collect()
    }

    #[cfg(unix)]
    pub(crate) fn loaded(&self, id: &str) -> Option<Module> {
        self.entries.get(id)?.instance.lock().ok()?.clone()
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn dormant(&self, id: &str) -> bool {
        self.entries
            .get(id)
            .is_some_and(|entry| entry.instance.lock().is_ok_and(|slot| slot.is_none()))
    }

    pub fn get(&self, id: &str) -> Result<Module> {
        let entry = self
            .entries
            .get(id)
            .ok_or_else(|| Error::new("unknown_module", id))?;
        let mut slot = lock(&entry.instance)?;
        if let Some(module) = slot.as_ref() {
            return Ok(module.clone());
        }
        let module = (entry.create)()?;
        let actual = module.manifest();
        if actual.type_flag != id || actual.capabilities != entry.manifest.capabilities {
            return Err(Error::new("manifest", id));
        }
        if actual.capabilities.contains(&"projectServices") {
            let exported = module.operations();
            if ["projectStatuses", "projectStart", "projectStop"]
                .iter()
                .any(|method| !exported.iter().any(|op| op.name == *method))
            {
                return Err(Error::new("manifest", "Missing project service operations"));
            }
        }
        for (cap, present) in [
            ("installations", module.installations().is_some()),
            ("check", module.check_provider().is_some()),
            ("service", module.service().is_some()),
            ("versions", module.versions().is_some()),
            ("packageCatalog", module.package_catalog().is_some()),
            ("config", module.config().is_some()),
            ("logs", module.logs().is_some()),
        ] {
            if actual.capabilities.contains(&cap) != present {
                return Err(Error::new("manifest", cap));
            }
        }
        let mut names = std::collections::BTreeSet::new();
        for operation in module.operations() {
            if !identifier(operation.name) || !names.insert(operation.name) {
                return Err(Error::new("manifest", operation.name));
            }
        }
        *slot = Some(module.clone());
        Ok(module)
    }

    pub(crate) fn invalidate_lists(&self) -> Result<()> {
        for entry in self.entries.values() {
            entry.lists.invalidate()?;
        }
        Ok(())
    }

    pub(crate) fn preferences_saved(&self, id: &str, dirs: &[std::path::PathBuf]) -> Result<()> {
        if let Some(entry) = self.entries.get(id) {
            entry.lists.preferences_saved(dirs)?;
        }
        Ok(())
    }

    pub(crate) fn with_version_preferences<T>(
        &self,
        id: &str,
        action: impl FnOnce() -> Result<T>,
    ) -> Result<T> {
        let entry = self
            .entries
            .get(id)
            .ok_or_else(|| Error::new("unknown_module", id))?;
        let _guard = lock(&entry.preferences)?;
        action()
    }

    #[cfg(any(windows, target_os = "macos"))]
    pub(crate) fn command_item(
        &self,
        id: &str,
        bin: &std::path::Path,
    ) -> Result<crate::installed::CommandSelection> {
        let entry = self
            .entries
            .get(id)
            .ok_or_else(|| Error::new("unknown_module", id))?;
        let stale = || Error::new("selection", "Refresh the installation list");
        let module = lock(&entry.instance)?
            .as_ref()
            .map(Arc::clone)
            .ok_or_else(stale)?;
        entry
            .lists
            .command_item(bin, module.installations().ok_or_else(stale)?)
    }

    pub(crate) fn installation_directory(
        &self,
        id: &str,
        bin: &std::path::Path,
    ) -> Result<std::path::PathBuf> {
        let entry = self
            .entries
            .get(id)
            .ok_or_else(|| Error::new("unknown_module", id))?;
        entry.lists.installation_directory(bin)
    }

    pub(crate) fn observe_environment(&self) -> u64 {
        self.environment.as_ref().map_or(0, |env| env.generation())
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn cached_list(&self, id: &str) -> Result<crate::installed::InstalledList> {
        let entry = self
            .entries
            .get(id)
            .ok_or_else(|| Error::new("unknown_module", id))?;
        let mut list = entry.lists.snapshot()?;
        list.module = id.to_owned();
        Ok(list)
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn scan_identities(
        &self,
        list: &crate::installed::InstalledList,
    ) -> Result<Option<crate::installed::Identities>> {
        self.entries
            .get(list.module.as_str())
            .ok_or_else(|| Error::new("unknown_module", &list.module))?
            .lists
            .scan_identities(list)
    }

    pub(crate) fn installed(
        &self,
        id: &str,
        dirs: &[std::path::PathBuf],
        mode: crate::installed::QueryMode,
        batch: &flyenv_shared::directory_batch::DirectoryBatch,
        generation: u64,
    ) -> Result<crate::installed::InstalledList> {
        let entry = self
            .entries
            .get(id)
            .ok_or_else(|| Error::new("unknown_module", id))?;
        if !entry.manifest.capabilities.contains(&"installations") {
            return Err(Error::new("unsupported_capability", "scan"));
        }
        let revision = || -> Result<u64> {
            Ok(lock(&entry.instance)?
                .as_ref()
                .and_then(|m| m.installations())
                .map_or(0, |p| p.installation_revision()))
        };
        let before = revision()?;
        entry.lists.query(
            id,
            mode,
            crate::installed::ScanInputs::new(dirs, before, generation, entry.scan_environment),
            || {
                let module = self.get(id)?;
                let rows = module
                    .installations()
                    .ok_or_else(|| Error::new("unsupported_capability", "scan"))?
                    .scan_report_in_batch(dirs, batch)?;
                if revision()? != before
                    || self
                        .environment
                        .as_ref()
                        .is_some_and(|env| env.current_generation() != generation)
                {
                    return Err(Error::new(
                        "superseded",
                        "Installation changed during query",
                    ));
                }
                Ok(rows)
            },
        )
    }

    fn lifecycle(&self, id: &str) -> Result<&std::sync::RwLock<()>> {
        self.entries
            .get(id)
            .map(|entry| &entry.lifecycle)
            .ok_or_else(|| Error::new("unknown_module", id))
    }

    // Ordinary controls remain concurrent: the provider arbitrates explicit
    // intent against a saved restart. Only a compound sequence needs exclusivity.
    pub(crate) fn with_service_control<T>(
        &self,
        id: &str,
        action: impl FnOnce() -> Result<T>,
    ) -> Result<T> {
        let _guard = self
            .lifecycle(id)?
            .read()
            .map_err(|_| Error::new("service", "Unknown service operation state"))?;
        action()
    }

    // Order: package launch permit (when needed), one module's lifecycle,
    // then the restart guard. Never take an ownership snapshot inside this scope.
    #[cfg(target_os = "macos")]
    pub(crate) fn with_service_sequence<T>(
        &self,
        id: &str,
        action: impl FnOnce() -> Result<T>,
    ) -> Result<T> {
        let _guard = self
            .lifecycle(id)?
            .write()
            .map_err(|_| Error::new("service", "Unknown service operation state"))?;
        self.with_restart(action)
    }

    // Site and project edits may restart an existing owner, but never start
    // a stopped service. Keep the stop/restart gap out of ownership snapshots.
    pub(crate) fn with_restart<T>(&self, action: impl FnOnce() -> Result<T>) -> Result<T> {
        let _guard = self
            .restarts
            .read()
            .map_err(|_| Error::new("service", "Unknown restart state"))?;
        action()
    }

    pub(crate) fn owned_services(
        &self,
    ) -> Result<Vec<flyenv_core::package_manager::homebrew::OwnedService>> {
        let _guard = self
            .restarts
            .write()
            .map_err(|_| Error::new("service", "Unknown restart state"))?;
        let mut states = Vec::new();
        for entry in self.entries.values() {
            let project = entry.manifest.capabilities.contains(&"projectServices");
            if !project && !entry.manifest.capabilities.contains(&"service") {
                continue;
            }
            let Some(module) = lock(&entry.instance)?.clone() else {
                continue;
            };
            // Use one cached list per owner, without starting a scan or re-probing versions.
            let known = entry.lists.known_installations()?;
            let mut append = |status: flyenv_module_api::service::ServiceStatus,
                              supports_upgrade_stop|
             -> Result<()> {
                let version = status
                    .bin
                    .as_deref()
                    .and_then(|bin| known.iter().find(|row| row.bin == bin))
                    .map(|row| row.version.clone());
                states.push(flyenv_core::package_manager::homebrew::OwnedService {
                    module: entry.manifest.type_flag,
                    status,
                    version,
                    supports_upgrade_stop,
                });
                Ok(())
            };
            if let Some(owner) = module.mcp_service() {
                for status in owner.owned_statuses()? {
                    append(status, owner.supports_upgrade_stop())?;
                }
            }
            if project {
                for status in module.owned_project_statuses()? {
                    append(status, false)?;
                }
            }
        }
        Ok(states)
    }

    pub fn shutdown(&self) -> Result<()> {
        let mut first_error = None;
        for entry in self.entries.values() {
            let module = lock(&entry.instance)?.clone();
            if let Some(module) = module
                && let Err(error) = module.shutdown()
            {
                first_error.get_or_insert(error);
            }
        }
        first_error.map_or(Ok(()), Err)
    }
}

#[cfg(test)]
mod restart_tests {
    use super::*;
    use std::{sync::mpsc, thread, time::Duration};

    #[test]
    fn ownership_snapshot_waits_through_a_restart_gap() {
        let registry = ModuleRegistry::default();
        let (entered, pending) = mpsc::channel();
        let (done, result) = mpsc::channel();
        thread::scope(|scope| {
            registry
                .with_restart(|| {
                    let modules = &registry;
                    scope.spawn(move || {
                        entered.send(()).unwrap();
                        done.send(modules.owned_services()).unwrap();
                    });
                    pending.recv_timeout(Duration::from_secs(2)).unwrap();
                    assert!(matches!(
                        result.recv_timeout(Duration::from_millis(100)),
                        Err(mpsc::RecvTimeoutError::Timeout)
                    ));
                    Ok(())
                })
                .unwrap();
            assert!(
                result
                    .recv_timeout(Duration::from_secs(2))
                    .unwrap()
                    .unwrap()
                    .is_empty()
            );
        });
    }
}
