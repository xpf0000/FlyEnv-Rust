//! API 1 native adapter for the reviewed command-shortcuts 0.1.3 manifest.
//! The system terminal owns the session. FlyEnv waits only for the launcher.
use super::{Catalog, Report, disk::Scope, state};
use crate::registry::ModuleRegistry;
use flyenv_shared::Result;
use serde_json::Value;
use std::{path::Path, sync::LazyLock};

#[path = "../../../../plugins/command-shortcuts/fork/mod.rs"]
mod backend;
pub(crate) use backend::validate as validate_catalog;
use backend::{Action, fault};

pub(super) const ID: &str = "command-shortcuts";
static MANIFEST: LazyLock<Option<Value>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../plugins/command-shortcuts/official.json"
    ))
    .ok()
});

pub(super) fn annotate(dir: &Scope, report: &mut Report) -> Result<()> {
    let Some(item) = report.items.iter_mut().find(|row| {
        row.id == ID
            && row.module == ID
            && row.version == "0.1.3"
            && row.enabled_preference != Some(false)
            && row.eligibility == "metadataVerified"
    }) else {
        return Ok(());
    };
    if state::load(dir)?["plugins"][ID]["source"] == "official" {
        let raw = dir.text(
            &Path::new(&item.relative_path).join("plugin.json"),
            1024 * 1024,
        )?;
        item.executable = serde_json::from_str::<Value>(&raw)
            .is_ok_and(|value| MANIFEST.as_ref() == Some(&value));
    }
    Ok(())
}
impl Catalog {
    pub(crate) fn shortcuts(
        &self,
        modules: &ModuleRegistry,
        root: &Path,
        action: Action,
    ) -> Result<Value> {
        // Prevent a replacement between the final manifest check and handoff.
        // Releasing the read permit before waiting lets unrelated launches proceed.
        let permit = self
            .runtime
            .shortcuts
            .read()
            .map_err(|_| fault("plugin_unavailable"))?;
        if !self
            .read(modules)?
            .items
            .iter()
            .any(|row| row.id == ID && row.executable)
        {
            return Err(fault("plugin_unavailable"));
        }
        backend::dispatch(root, action, permit)
    }
}
