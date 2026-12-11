use super::disk::Scope;
use flyenv_shared::{Error, Result};
use regex::Regex;
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeSet, path::Path, sync::LazyLock};

static VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$").unwrap()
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
    pub runtime: Option<Runtime>,
    pub mcp: Option<Mcp>,
    entry: Entries,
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
            || !VERSION.is_match(&m.version)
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
                    "constructor" | "prototype" | "__proto__" | "init" | "close"
                )
                || tool.description.is_empty()
                || tool.description.encode_utf16().count() > 4096
                || tool.input_schema.get("type").and_then(Value::as_str) != Some("object")
                || !schema_node(&tool.input_schema, &tool.input_schema, 0)
                || serde_json::to_vec(&tool.input_schema).map_or(true, |v| v.len() > 65536)
            {
                return Err(invalid("Invalid or reserved MCP tool declaration"));
            }
        }
        // The JS host compiles JSON Schemas with AJV. No native execution qualification
        // is issued for any declared capability until its full validator exists.
        Ok(())
    }
}

fn schema_node(node: &Value, root: &Value, depth: usize) -> bool {
    if depth > 32 {
        return false;
    }
    if node.is_boolean() {
        return true;
    }
    let Some(obj) = node.as_object() else {
        return false;
    };
    let valid_type = |v: &Value| {
        matches!(
            v.as_str(),
            Some("object" | "array" | "string" | "number" | "integer" | "boolean" | "null")
        )
    };
    if let Some(reference) = obj.get("$ref")
        && !reference
            .as_str()
            .and_then(|s| s.strip_prefix('#'))
            .is_some_and(|p| p.starts_with('/') && root.pointer(p).is_some())
    {
        return false;
    }
    if let Some(ty) = obj.get("type")
        && !valid_type(ty)
        && !ty.as_array().is_some_and(|a| a.iter().all(valid_type))
    {
        return false;
    }
    if let Some(req) = obj.get("required")
        && !req
            .as_array()
            .is_some_and(|a| a.iter().all(Value::is_string))
    {
        return false;
    }
    for key in ["properties", "patternProperties", "$defs", "definitions"] {
        if let Some(children) = obj.get(key)
            && !children
                .as_object()
                .is_some_and(|m| m.values().all(|c| schema_node(c, root, depth + 1)))
        {
            return false;
        }
    }
    for key in ["items", "additionalProperties", "not", "if", "then", "else"] {
        if let Some(child) = obj.get(key)
            && !schema_node(child, root, depth + 1)
        {
            return false;
        }
    }
    for key in ["anyOf", "oneOf", "allOf", "prefixItems"] {
        if let Some(children) = obj.get(key)
            && !children
                .as_array()
                .is_some_and(|a| !a.is_empty() && a.iter().all(|c| schema_node(c, root, depth + 1)))
        {
            return false;
        }
    }
    if obj
        .get("enum")
        .is_some_and(|v| !v.as_array().is_some_and(|a| !a.is_empty()))
    {
        return false;
    }
    for key in [
        "minLength",
        "maxLength",
        "minItems",
        "maxItems",
        "minProperties",
        "maxProperties",
    ] {
        if obj
            .get(key)
            .is_some_and(|v| !v.as_u64().is_some_and(|n| n <= 9_007_199_254_740_991))
        {
            return false;
        }
    }
    for key in [
        "minimum",
        "maximum",
        "exclusiveMinimum",
        "exclusiveMaximum",
        "multipleOf",
    ] {
        if obj.get(key).is_some_and(|v| !v.is_number()) {
            return false;
        }
    }
    obj.get("pattern").is_none_or(Value::is_string)
}
