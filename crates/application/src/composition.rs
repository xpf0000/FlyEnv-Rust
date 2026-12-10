use crate::registry::ModuleRegistry;
use flyenv_nginx::{MANIFEST, NginxModule};
use flyenv_shared::Result;
use std::{path::Path, sync::Arc};

pub(crate) fn register(
    root: &Path,
    cache: Arc<flyenv_platform::version_cache::VersionCache>,
) -> Result<ModuleRegistry> {
    let environment = Arc::new(flyenv_platform::discovery_env::DiscoveryEnvironment::default());
    let mut registry = ModuleRegistry::with_environment(Arc::clone(&environment));
    let nginx_environment = Arc::clone(&environment);
    let directory = root.to_owned();
    let nginx_cache = Arc::clone(&cache);
    registry.register(MANIFEST, move || {
        Ok(Arc::new(NginxModule::with_discovery(
            directory.clone(),
            Arc::clone(&nginx_cache),
            Arc::clone(&nginx_environment),
        )?))
    })?;
    let directory = root.to_owned();
    let node_cache = Arc::clone(&cache);
    let node_environment = Arc::clone(&environment);
    registry.register_with_scan_environment(
        flyenv_node::MANIFEST,
        flyenv_node::SCAN_ENVIRONMENT,
        move || {
            Ok(Arc::new(flyenv_node::NodeModule::with_discovery(
                &directory,
                Arc::clone(&node_cache),
                Arc::clone(&node_environment),
            )?))
        },
    )?;
    let validation =
        std::env::var_os("FLYENV_ARCH_REDIS").as_deref() == Some(std::ffi::OsStr::new("1"));
    let directory = root.to_owned();
    registry.register(flyenv_redis::MANIFEST, move || {
        let create = if validation {
            flyenv_redis::RedisModule::with_discovery
        } else {
            flyenv_redis::RedisModule::with_major_discovery
        };
        Ok(Arc::new(create(
            &directory,
            Arc::clone(&cache),
            Arc::clone(&environment),
        )?))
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
