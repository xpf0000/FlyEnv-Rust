//! Only the bundled native implementation of an approved package may run.
//! A matching filename, display name or module ID alone confers no capability.
mod args;
mod tools;
use super::{
    Catalog, Report,
    disk::Scope,
    inspect, state,
    workers::{Descriptor, Installation, Registry},
};
use crate::registry::ModuleRegistry;
use flyenv_shared::{Error, Result, lock};
use serde::Deserialize;
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, Mutex},
};
const ID: &str = "ai-memory";
// FlyEnv c39c72d plugins/ai-memory/plugin.json with the two packaged .mjs entries.
static MANIFEST: LazyLock<serde_json::Result<Value>> =
    LazyLock::new(|| serde_json::from_str(include_str!("ai-memory.json")));
fn unavailable() -> Error {
    Error::new(
        "plugin_unavailable",
        "The native plugin adapter is unavailable",
    )
}
fn binary() -> Option<PathBuf> {
    #[cfg(debug_assertions)]
    if let Some(path) = std::env::var_os("FLYENV_PLUGIN_WORKER_BIN") {
        return Some(PathBuf::from(path));
    }
    let exe = std::env::current_exe().ok()?;
    let contents = exe.parent()?.parent()?;
    if contents.file_name()? != "Contents" {
        return None;
    }
    Some(contents.join("Helpers/flyenv-plugin-worker"))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MemoryRequest {
    pub(super) method: String,
    pub(super) args: Vec<Value>,
}
pub(super) struct Runtime {
    pub(super) registry: Arc<Registry>,
    pub(super) shortcuts: std::sync::RwLock<()>,
    active: Mutex<Option<Installation>>,
    audit: Mutex<super::audit::Audit>,
    // Service adapters and desktop preferences always receive userData.
    // Packages and dedicated worker directories belong to Catalog.root.
    pub(super) root: PathBuf,
    pub(super) services: super::services::Services,
    executable: PathBuf,
}
impl Runtime {
    pub(super) fn new(root: &Path, installation_root: &Path) -> Self {
        let executable = binary().unwrap_or_default();
        let root = root
            .canonicalize()
            .ok()
            .or_else(|| Some(root.parent()?.canonicalize().ok()?.join(root.file_name()?)))
            .unwrap_or_else(|| root.to_owned());
        Self {
            registry: Arc::new(Registry::beneath(
                executable.clone(),
                installation_root.to_owned(),
            )),
            shortcuts: Default::default(),
            services: Default::default(),
            active: Mutex::new(None),
            audit: Mutex::default(),
            root,
            executable,
        }
    }
    fn available(&self) -> bool {
        self.executable.is_absolute()
            && self
                .executable
                .symlink_metadata()
                .is_ok_and(|m| m.is_file())
    }
    fn authorize(&self, dir: &Scope, report: &Report) -> Result<bool> {
        if !self.available() {
            return Ok(false);
        }
        let Some(row) = report.items.iter().find(|row| {
            row.id == ID
                && row.module == ID
                && row.version == "0.1.5"
                && row.enabled_preference != Some(false)
                && row.eligibility == "capabilitiesUnverified"
        }) else {
            return Ok(false);
        };
        let records = state::load(dir)?;
        if records["plugins"][ID]["source"] != "official" {
            return Ok(false);
        }
        let raw = dir.text(
            &Path::new(&row.relative_path).join("plugin.json"),
            1024 * 1024,
        )?;
        let expected = MANIFEST.as_ref().map_err(|_| unavailable())?;
        Ok(serde_json::from_str::<Value>(&raw).is_ok_and(|manifest| &manifest == expected))
    }
    pub(super) fn annotate(&self, dir: &Scope, report: &mut Report) -> Result<()> {
        if self.authorize(dir, report)? {
            for item in &mut report.items {
                if item.id == ID && item.eligibility == "capabilitiesUnverified" {
                    item.executable = true;
                    self.register_tools();
                }
            }
        }
        Ok(())
    }
    // Close before taking the disk transaction. The final dispatch check holds
    // the registry mutex while reading the catalog, always in that order.
    pub(super) fn replacing(
        &self,
        id: &str,
        change: impl FnOnce() -> Result<bool>,
    ) -> Result<bool> {
        if let Some(slot) = self.services.slot(id) {
            return slot.replacing(change);
        }
        if id == super::shortcuts::ID {
            let _change = self.shortcuts.write().map_err(|_| unavailable())?;
            return change();
        }
        if id != ID {
            return change();
        }
        let mut active = lock(&self.active)?;
        let Some(registered) = active.as_ref() else {
            return change();
        };
        self.registry.close(ID)?;
        let generation = &registered.install_generation;
        match change() {
            Ok(value) => {
                self.registry.unregister(ID, generation)?;
                *active = None;
                Ok(value)
            }
            Err(error) => {
                if let Err(reopen) = self.registry.reopen(ID, generation) {
                    return Err(Error::new("plugin_recovery", format!("{error}. {reopen}")));
                }
                Err(error)
            }
        }
    }
}
impl Catalog {
    fn authorized(&self, modules: &ModuleRegistry) -> Result<()> {
        self.root.transaction(|dir| {
            let report = inspect::scan(dir, modules)?;
            if !self.runtime.authorize(dir, &report)? {
                return Err(unavailable());
            }
            for relative in [Path::new("plugin-data"), Path::new("plugin-data/ai-memory")] {
                if !dir.exists(relative)? {
                    break;
                }
                dir.directory_identity(relative)?;
            }
            Ok(())
        })
    }
    fn capture(&self, modules: &ModuleRegistry) -> Result<Descriptor> {
        {
            let mut active = lock(&self.runtime.active)?;
            self.authorized(modules)?;
            if active.is_none() {
                let installation = Installation {
                    plugin_id: ID.into(),
                    module_id: ID.into(),
                    data_root: self.root.path().join("plugin-data").join(ID),
                    install_generation: uuid::Uuid::new_v4().to_string(),
                };
                self.runtime.registry.register(installation.clone())?;
                *active = Some(installation);
            }
        }
        let descriptor = self.runtime.registry.capture(ID)?;
        if descriptor.installation.data_root != self.root.path().join("plugin-data").join(ID) {
            return Err(unavailable());
        }
        Ok(descriptor)
    }
    pub(crate) fn memory(&self, modules: &ModuleRegistry, request: MemoryRequest) -> Result<Value> {
        if request.method == "diagnostics" && request.args.is_empty() {
            self.authorized(modules)?;
            return Ok(lock(&self.runtime.audit)?.list(ID));
        }
        if matches!(
            request.method.as_str(),
            "readPreferences"
                | "writePreferences"
                | "rules"
                | "installRules"
                | "openDirectory"
                | "openTerminal"
        ) {
            self.authorized(modules)?;
            return super::memory::desktop(&self.runtime.root, &request);
        }
        if !matches!(
            request.method.as_str(),
            "search"
                | "get"
                | "store"
                | "update"
                | "forget"
                | "runtimeInfo"
                | "listProjects"
                | "callForProject"
                | "universe"
                | "universeForProject"
                | "relinkProject"
                | "inspectRecovery"
                | "backup"
                | "restoreBackup"
                | "maintenanceResult"
        ) {
            return Err(Error::new(
                "plugin_invalid_method",
                "Unknown memory operation",
            ));
        }
        let expected = self.capture(modules)?;
        self.runtime.registry.dispatch(
            ID,
            &request.method,
            Value::Array(request.args),
            Some(&expected),
            || self.authorized(modules),
        )
    }
    pub(crate) fn workers(&self) -> Arc<Registry> {
        self.runtime.registry.clone()
    }
}
