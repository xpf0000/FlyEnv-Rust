//! Host-owned plugin tools. Only manifests with a native adapter are admitted.
use super::{Catalog, ID, MANIFEST, ModuleRegistry, Runtime, args};
use crate::plugins::audit;
use flyenv_shared::{Error, Result, lock};
use serde_json::{Value, json};
use std::time::Instant;

fn definitions() -> &'static [Value] {
    MANIFEST
        .as_ref()
        .ok()
        .and_then(|doc| doc["mcp"]["tools"].as_array())
        .map(Vec::as_slice)
        .unwrap_or_default()
}
impl Runtime {
    pub(super) fn register_tools(&self) {
        if let Ok(mut audit) = self.audit.lock()
            && audit.owner("flyenv_memory_search").is_none()
        {
            audit.register(
                ID,
                &definitions()
                    .iter()
                    .filter_map(|tool| tool["name"].as_str().map(str::to_owned))
                    .collect::<Vec<_>>(),
            );
        }
    }
}
impl Catalog {
    pub(crate) fn tools(&self, modules: &ModuleRegistry) -> Result<Vec<Value>> {
        let report = self.read(modules)?;
        if !(report
            .items
            .iter()
            .any(|row| row.id == ID && row.executable))
        {
            return Ok(vec![]);
        }
        let manifest = MANIFEST.as_ref().map_err(|_| super::unavailable())?;
        Ok(definitions().iter().map(|tool|json!({
            "name":tool["name"],"pluginId":ID,"pluginName":manifest["name"],
            "description":tool["description"],"descriptionZh":tool["descriptionI18n"]["zh"],
            "inputSchema":tool["inputSchema"],"readOnly":tool["readOnly"],"risky":tool["risky"]
        })).collect())
    }

    fn dispatch_tool(
        &self,
        modules: &ModuleRegistry,
        tool: &Value,
        input: &Value,
        authorize: &flyenv_mcp::PluginAuthorization<'_>,
    ) -> Result<Value> {
        authorize(None)?;
        if !args::valid(&tool["inputSchema"], input) {
            return Err(Error::new(
                "invalid_input",
                "Plugin input failed validation",
            ));
        }
        let token = self.capture(modules)?;
        authorize(None)?;
        if tool["risky"] == true || tool["readOnly"] != true {
            authorize(Some(&|| {
                lock(&self.runtime.active)
                    .is_ok_and(|active| active.as_ref() == Some(&token.installation))
                    && self.authorized(modules).is_ok()
            }))?;
        }
        authorize(None)?;
        if lock(&self.runtime.active)?.as_ref() != Some(&token.installation) {
            return Err(Error::new(
                "plugin_stale_generation",
                "Plugin installation changed",
            ));
        }
        self.runtime.registry.dispatch(
            ID,
            tool["method"].as_str().ok_or_else(super::unavailable)?,
            json!([input]),
            Some(&token),
            || {
                self.authorized(modules)?;
                authorize(None)
            },
        )
    }

    pub(crate) fn invoke_tool(
        &self,
        modules: &ModuleRegistry,
        name: &str,
        input: &Value,
        authorize: &flyenv_mcp::PluginAuthorization<'_>,
    ) -> Option<(Value, Value)> {
        let tool = definitions().iter().find(|row| row["name"] == name)?;
        let start = Instant::now();
        let available = self
            .tools(modules)
            .unwrap_or_default()
            .iter()
            .any(|entry| entry["name"] == name);
        // Keep the registered name after unload to apply the same redaction
        // policy to late requests. Never audit an arbitrary method or payload.
        if !available && lock(&self.runtime.audit).ok()?.owner(name) != Some(ID) {
            return None;
        }
        let result = if !available {
            json!({"outcome":"failed","error_code":"tool_unavailable"})
        } else {
            self.dispatch_tool(modules,tool,input,authorize).unwrap_or_else(|err|{
                let code=match err.code{
                    "cancel"|"cancelled"=>"cancelled",
                    code=>audit::error_code(&json!(code),false)
                };
                json!({"outcome":if code=="cancelled"{"cancelled"}else{"failed"},"error_code":code})
            })
        };
        let elapsed = start.elapsed();
        if let Ok(mut audit) = self.runtime.audit.lock() {
            audit.log(name, input, &result, elapsed, None)
        }
        let mut metadata = audit::metadata(name, input, &result, elapsed, None);
        metadata["tool"] = json!(name);
        metadata["pluginId"] = json!(ID);
        Some((result, metadata))
    }
}
