//! MCPTools.ts site handlers at c39c72d. The Hosts provider owns revisions,
//! config application, certificate issuance and reloads of its web engines.
mod fields;
#[cfg(test)]
mod tests;

use super::services::Services;
use crate::registry::ModuleRegistry;
use flyenv_module_api::service::Phase;
use flyenv_shared::{Error, Result};
use serde_json::{Value, json};
use std::path::Path;

pub(super) fn invoke(
    services: &Services,
    registry: &ModuleRegistry,
    root: &Path,
    name: &str,
    args: &Value,
    mask: bool,
    expected_revision: Option<&str>,
) -> Result<Value> {
    dispatch(
        registry,
        root,
        name,
        args,
        mask,
        expected_revision,
        |operation, params| services.invoke(registry, operation, params, true),
    )
}

fn hosts(registry: &ModuleRegistry, method: &str, body: Value) -> Result<Value> {
    let module = registry.get(flyenv_hosts::MANIFEST.type_flag)?;
    let operation = module
        .operations()
        .into_iter()
        .find(|op| op.name == method)
        .ok_or_else(|| Error::new("method", method))?;
    let output = operation.invoke(&body.to_string())?;
    serde_json::from_str(&output).map_err(|e| Error::new("json", e))
}

fn items(list: &Value) -> Result<&[Value]> {
    list["items"]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| Error::new("host", "Invalid site list"))
}

fn revision_of(list: &Value) -> Result<&str> {
    list["revision"]
        .as_str()
        .ok_or_else(|| Error::new("host", "Missing site revision"))
}

pub(super) fn revision(registry: &ModuleRegistry) -> Result<String> {
    Ok(revision_of(&hosts(registry, "sites", json!({}))?)?.to_owned())
}

fn conflict() -> Error {
    Error::new("conflict", "Sites changed. Reload before saving.")
}

// Hosts projects only editable Web sites. Read other projects from the same
// validated document, without ever forwarding those rows as editable drafts.
fn rows(root: &Path, revision: &str) -> Result<Vec<Value>> {
    let dir = root.canonicalize()?.join("hosts");
    let path = flyenv_core::files::checked_private_file(&dir.join("host.json"), &dir)?;
    let doc = flyenv_core::files::read_config(&path, &dir)?;
    if doc.revision != revision {
        return Err(conflict());
    }
    serde_json::from_str(&doc.text).map_err(|_| Error::new("host", "Invalid site document"))
}

fn editable<'a>(sites: &'a [Value], row: &Value) -> Option<&'a Value> {
    let id = &row["id"];
    let numeric = id.as_u64().map(|n| n.to_string());
    let key = id.as_str().or(numeric.as_deref())?;
    sites.iter().find(|site| site["id"] == key)
}

fn dispatch(
    registry: &ModuleRegistry,
    root: &Path,
    name: &str,
    args: &Value,
    mask: bool,
    expected_revision: Option<&str>,
    service: impl FnMut(&str, &Value) -> Result<Value>,
) -> Result<Value> {
    let before = hosts(registry, "sites", json!({}))?;
    let initial = items(&before)?;
    let revision = revision_of(&before)?;
    if name != "list_sites" && expected_revision.is_some_and(|expected| expected != revision) {
        return Err(conflict());
    }
    let mut all = rows(root, revision)?;
    all.retain(|row| row["legacyReview"] != true);
    let (action, target, method, request) = match name {
        "list_sites" => {
            return Ok(Value::Array(
                all.iter().map(|site| fields::listed(site, mask)).collect(),
            ));
        }
        "create_site" => (
            "created",
            fields::required(args, "name")?,
            "saveSite",
            json!({"revision":revision,"site":fields::draft(None,args)?}),
        ),
        "update_site" | "delete_site" => {
            let target = fields::required(args, "siteName")?;
            let row = all
                .iter()
                .find(|row| row["name"] == target)
                .ok_or_else(|| Error::new("host", format!("Site {target} not found")))?;
            let site = editable(initial, row)
                .ok_or_else(|| Error::new("host", "Project is read-only in Sites"))?;
            let mut request = json!({"revision":revision,"id":site["id"]});
            if name == "delete_site" {
                ("deleted", target, "removeSite", request)
            } else {
                request["site"] = fields::draft(Some(site), args)?;
                ("updated", target, "saveSite", request)
            }
        }
        _ => return Err(Error::new("method", name)),
    };
    // Snapshot before applying configs: a failed reload must not trigger a different server.
    let owners = registry.owned_services();
    let saved = hosts(registry, method, request)?;
    let sites = items(&saved)?;
    // The write is committed. A failed reload must not encourage clients to retry the write.
    let mut warnings = Vec::new();
    if let Some(error) = saved["applyError"].as_str() {
        warnings.push(if mask {
            "Web server configuration could not be fully applied".to_string()
        } else {
            error.to_owned()
        });
    }
    match owners {
        Ok(owners) => {
            let active = owners
                .iter()
                .filter(|owner| owner.status.state == Phase::Running)
                .map(|owner| (owner.module, owner.version.as_deref()));
            let first =
                (name == "create_site" && all.is_empty() && sites.len() == 1).then(|| &sites[0]);
            reload(active, first, service, &mut warnings);
        }
        Err(_) => warnings.push("Could not check running web servers".into()),
    }
    let full = |site: &Value| fields::serialize(site, mask, true);
    let visible = || sites.iter().filter(|site| site["legacyReview"] != true);
    let host: Vec<Value> = if initial
        .iter()
        .filter(|site| site["legacyReview"] != true)
        .count()
        == all.len()
    {
        visible().map(full).collect()
    } else {
        match revision_of(&saved).and_then(|rev| rows(root, rev)) {
            Ok(current) => current
                .iter()
                .filter(|row| row["legacyReview"] != true)
                .map(|row| {
                    editable(sites, row)
                        .map(full)
                        .unwrap_or_else(|| fields::listed(row, mask))
                })
                .collect(),
            Err(_) => {
                warnings
                    .push("Could not include read-only projects. Refresh the site list.".into());
                visible().map(full).collect()
            }
        }
    };
    if let Some(warning) = network_warning(hosts(registry, "siteDnsStatus", json!({}))) {
        warnings.push(warning.into());
    }
    Ok(json!({(action):target,"data":{"host":host,"staged":saved["staged"],"warnings":warnings}}))
}

const NETWORK_UNKNOWN: &str = "Could not check site network settings. Review them in Sites.";
const NETWORK_PENDING: &str = "Site network changes are pending. Review them in Sites.";
const NETWORK_CONFLICT: &str =
    "Some DNS routes conflict with existing rules. Review them in Sites.";

// Hosts has already applied the saved preferences. A follow-up here is
// read-only: an MCP client cannot install the helper or approve a hosts edit.
fn network_warning(status: Result<Value>) -> Option<&'static str> {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Status {
        available: bool,
        enabled: bool,
        write_hosts: bool,
        running: bool,
        domains: std::collections::BTreeSet<String>,
        installed: std::collections::BTreeSet<String>,
        conflicts: Vec<String>,
        error: Option<String>,
    }
    let Some(state) = status
        .ok()
        .and_then(|value| serde_json::from_value::<Status>(value).ok())
    else {
        return Some(NETWORK_UNKNOWN);
    };
    if state.enabled && !state.conflicts.is_empty() {
        return Some(NETWORK_CONFLICT);
    }
    let matches = if state.enabled && !state.domains.is_empty() {
        state.running && state.domains == state.installed
    } else {
        !state.running && state.installed.is_empty()
    };
    (state.error.is_some()
        || ((state.enabled || state.write_hosts) && !state.available)
        || !matches)
        .then_some(NETWORK_PENDING)
}

fn reload<'a>(
    active: impl Iterator<Item = (&'a str, Option<&'a str>)>,
    first: Option<&Value>,
    mut service: impl FnMut(&str, &Value) -> Result<Value>,
    warnings: &mut Vec<String>,
) {
    let mut running = false;
    for (flag, version) in active {
        match flag {
            "nginx" | "apache" | "caddy" => running = true,
            "tomcat" => {
                if !restart_tomcat(version, &mut service) {
                    warnings.push("Could not restart Tomcat".into())
                }
                return;
            }
            _ => {}
        }
    }
    let Some(site) = first.filter(|_| !running) else {
        return;
    };
    for flag in ["caddy", "nginx", "apache"] {
        let args = json!({"flag":flag});
        let Ok(status) = service("service_status", &args) else {
            continue;
        };
        if status["installed"].as_u64().unwrap_or(0) > 0 {
            if service("start_service", &args).is_err() {
                warnings.push(format!("Could not start {flag}"))
            }
            break;
        }
    }
    let Some(code) = site["phpVersion"].as_u64().filter(|n| *n > 0) else {
        return;
    };
    let Ok(status) = service("service_status", &json!({"flag":"php"})) else {
        warnings.push("Could not inspect installed PHP versions".into());
        return;
    };
    let version = status["versions"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["num"] == code))
        .and_then(|row| row["version"].as_str())
        .filter(|s| !s.is_empty());
    if let Some(version) = version
        && service("start_service", &json!({"flag":"php","version":version})).is_err()
    {
        warnings.push(format!("Could not start PHP {version}"))
    }
}

fn restart_tomcat(
    version: Option<&str>,
    service: &mut impl FnMut(&str, &Value) -> Result<Value>,
) -> bool {
    version.is_some_and(|version| {
        service(
            "restart_service",
            &json!({"flag":"tomcat","version":version}),
        )
        .is_ok()
    })
}
