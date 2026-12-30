use super::*;
use flyenv_module_api::download::{ReleaseInfo, TransferState};
use flyenv_platform::command::check_active;
use std::time::{Duration, Instant};

#[cfg(test)]
mod tests;

// Only project fields from MCPTools.listOnlineVersions. An installed package
// need not have a retained archive. Neither installed nor managed implies a
// value for downloaded.
fn project(row: &Value) -> Value {
    let mut out = json!({});
    for key in [
        "version",
        "mVersion",
        "url",
        "bin",
        "installed",
        "downloaded",
    ] {
        if let Some(value) = row.get(key) {
            out[key] = value.clone();
        }
    }
    out
}

fn releases(flag: &str, rows: &[ReleaseInfo], cached: &InstalledList) -> Result<Value> {
    // Never scan during an online query or substitute a formula with the same
    // version. Only a unique verified app-managed installation can supply bin.
    let mut bins = BTreeMap::new();
    if cached.state == ListStatus::Ready {
        for item in cached.items.iter().filter(|i| i.source == "PoC") {
            bins.entry(item.version.as_str())
                .and_modify(|bin| *bin = None)
                .or_insert(Some(&item.bin));
        }
    }
    let mut out = Vec::with_capacity(rows.len());
    for release in rows {
        let mut row = project(&serde_json::to_value(release).map_err(|e| Error::new("json", e))?);
        if flag == "flutter" {
            // The provider retains the channel in its install key. The Flutter
            // index itself sets mVersion to the unqualified version.
            if let Some((version, "stable" | "beta")) = release.version.rsplit_once('-') {
                row["mVersion"] = json!(version);
            }
        }
        if release.installed
            && release.managed
            && row.get("bin").is_none()
            && let Some(Some(bin)) = bins.get(release.version.as_str())
        {
            row["bin"] = json!(bin);
        }
        out.push(row);
    }
    Ok(Value::Array(out))
}

fn unavailable(flag: &str) -> Error {
    Error::new("missing", format!("No online version available for {flag}"))
}

fn not_listed(flag: &str, version: &str) -> Error {
    Error::new(
        "missing",
        format!("Version {version} of {flag} not found in online list"),
    )
}

fn npm_catalog(module: &dyn SoftwareModule, name: &str, version: Option<&str>) -> Result<Value> {
    let operation = module
        .operations()
        .into_iter()
        .find(|op| op.name == "fetchAllOnlineVersion")
        .ok_or_else(|| {
            Error::new(
                "unsupported_capability",
                "The n8n version catalog is unavailable",
            )
        })?;
    let body = operation.invoke("{}")?;
    let rows: Vec<Value> = serde_json::from_str(&body).map_err(|e| Error::new("json", e))?;
    if name == "list_online_versions" {
        return Ok(Value::Array(rows.iter().map(project).collect()));
    }
    if rows.is_empty() {
        return Err(unavailable("n8n"));
    }
    let v = version.ok_or_else(|| Error::new("argument", "Missing version"))?;
    if !rows.iter().any(|r| r["version"].as_str() == Some(v)) {
        return Err(not_listed("n8n", v));
    }
    // The dedicated npm operation opens a terminal. It cannot return the
    // final installation status needed by the synchronous MCP contract.
    Err(Error::new(
        "unsupported_capability",
        "Install n8n from the npm version list on the FlyEnv n8n page.",
    ))
}

pub(super) fn invoke(
    registry: &ModuleRegistry,
    flag: &str,
    name: &str,
    version: Option<&str>,
    mask: bool,
) -> Result<Value> {
    if !CATALOG.installable.iter().any(|f| f == flag) {
        return Err(Error::new(
            "argument",
            format!(
                "{flag} does not support version download/install via FlyEnv MCP. Use an \
                installable module flag from list_online_versions instead."
            ),
        ));
    }
    check_active()?;
    if flag == "git" {
        return if name == "list_online_versions" {
            Ok(json!([]))
        } else {
            Err(unavailable(flag))
        };
    }
    let module = registry.get(flag)?;
    if flag == "n8n" {
        return npm_catalog(module.as_ref(), name, version);
    }
    let provider = module.versions().ok_or_else(|| {
        Error::new(
            "unsupported_capability",
            format!("{flag} has no version provider"),
        )
    })?;
    check_active()?;
    let rows = provider.catalog()?;
    if name == "list_online_versions" {
        return releases(flag, &rows, &registry.cached_list(flag)?);
    }
    if rows.is_empty() {
        return Err(unavailable(flag));
    }
    let version = version.ok_or_else(|| Error::new("argument", "Missing version"))?;
    let release = rows
        .iter()
        .find(|row| row.version == version)
        .ok_or_else(|| not_listed(flag, version))?;
    // A retry after publishing the directory but failing the scan must only
    // refresh. The provider is the sole authority for installed identity.
    let mut output = json!({"installed":version,"result":true,"versions":[]});
    if !release.installed {
        check_active()?;
        let mut progress = provider.install(version)?;
        let started = Instant::now();
        loop {
            if progress.version != version {
                return Err(Error::new("superseded", "Installation changed"));
            }
            match progress.state {
                TransferState::Installed => {
                    if let Some(warning) = progress.warning {
                        output["warning"] = json!(warning)
                    }
                    break;
                }
                TransferState::Downloading
                | TransferState::Verifying
                | TransferState::Installing => {
                    check_active()?;
                    if started.elapsed() > Duration::from_secs(1800) {
                        return Err(Error::new(
                            "timeout",
                            "Installation is still owned by the version manager. Check its progress before retrying.",
                        ));
                    }
                    std::thread::sleep(Duration::from_millis(150));
                    progress = provider.progress_for(version)?;
                }
                TransferState::Cancelled => {
                    return Err(Error::new("cancelled", "Installation cancelled"));
                }
                TransferState::Error | TransferState::Idle => {
                    return Err(Error::new(
                        "install",
                        progress
                            .error
                            .unwrap_or_else(|| "Installation did not complete".into()),
                    ));
                }
            }
        }
    }
    match load(registry, flag, QueryMode::Refresh).and_then(|list| summary(registry, &list, mask)) {
        Ok(mut status) => output["versions"] = status["versions"].take(),
        Err(error) => output["refreshError"] = json!(error.message),
    }
    Ok(output)
}
