use super::disk::Scope;
use flyenv_shared::{Error, Result};
use regex::Regex;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use std::{collections::BTreeSet, path::Path, sync::LazyLock};

mod schema;
#[cfg(test)]
mod tests;

// JSON null is explicit and does not have the semantics of an omitted
// capability or localization field in the original plugin manifest.
fn present<'de, D, T>(decoder: D) -> std::result::Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(decoder).map(Some)
}

static VERSION: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$").ok()
});
const HOST_TOOLS: &[&str] = &[
    "list_services",
    "service_status",
    "list_log_files",
    "list_config_files",
    "list_online_versions",
    "list_sites",
    "get_database_connection_info",
    "resolve_site_runtime",
    "get_service_exec_info",
    "resolve_site_urls",
    "get_managed_file_map",
    "start_service",
    "stop_service",
    "restart_service",
    "create_site",
    "update_site",
    "delete_site",
    "install_service",
];
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Manifest {
    pub api_version: u8,
    pub id: String,
    pub name: String,
    pub version: String,
    pub module: Module,
    pub architecture: Option<Vec<String>>,
    #[serde(default, deserialize_with = "present")]
    pub runtime: Option<Runtime>,
    #[serde(default, deserialize_with = "present")]
    pub mcp: Option<Mcp>,
    entry: Entries,
    #[serde(default, deserialize_with = "present")]
    description: Option<Value>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Module {
    pub type_flag: String,
    pub platform: Option<Vec<String>>,
}
#[derive(Deserialize)]
pub(super) struct Entries {
    render: Option<String>,
    fork: Option<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Runtime {
    mode: String,
    data_access: String,
}
#[derive(Deserialize)]
pub(super) struct Mcp {
    audit: String,
    pub tools: Vec<Tool>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Tool {
    pub name: String,
    method: String,
    description: String,
    input_schema: Value,
    #[serde(default, deserialize_with = "present")]
    description_i18n: Option<std::collections::BTreeMap<String, String>>,
    #[serde(rename = "readOnly")]
    _read_only: bool,
    #[serde(rename = "risky")]
    _risky: bool,
}

fn invalid(message: &str) -> Error {
    Error::new("plugin_manifest", message)
}
fn valid_id(id: &str) -> bool {
    id.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
}
fn entry(value: &str) -> bool {
    !value.contains(['\\', '\0'])
        && !matches!(value.as_bytes(),[a,b':',..] if a.is_ascii_alphabetic())
        && !value.split('/').any(|p| matches!(p, "" | "." | ".."))
}
impl Manifest {
    pub fn parse(text: &str, scope: &Scope, dir: &Path) -> Result<Self> {
        let m: Self = serde_json::from_str(text)
            .map_err(|_| invalid("Invalid plugin.json fields or JSON"))?;
        if !matches!(m.api_version, 1 | 2)
            || !valid_id(&m.id)
            || !valid_id(&m.module.type_flag)
            || m.name.is_empty()
            || !VERSION
                .as_ref()
                .is_some_and(|pattern| pattern.is_match(&m.version))
        {
            return Err(invalid(
                "Invalid plugin API version, identifier, name or version",
            ));
        }
        if m.description.as_ref().is_some_and(|v| {
            !v.is_string()
                && !v.as_object().is_some_and(|o| {
                    !o.is_empty()
                        && o.values()
                            .all(|s| s.as_str().is_some_and(|s| !s.is_empty()))
                })
        }) {
            return Err(invalid("Invalid localized description"));
        }
        if m.module
            .platform
            .iter()
            .flatten()
            .any(|p| !matches!(p.as_str(), "macOS" | "Windows" | "Linux"))
            || m.architecture
                .iter()
                .flatten()
                .any(|p| !matches!(p.as_str(), "x64" | "arm64" | "ia32" | "arm"))
        {
            return Err(invalid("Invalid platform or architecture declaration"));
        }
        let entries: Vec<_> = [m.entry.render.as_deref(), m.entry.fork.as_deref()]
            .into_iter()
            .flatten()
            .filter(|s| !s.is_empty())
            .collect();
        if entries.is_empty() {
            return Err(invalid("Missing plugin entry"));
        }
        for e in entries {
            if !entry(e) {
                return Err(invalid("Plugin entry must stay inside the package"));
            }
            scope
                .regular(&dir.join(e))
                .map_err(|_| invalid("Plugin entry is missing or has an unsafe identity"))?;
        }
        if m.runtime.is_some() || m.mcp.is_some() {
            if m.api_version != 2
                || m.entry.fork.as_ref().is_none_or(String::is_empty)
                || !m
                    .runtime
                    .as_ref()
                    .is_some_and(|r| r.mode == "dedicated" && r.data_access == "exclusive")
            {
                return Err(invalid(
                    "Capabilities require an API 2 dedicated exclusive fork",
                ));
            }
            if let Some(mcp) = &m.mcp {
                mcp.validate()?
            }
        }
        Ok(m)
    }
}
impl Mcp {
    fn validate(&self) -> Result<()> {
        if self.audit != "metadata-volatile" || !(1..=32).contains(&self.tools.len()) {
            return Err(invalid("Invalid MCP declaration"));
        }
        let mut names: BTreeSet<&str> = HOST_TOOLS.iter().copied().collect();
        for tool in &self.tools {
            let identifier = |s: &str| {
                (1..=64).contains(&s.len())
                    && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
            };
            if tool.description_i18n.as_ref().is_some_and(|values| {
                values.is_empty()
                    || values.len() > 64
                    || values
                        .values()
                        .any(|v| v.trim().is_empty() || v.encode_utf16().count() > 4096)
            }) {
                return Err(invalid("Invalid localized MCP tool description"));
            }
            if !identifier(&tool.name)
                || !names.insert(&tool.name)
                || !identifier(&tool.method)
                || !tool.method.as_bytes()[0].is_ascii_alphabetic()
                || matches!(
                    tool.method.as_str(),
                    "constructor" | "prototype" | "__proto__" | "init" | "initialize" | "close"
                )
                || tool.description.is_empty()
                || tool.description.encode_utf16().count() > 4096
            {
                return Err(invalid("Invalid or reserved MCP tool declaration"));
            }
            schema::validate(&tool.input_schema)?;
        }
        Ok(())
    }
}
