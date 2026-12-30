//! MCPContextResolver.ts at c39c72d. Only the five registered context tools
//! can reach this adapter. A file query returns metadata, never its contents.
use crate::{
    installed::{InstalledQuery, ListTarget, QueryMode},
    registry::ModuleRegistry,
};
use flyenv_module_api::service::{Installation, Phase, ServiceStatus};
use flyenv_shared::{Error, Result};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
};

mod database;
mod files;
mod site;

fn required<'a>(args: &'a Value, key: &str) -> Result<&'a str> {
    args[key]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| Error::new("argument", format!("{key} is required")))
}

pub(super) fn invoke(
    registry: &ModuleRegistry,
    root: &Path,
    name: &str,
    args: &Value,
    mask: bool,
) -> Result<Value> {
    match name {
        "resolve_site_urls" | "resolve_site_runtime" => {
            site::resolve(registry, root, name, required(args, "siteName")?)
        }
        "get_managed_file_map" => match required(args, "scope")? {
            "site" => site::resolve(registry, root, name, required(args, "name")?),
            "service" => service(registry, root, name, args, mask),
            _ => Err(Error::new("argument", "Unsupported scope")),
        },
        "get_database_connection_info" | "get_service_exec_info" => {
            service(registry, root, name, args, mask)
        }
        _ => Err(Error::new("argument", "Unsupported MCP context tool")),
    }
}

#[derive(Default)]
struct Versions {
    rows: Arc<[Installation]>,
    selected: String,
    running: Vec<ServiceStatus>,
}
impl Versions {
    fn active(&self, row: &Installation) -> bool {
        self.running
            .iter()
            .any(|status| status.bin.as_ref() == Some(&row.bin))
    }
    fn preferred(&self) -> Option<&Installation> {
        self.rows
            .iter()
            .find(|item| self.active(item))
            .or_else(|| {
                self.rows
                    .iter()
                    .find(|item| !self.selected.is_empty() && item.bin == Path::new(&self.selected))
            })
            .or_else(|| self.rows.first())
    }
    fn resolve(&self, flag: &str, version: Option<&str>) -> Result<&Installation> {
        if self.rows.is_empty() {
            return Err(Error::new(
                "selection",
                format!("No installed version for {flag}"),
            ));
        }
        if let Some(v) = version.filter(|v| !v.is_empty()) {
            return self
                .rows
                .iter()
                .find(|row| row.version == v)
                .ok_or_else(|| {
                    Error::new("selection", format!("Version {v} of {flag} not found"))
                });
        }
        self.preferred()
            .ok_or_else(|| Error::new("selection", "No installed version"))
    }
}

// Load uses the installed-list owner for cache hits, misses and shared batch
// scans. Runtime state stays live and is never written into that cache.
fn versions(registry: &ModuleRegistry, flags: &[&str]) -> Result<BTreeMap<String, Versions>> {
    let mut result = BTreeMap::new();
    let mut targets = vec![];
    for &flag in flags {
        let module = registry.get(flag)?;
        let prefs = module
            .preferences()
            .map(|p| p.get_preferences())
            .transpose()?
            .unwrap_or_default();
        targets.push(ListTarget {
            module: flag.into(),
            dirs: prefs.dirs,
        });
        result.insert(
            flag.to_owned(),
            Versions {
                selected: prefs.selected,
                ..Default::default()
            },
        );
    }
    for list in (InstalledQuery {
        mode: QueryMode::Load,
        targets,
    })
    .run(registry)?
    {
        if let Some(error) = list.error {
            return Err(error);
        }
        let module = registry.get(&list.module)?;
        let status = module
            .mcp_service()
            .map(|provider| provider.owned_statuses())
            .transpose()?
            .unwrap_or_default();
        let item = result.entry(list.module).or_default();
        item.rows = list.items;
        item.running = status
            .into_iter()
            .filter(|s| s.state == Phase::Running)
            .collect();
    }
    Ok(result)
}

fn exec_hints(flag: &str) -> &'static [&'static str] {
    match flag {
        "php" => &[
            "Use phpBin to execute CLI scripts directly.",
            "Use phpConfig to inspect the active php.ini.",
        ],
        "mysql" | "mariadb" => &[
            "Use sibling client binaries such as mysql, mysqladmin, and dump tools from the same bin directory.",
        ],
        "postgresql" => {
            &["Use sibling client binaries such as psql and pg_ctl from the same bin directory."]
        }
        "redis" => &["Use redis-cli from the same bin directory when it is available."],
        _ => &[],
    }
}

fn service(
    registry: &ModuleRegistry,
    root: &Path,
    name: &str,
    args: &Value,
    mask: bool,
) -> Result<Value> {
    let flag = required(args, "flag")?;
    if name == "get_database_connection_info" && !database::FLAGS.contains(&flag) {
        return Err(Error::new("argument", "Unsupported database flag"));
    }
    super::services::assert_queryable(flag)?;
    let requested = match args.get("version") {
        Some(Value::String(s)) => Some(s.as_str()),
        None => None,
        _ => return Err(Error::new("argument", "version must be a string")),
    };
    let rows = versions(registry, &[flag])?;
    let selected = rows[flag].resolve(flag, requested)?;
    let mut groups = files::service(registry, flag, selected)?;
    let mut response = json!({"flag":flag,"version":selected.version,"running":rows[flag].active(selected),
        "bin":selected.bin,"path":selected.install_dir,"warnings":[]});
    // flyenv_health is a private readiness probe, never a root credential.
    let supplied = selected.components.get("rootPassword").map(String::as_str);
    if name == "get_service_exec_info" {
        files::php(&mut response, selected);
        response["rootPassword"] = database::password(flag, supplied, mask);
        response["execHints"] = json!(exec_hints(flag));
    } else {
        let text = if matches!(flag, "mysql" | "mariadb" | "postgresql" | "redis") {
            groups.first_config()
        } else {
            String::new()
        };
        let mut settings = database::parse(flag, &text);
        if database::FLAGS.contains(&flag)
            && let Some(status) = rows[flag]
                .running
                .iter()
                .find(|s| s.bin.as_ref() == Some(&selected.bin))
            && let Some(service) = registry.get(flag)?.service()
        {
            if let Some(endpoint) = service.database_endpoint(status)? {
                settings.apply_runtime(endpoint);
            } else if let Some(endpoint) = service.database_tcp_endpoint(status)? {
                settings.tcp = Some(endpoint);
            }
        }
        if name == "get_managed_file_map" {
            groups.runtime(root, flag, selected, &settings);
            return Ok(
                json!({"scope":"service","identity":{"flag":flag,"version":selected.version},"files":groups,"warnings":[]}),
            );
        }
        settings.connection(&mut response, flag, supplied, mask);
    }
    response["configFiles"] = json!(groups.config);
    response["logFiles"] = json!(groups.log);
    Ok(response)
}

#[cfg(test)]
mod tests;
