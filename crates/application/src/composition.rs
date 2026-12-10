use crate::registry::ModuleRegistry;
use flyenv_nginx::{MANIFEST, NginxModule};
use flyenv_shared::Result;
use std::{path::Path, sync::Arc};

pub(crate) fn register(
    root: &Path,
    cache: Arc<flyenv_platform::version_cache::VersionCache>,
) -> Result<ModuleRegistry> {
    let mut registry = ModuleRegistry::default();
    let directory = root.to_owned();
    let nginx_cache = cache.clone();
    registry.register(MANIFEST, move || {
        Ok(Arc::new(NginxModule::with_cache(
            directory.clone(),
            nginx_cache.clone(),
        )?))
    })?;
    if std::env::var_os("FLYENV_ARCH_REDIS").as_deref() == Some(std::ffi::OsStr::new("1")) {
        let directory = root.to_owned();
        registry.register(flyenv_redis::MANIFEST, move || {
            Ok(Arc::new(flyenv_redis::RedisModule::with_cache(
                &directory,
                cache.clone(),
            )?))
        })?;
    }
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
