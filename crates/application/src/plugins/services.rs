//! Official service adapters use the standard providers behind a per-install
//! gate. Neither a metadata-only package nor a caller-provided module ID may
//! register an extension on the built-in registry.
use super::{Catalog, Report, disk::Scope, state};
use crate::registry::ModuleRegistry;
use flyenv_ntp_server::{MANIFEST, NtpModule};
use flyenv_shared::{Error, Result};
use serde_json::Value;
use std::{
    path::Path,
    sync::{Arc, LazyLock, OnceLock, RwLock},
};

pub(super) const ID: &str = MANIFEST.type_flag;
static PACKAGE: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("ntp-server.json")).expect("reviewed official manifest")
});
fn unavailable() -> Error {
    Error::new(
        "plugin_unavailable",
        "The installed service adapter is unavailable",
    )
}

pub(super) fn annotate(dir: &Scope, report: &mut Report) -> Result<()> {
    let Some(item) = report.items.iter_mut().find(|item| {
        item.id == ID
            && item.module == ID
            && item.enabled_preference != Some(false)
            && item.eligibility == "metadataVerified"
    }) else {
        return Ok(());
    };
    if state::load(dir)?["plugins"][ID]["source"] == "official" {
        let raw = dir.text(
            &Path::new(&item.relative_path).join("plugin.json"),
            1024 * 1024,
        )?;
        item.executable = serde_json::from_str::<Value>(&raw).is_ok_and(|v| v == *PACKAGE);
    }
    Ok(())
}

#[derive(Default)]
pub(super) struct Services(RwLock<OnceLock<Result<ModuleRegistry>>>);
impl Services {
    pub(super) fn replacing(&self, change: impl FnOnce() -> Result<bool>) -> Result<bool> {
        let mut slot = self.0.write().map_err(|_| unavailable())?;
        if let Some(Ok(registry)) = slot.get() {
            registry.shutdown()?;
        }
        let result = change()?;
        slot.take();
        Ok(result)
    }
    pub(super) fn shutdown(&self) -> Result<()> {
        let slot = self.0.write().map_err(|_| unavailable())?;
        if let Some(Ok(registry)) = slot.get() {
            registry.shutdown()?;
        }
        Ok(())
    }
}
impl Catalog {
    // Even when the state file cannot be decoded, the user may stop an
    // already-owned process. Never activate an adapter through this path.
    pub(crate) fn stop_owned<T>(
        &self,
        id: &str,
        stop: impl FnOnce(&ModuleRegistry) -> Result<T>,
    ) -> Option<Result<T>> {
        if id != ID {
            return None;
        }
        let gate = self.runtime.services.0.read().ok()?;
        let registry = gate.get()?.as_ref().ok()?;
        registry.loaded(ID)?;
        Some(stop(registry))
    }
    pub(crate) fn shutdown_services(&self) -> Result<()> {
        self.runtime.services.shutdown()
    }
    // An external removal or invalid manifest must not orphan a live service.
    // Recheck under the writer gate so an old scan cannot retire a new install.
    pub(super) fn reconcile_services(
        &self,
        builtins: &ModuleRegistry,
        report: &Report,
    ) -> Result<()> {
        let authorized = |r: &Report| r.items.iter().any(|row| row.id == ID && row.executable);
        let gate = &self.runtime.services.0;
        if authorized(report) || gate.read().map_err(|_| unavailable())?.get().is_none() {
            return Ok(());
        }
        let mut slot = gate.write().map_err(|_| unavailable())?;
        if let Some(Ok(registry)) = slot.get()
            && !authorized(&self.inspect_report(builtins)?)
        {
            registry.shutdown()?;
            slot.take();
        }
        Ok(())
    }
    pub(super) fn service_request<T>(
        &self,
        builtins: &ModuleRegistry,
        run: impl FnOnce(&ModuleRegistry) -> Result<T>,
    ) -> Result<T> {
        let slot = self.runtime.services.0.read().map_err(|_| unavailable())?;
        let report = self.inspect_report(builtins)?;
        if !report
            .items
            .iter()
            .any(|row| row.id == ID && row.executable)
        {
            drop(slot);
            self.reconcile_services(builtins, &report)?;
            return Err(unavailable());
        }
        let selected = slot.get_or_init(|| {
            let mut registry = ModuleRegistry::default();
            let root = self.runtime.root.clone();
            registry.register(MANIFEST, move || Ok(Arc::new(NtpModule::new(&root)?)))?;
            Ok(registry)
        });
        run(selected.as_ref().map_err(Clone::clone)?)
    }
}
