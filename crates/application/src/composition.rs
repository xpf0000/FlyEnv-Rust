use crate::registry::ModuleRegistry;
use flyenv_nginx::{MANIFEST, NginxModule};
use flyenv_shared::Result;
use std::{path::Path, sync::Arc};

pub(crate) fn register(root: &Path) -> Result<ModuleRegistry> {
    let mut registry = ModuleRegistry::default();
    let directory = root.to_owned();
    registry.register(MANIFEST, move || {
        Ok(Arc::new(NginxModule::open(directory.clone())?))
    })?;
    Ok(registry)
}

/// Old package requests omit the owning module.
pub(crate) fn terminal_owner(id: &str) -> &str {
    if id.is_empty() {
        MANIFEST.type_flag
    } else {
        id
    }
}

pub fn legacy_transfer_route() -> String {
    format!("{}.downloadStatus", MANIFEST.type_flag)
}
