//! Built-in MCP definitions from FlyEnv c39c72d. The protocol order comes from
//! MCPServer.buildToolDefs; the renderer order comes from mcpToolCatalog.
//! Recheck the pinned snapshot with node tests/parity/mcp-catalog/compare.cjs.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, sync::LazyLock};

pub static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    // An invalid embedded catalog must never enable a tool or a resource.
    serde_json::from_str(include_str!("catalog.json")).unwrap_or_default()
});

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub ui: Vec<String>,
    pub defaults: Vec<String>,
    pub risky: Vec<String>,
    pub approval: BTreeMap<String, String>,
    pub queryable: Vec<String>,
    pub installable: Vec<String>,
    pub lifecycle: Vec<String>,
    pub database: Vec<String>,
    pub tools: Vec<Tool>,
    pub resources: Vec<Resource>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Resource {
    pub uri: String,
    pub name: String,
    pub mime_type: String,
    #[serde(skip_serializing)]
    pub required_tool: String,
}

impl Catalog {
    /// Static membership only. Dispatch must separately consult current permissions.
    pub fn tool(&self, name: &str) -> Option<&Tool> {
        self.tools.iter().find(|t| t.name == name)
    }

    pub fn enabled_tools(&self, enabled: &[String]) -> Vec<&Tool> {
        self.tools
            .iter()
            .filter(|t| enabled.contains(&t.name))
            .collect()
    }

    pub fn enabled_resources(&self, enabled: &[String]) -> Vec<&Resource> {
        self.resources
            .iter()
            .filter(|r| enabled.contains(&r.required_tool))
            .collect()
    }

    pub fn enabled_resource(&self, enabled: &[String], uri: &str) -> Option<&Resource> {
        self.resources
            .iter()
            .find(|r| r.uri == uri && enabled.contains(&r.required_tool))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn protocol_order_and_renderer_defaults_are_distinct() {
        let c = &*CATALOG;
        assert_eq!(c.ui.len(), 18);
        assert_eq!(c.tools.len(), 18);
        assert_eq!(c.ui[2], "list_log_files");
        assert_eq!(c.tools[2].name, "list_sites");
        assert_eq!(c.defaults.len(), 16);
        assert_eq!(c.approval.len(), 7);
        assert_eq!(c.risky.len(), 7);
        for name in &c.ui {
            let tool = c.tool(name).unwrap();
            assert_eq!(
                c.defaults.contains(name),
                !matches!(name.as_str(), "delete_site" | "install_service")
            );
            assert_eq!(
                c.approval.get(name).map(String::as_str),
                c.risky.contains(name).then_some("confirm")
            );
            let fields = json!(tool);
            assert_eq!(fields.as_object().unwrap().len(), 3);
            assert_eq!(fields["inputSchema"]["type"], "object");
            assert!(!tool.description.is_empty());
        }
        let enabled = ["list_sites", "missing", "list_services", "list_sites"].map(str::to_owned);
        assert_eq!(
            c.enabled_tools(&enabled)
                .iter()
                .map(|tool| tool.name.as_str())
                .collect::<Vec<_>>(),
            ["list_services", "list_sites"]
        );
        assert!(c.enabled_tools(&[]).is_empty());
        assert!(c.tool("missing").is_none());
    }

    #[test]
    fn resource_authorization_controls_listing_and_reading() {
        let c = &*CATALOG;
        assert_eq!(c.resources.len(), 2);
        for (flag, uri, name) in [
            ("list_services", "flyenv://services", "FlyEnv services"),
            ("list_sites", "flyenv://sites", "FlyEnv local sites"),
        ] {
            let enabled = [flag.to_owned()];
            let resources = c.enabled_resources(&enabled);
            assert_eq!(
                json!(resources),
                json!([{"uri":uri,"name":name,"mimeType":"application/json"}])
            );
            assert_eq!(
                c.enabled_resource(&enabled, uri).unwrap().required_tool,
                flag
            );
            assert!(c.enabled_resource(&[], uri).is_none());
            assert!(c.enabled_resource(&enabled, "flyenv://unknown").is_none());
        }
    }

    #[test]
    fn schemas_use_their_own_flag_sets() {
        let c = &*CATALOG;
        assert_eq!(
            [
                c.queryable.len(),
                c.installable.len(),
                c.lifecycle.len(),
                c.database.len()
            ],
            [51, 49, 34, 7]
        );
        let flags = |name| &c.tool(name).unwrap().input_schema["properties"]["flag"]["enum"];
        assert_eq!(
            c.tool("list_services").unwrap().input_schema["properties"]["flags"]["items"]["enum"],
            json!(c.queryable)
        );
        for (names, scope) in [
            (
                &[
                    "service_status",
                    "get_service_exec_info",
                    "get_managed_file_map",
                    "list_log_files",
                    "list_config_files",
                ][..],
                &c.queryable,
            ),
            (&["list_online_versions", "install_service"], &c.installable),
            (
                &["start_service", "stop_service", "restart_service"],
                &c.lifecycle,
            ),
            (&["get_database_connection_info"], &c.database),
        ] {
            for name in names {
                assert_eq!(flags(name), &json!(scope), "{name}");
            }
        }
        for name in ["node", "pure-ftpd"] {
            assert!(c.queryable.iter().any(|s| s == name));
            assert!(!c.installable.iter().any(|s| s == name));
        }
        assert!(c.database.iter().any(|s| s == "clickhouse"));
        assert!(c.installable.iter().any(|s| s == "bun"));
        assert!(!c.installable.iter().any(|s| s == "mcp"));
        for flag in ["dns", "ftp-srv", "bun"] {
            assert!(!c.lifecycle.iter().any(|s| s == flag));
        }
        for scope in [&c.queryable, &c.installable, &c.lifecycle] {
            assert!(scope.ends_with(&["temporal".to_owned(), "temporal-cli".to_owned()]));
        }
    }
}
