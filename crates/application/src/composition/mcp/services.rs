//! Adapters for MCPTools.ts at c39c72d. Inventory, service ownership and
//! transfers stay with the module providers shared with the desktop.
#[cfg(all(test, target_os = "macos"))]
mod governance;
mod lifecycle;
#[cfg(all(test, target_os = "macos"))]
mod search_engines;
#[cfg(test)]
mod tests;
mod versions;

use crate::{
    installed::{InstalledList, InstalledQuery, ListStatus, ListTarget, QueryMode},
    registry::ModuleRegistry,
};
use flyenv_mcp::catalog::CATALOG;
use flyenv_module_api::{
    module::SoftwareModule,
    preferences::VersionPreferences,
    service::{Installation, Phase, ServiceStatus},
};
use flyenv_shared::{Error, Result};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

type StartGate = dyn Fn(&Path, &mut dyn FnMut() -> Result<()>) -> Result<()> + Send + Sync;
pub(super) struct Services {
    gate: Arc<StartGate>,
    // Git has no scanner. Its original empty table enters the cache only
    // when requested, independently of the Git diagnostics page.
    git_requested: AtomicBool,
    lifecycle: BTreeMap<&'static str, Mutex<()>>,
}

impl Services {
    pub(super) fn new(_root: PathBuf, gate: Arc<StartGate>) -> Self {
        Self {
            gate,
            git_requested: AtomicBool::new(false),
            lifecycle: CATALOG
                .lifecycle
                .iter()
                .map(|flag| (flag.as_str(), Mutex::new(())))
                .collect(),
        }
    }
    pub fn invoke(
        &self,
        registry: &ModuleRegistry,
        name: &str,
        args: &Value,
        mask: bool,
    ) -> Result<Value> {
        if name == "list_services" {
            return list_services(registry, &args["flags"], mask, &self.git_requested);
        }
        let mut flag = &args["flag"];
        if name == "service_status" && flag.is_array() {
            flag = &flag[0]
        }
        let flag = flag
            .as_str()
            .ok_or_else(|| Error::new("argument", "Expected a module flag"))?;
        let version = match &args["version"] {
            Value::Null => None,
            Value::String(s) => Some(s.as_str()).filter(|v| !v.is_empty()),
            _ => return Err(Error::new("argument", "Expected a version string")),
        };
        match name {
            "service_status" if flag == "git" => {
                self.git_requested.store(true, Ordering::Relaxed);
                let mut result = git_summary();
                result["flag"] = json!(flag);
                result["installed"] = json!(0);
                Ok(result)
            }
            "service_status" => {
                let list = load(registry, flag, QueryMode::Load)?;
                let mut result = summary(registry, &list, mask)?;
                result["flag"] = json!(flag);
                result["installed"] = json!(result["versions"].as_array().map_or(0, Vec::len));
                Ok(result)
            }
            "list_config_files" | "list_log_files" if flag == "git" => {
                self.git_requested.store(true, Ordering::Relaxed);
                Ok(json!([]))
            }
            "list_config_files" | "list_log_files" => {
                let selected = resolve_version(registry, flag, version)?;
                let files = registry.get(flag)?.managed_files(
                    selected.as_ref().map(|v| v.0.as_str()),
                    selected.as_ref().and_then(|v| v.1.as_deref()),
                    name == "list_log_files",
                )?;
                Ok(Value::Array(
                    files
                        .into_iter()
                        .map(|(name, path)| json!({"name":name,"path":path,"exists":path.exists()}))
                        .collect(),
                ))
            }
            "list_online_versions" | "install_service" => {
                versions::invoke(registry, flag, name, version, mask)
            }
            "start_service" | "stop_service" | "restart_service" => {
                self.control(registry, flag, name, version)
            }
            _ => Err(Error::new("unsupported_capability", name)),
        }
    }
}

pub(super) fn assert_queryable(flag: &str) -> Result<()> {
    if CATALOG.queryable.iter().any(|f| f == flag) {
        return Ok(());
    }
    Err(Error::new(
        "argument",
        format!(
            "{flag} is not a version-managed FlyEnv module for this MCP tool. Use \
            supported module flags such as bun, node, php, nginx, mysql, python, golang, \
            redis, or pure-ftpd."
        ),
    ))
}

fn preferences(module: &dyn SoftwareModule) -> Result<VersionPreferences> {
    Ok(module
        .preferences()
        .map(|p| p.get_preferences())
        .transpose()?
        .unwrap_or_default())
}
fn target(registry: &ModuleRegistry, flag: &str) -> Result<ListTarget> {
    let module = registry.get(flag)?;
    Ok(ListTarget {
        module: flag.into(),
        dirs: preferences(module.as_ref())?.dirs,
    })
}
fn load(registry: &ModuleRegistry, flag: &str, mode: QueryMode) -> Result<InstalledList> {
    assert_queryable(flag)?;
    let list = InstalledQuery {
        targets: vec![target(registry, flag)?],
        mode,
    }
    .run(registry)?
    .pop()
    .ok_or_else(|| Error::new("scan", flag))?;
    if let Some(error) = list.error {
        return Err(error);
    }
    Ok(list)
}

// Git/index.ts returns [] for both version tables on macOS. Calling
// checkInstalled instead could launch system Git diagnostics or installers.
fn git_summary() -> Value {
    json!({"running":false,"runningVersions":[],"versions":[]})
}

fn list_services(
    registry: &ModuleRegistry,
    flags: &Value,
    mask: bool,
    git_requested: &AtomicBool,
) -> Result<Value> {
    let mut out = json!({});
    let flags = flags.as_array().map_or(&[][..], Vec::as_slice);
    let mut requested = Vec::new();
    for value in flags {
        let flag = value
            .as_str()
            .ok_or_else(|| Error::new("argument", "Expected a module flag"))?;
        assert_queryable(flag)?;
        if !requested.contains(&flag) {
            requested.push(flag)
        }
    }
    // No requested flags: do not touch cold factories or probe scan inputs.
    let mut lists = Vec::new();
    if requested.is_empty() {
        if git_requested.load(Ordering::Relaxed) {
            out["git"] = git_summary();
        }
        for manifest in registry.manifests() {
            let flag = manifest.type_flag;
            if CATALOG.queryable.iter().any(|f| f == flag) {
                let list = registry.cached_list(flag)?;
                if !matches!(list.state, ListStatus::Unscanned | ListStatus::Stale) {
                    lists.push(list)
                }
            }
        }
    } else {
        let mut targets = Vec::new();
        for flag in requested {
            if flag == "git" {
                git_requested.store(true, Ordering::Relaxed);
                out[flag] = git_summary();
                continue;
            }
            match target(registry, flag) {
                Ok(t) => targets.push(t),
                Err(e) => out[flag] = json!({"error":e.message}),
            }
        }
        if !targets.is_empty() {
            lists = InstalledQuery {
                targets,
                mode: QueryMode::Load,
            }
            .run(registry)?
        }
    }
    for list in lists {
        out[&list.module] =
            summary(registry, &list, mask).unwrap_or_else(|e| json!({"error":e.message}));
    }
    Ok(out)
}

fn running(module: &dyn SoftwareModule) -> Result<Vec<ServiceStatus>> {
    let mut states = module
        .mcp_service()
        .map(|provider| provider.owned_statuses())
        .transpose()?
        .unwrap_or_default();
    states.retain(|s| s.state == Phase::Running);
    Ok(states)
}

fn summary(registry: &ModuleRegistry, list: &InstalledList, mask: bool) -> Result<Value> {
    if let Some(error) = &list.error {
        return Err(error.clone());
    }
    let flag = &list.module;
    let module = registry.get(flag)?;
    let states = running(module.as_ref())?;
    let prefs = preferences(module.as_ref())?;
    let running_versions: Vec<_> = states
        .iter()
        .filter_map(|s| {
            list.items
                .iter()
                .find(|v| Some(&v.bin) == s.bin.as_ref())
                .map(|v| &v.version)
        })
        .collect();
    let run = |bin: &Path| states.iter().any(|s| s.bin.as_deref() == Some(bin));
    let mut versions: Vec<_> = list
        .items
        .iter()
        .map(|item| serialize(flag, item, run(&item.bin), &prefs, mask))
        .collect();
    for issue in list.issues.iter() {
        versions.push(json!({
            "typeFlag":flag, "bin":issue.bin, "path":issue.install_dir,
            "enable":false, "run":run(&issue.bin), "version":null,
            "num":null, "error":issue.error.message
        }));
    }
    Ok(json!({"running":!states.is_empty(),"runningVersions":running_versions,"versions":versions}))
}

fn serialize(
    flag: &str,
    item: &Installation,
    run: bool,
    prefs: &VersionPreferences,
    mask: bool,
) -> Value {
    let num = item
        .version
        .split('.')
        .take(2)
        .collect::<String>()
        .parse::<u64>()
        .ok();
    let mut out = json!({"typeFlag":flag,"version":item.version,"bin":item.bin,"path":item.install_dir,"enable":true,"run":run,"num":num});
    if let Some(note) = prefs.notes.get(item.bin.to_string_lossy().as_ref()) {
        out["note"] = json!(note)
    }
    for key in ["phpBin", "phpConfig"] {
        if let Some(path) = item.paths.get(key) {
            out[key] = json!(path)
        }
    }
    if !mask && let Some(password) = item.components.get("rootPassword") {
        out["rootPassword"] = json!(password)
    }
    out
}

fn resolve_version(
    registry: &ModuleRegistry,
    flag: &str,
    version: Option<&str>,
) -> Result<Option<(String, Option<PathBuf>)>> {
    if let Some(v) = version
        && (v == "."
            || v == ".."
            || v.contains(['/', '\\', '\0'])
            || v.chars().any(char::is_control))
    {
        return Err(Error::new("argument", "Expected a version, not a path"));
    }
    let list = load(registry, flag, QueryMode::Load)?;
    if let Some(v) = version {
        let bin = list
            .items
            .iter()
            .find(|i| i.version == v)
            .map(|i| i.bin.clone());
        return Ok(Some((v.into(), bin)));
    }
    let module = registry.get(flag)?;
    let states = running(module.as_ref())?;
    let selected = states
        .first()
        .and_then(|s| list.items.iter().find(|i| Some(&i.bin) == s.bin.as_ref()))
        .or_else(|| list.items.first());
    Ok(selected.map(|v| (v.version.clone(), Some(v.bin.clone()))))
}
