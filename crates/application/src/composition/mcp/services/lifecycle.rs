use super::*;
use flyenv_module_api::{module::ServiceProvider, service::ServiceAction};
use flyenv_platform::command::check_active;
use flyenv_shared::lock;

fn single(flag: &str) -> bool {
    matches!(
        flag,
        "nginx"
            | "apache"
            | "caddy"
            | "mysql"
            | "mariadb"
            | "postgresql"
            | "clickhouse"
            | "redis"
            | "memcached"
            | "mongodb"
    )
}

fn pick<'a>(
    flag: &str,
    list: &'a InstalledList,
    version: Option<&str>,
) -> Result<&'a Installation> {
    if list.items.is_empty() && list.issues.is_empty() {
        return Err(Error::new(
            "missing",
            format!(
                "No installed version for {flag}. Use list_online_versions and install_service \
                before start_service."
            ),
        ));
    }
    if let Some(v) = version {
        return list.items.iter().find(|i| i.version == v).ok_or_else(|| {
            Error::new(
                "selection",
                format!(
                    "Version {v} of {flag} is not installed or not enabled. Use \
                    list_online_versions to inspect available versions and install_service to \
                    install one first."
                ),
            )
        });
    }
    list.items.first().ok_or_else(|| {
        Error::new(
            "selection",
            format!(
                "No enabled installed version for {flag}. Install or enable a version before \
                using start_service."
            ),
        )
    })
}

fn owned(provider: &dyn ServiceProvider) -> Result<Vec<ServiceStatus>> {
    Ok(filter_owned(provider.owned_statuses()?))
}

// A version switch addresses only the primary owner. Independent groups
// participate in stop-all, even when backed by the same executable.
fn ordinary(provider: &dyn ServiceProvider, flag: &str) -> Result<Vec<ServiceStatus>> {
    if single(flag) {
        Ok(filter_owned(vec![provider.status()?]))
    } else {
        owned(provider)
    }
}

fn filter_owned(mut rows: Vec<ServiceStatus>) -> Vec<ServiceStatus> {
    rows.retain(|row| {
        row.pid.is_some()
            || matches!(
                row.state,
                Phase::Running | Phase::Starting | Phase::Stopping
            )
    });
    rows
}

fn stop(provider: &dyn ServiceProvider, row: &ServiceStatus) -> Result<()> {
    check_active()?;
    let changed = || Error::new("superseded", "Service owner changed before stop");
    let bin = row.bin.as_deref().ok_or_else(changed)?;
    if provider.supports_upgrade_stop() {
        return provider.stop_for_upgrade(bin, row.pid.ok_or_else(changed)?, row.generation);
    }
    // The caller holds the module sequence from the first snapshot through
    // control. The desktop and site reloads cannot replace this owner meanwhile.
    if !owned(provider)?
        .iter()
        .any(|now| now.bin == row.bin && now.generation == row.generation && now.pid == row.pid)
    {
        return Err(changed());
    }
    let status = provider.control(ServiceAction::Stop, Some(bin))?;
    if status.pid.is_some() || status.state != Phase::Stopped {
        return Err(Error::new(
            "service",
            status
                .error
                .unwrap_or_else(|| "Service did not stop".into()),
        ));
    }
    Ok(())
}

fn stop_all(
    registry: &ModuleRegistry,
    flag: &str,
    provider: &dyn ServiceProvider,
) -> Result<Value> {
    let rows = owned(provider)?;
    if rows.is_empty() {
        if let Ok(list) = load(registry, flag, QueryMode::Load)
            && let Some(first) = list.items.first()
        {
            check_active()?;
            // A bin-bound stop can report no matching owner (e.g. PHP-FPM).
            if let Err(error) = provider.control(ServiceAction::Stop, Some(&first.bin))
                && (error.code != "superseded" || !owned(provider)?.is_empty())
            {
                return Err(error);
            }
        }
        return Ok(json!(format!("{flag} stopped")));
    }
    let list = registry.cached_list(flag)?;
    let mut stopped = Vec::new();
    let mut failed = Vec::new();
    for row in rows {
        let label = list
            .items
            .iter()
            .find(|i| Some(&i.bin) == row.bin.as_ref())
            .map(|i| i.version.clone())
            .or_else(|| row.bin.as_ref().map(|bin| bin.display().to_string()))
            .unwrap_or_else(|| flag.to_owned());
        if stop(provider, &row).is_ok() {
            stopped.push(label)
        } else {
            failed.push(label)
        }
    }
    if !failed.is_empty() {
        return Ok(json!({"flag":flag,"stopped":stopped,"failed":failed}));
    }
    Ok(json!(format!("{flag} stopped ({})", stopped.join(", "))))
}

fn remember(registry: &ModuleRegistry, module: &dyn SoftwareModule, bin: &Path) -> Result<()> {
    if let Some(provider) = module.preferences() {
        registry.with_version_preferences(module.manifest().type_flag, || {
            let mut profile = provider.get_preferences()?;
            profile.selected = bin.to_string_lossy().into_owned();
            provider.save_preferences(profile)?;
            Ok(())
        })?;
    }
    Ok(())
}

impl Services {
    pub(super) fn control(
        &self,
        registry: &ModuleRegistry,
        flag: &str,
        name: &str,
        version: Option<&str>,
    ) -> Result<Value> {
        let action = name.trim_end_matches("_service");
        let queue = self.lifecycle.get(flag).ok_or_else(|| {
            Error::new(
                "argument",
                format!(
                    "{flag} is not a lifecycle-managed FlyEnv service and cannot be {action}ed via \
MCP. Use list_online_versions plus install_service for installable \
runtimes/toolchains such as bun, and manage project execution outside these \
service lifecycle tools."
                ),
            )
        })?;
        let _guard = lock(queue)?;
        check_active()?;
        let module = registry.get(flag)?;
        let provider = module.mcp_service().ok_or_else(|| {
            Error::new(
                "unsupported_capability",
                format!("{flag} has no service provider"),
            )
        })?;
        if name == "stop_service" && version.is_none() {
            return registry.with_service_sequence(flag, || stop_all(registry, flag, provider));
        }
        let list = load(registry, flag, QueryMode::Load)?;
        let selected = pick(flag, &list, version)?;
        let bin = &selected.bin;
        if name == "stop_service" {
            return registry.with_service_sequence(flag, || {
                if let Some(row) = ordinary(provider, flag)?
                    .iter()
                    .find(|s| s.bin.as_ref() == Some(bin))
                {
                    stop(provider, row)?;
                }
                Ok(json!(format!("{flag} {} stopped", selected.version)))
            });
        }
        let restart = name == "restart_service";
        (self.gate)(bin, &mut || {
            registry.with_service_sequence(flag, || {
                check_active()?;
                let mut already_running = false;
                for row in ordinary(provider, flag)? {
                    let same = row.bin.as_ref() == Some(bin);
                    if same
                        && !restart
                        && !provider.restart_on_repeated_start()
                        && row.state == Phase::Running
                    {
                        already_running = true;
                    } else if same || single(flag) {
                        stop(provider, &row)?;
                    }
                }
                if !already_running {
                    check_active()?;
                    let next = provider.start_from_mcp(bin)?;
                    if next.state != Phase::Running || next.bin.as_ref() != Some(bin) {
                        return Err(Error::new(
                            "service",
                            next.error.unwrap_or_else(|| {
                                format!("{flag} did not start the selected installation")
                            }),
                        ));
                    }
                }
                if single(flag)
                    && let Err(error) = remember(registry, module.as_ref(), bin)
                {
                    tracing::warn!(
                        flag,
                        code = error.code,
                        "Could not persist the running MCP selection"
                    );
                }
                Ok(())
            })
        })?;
        Ok(json!(format!("{flag} {action}ed")))
    }
}
