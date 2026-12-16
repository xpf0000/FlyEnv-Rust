use super::*;
use std::sync::atomic::Ordering;

fn text(data: Value, is_error: bool) -> Value {
    let body = match data {
        Value::String(s) => s,
        data => serde_json::to_string_pretty(&data).unwrap_or_default(),
    };
    json!({"content":[{"type":"text","text":body}],"isError":is_error})
}
fn required<'a>(params: &'a Value, key: &str) -> Result<&'a str> {
    params[key]
        .as_str()
        .ok_or_else(|| Error::new("params", format!("Missing {key}")))
}
impl Runtime {
    fn invoke(&self, name: &str, args: &Value, epoch: u64) -> Result<Value> {
        if self.epoch.load(Ordering::Acquire) != epoch {
            return Err(Error::new("cancel", "MCP authorization changed"));
        }
        let cfg = self.config()?;
        if !cfg.enabled_tools.iter().any(|n| n == name) || !self.known(name) {
            return Err(Error::new(
                "disabled",
                format!("Tool not enabled or unknown: {name}"),
            ));
        }
        if !args.is_object() {
            return Err(Error::new("params", "Expected an arguments object"));
        }
        let mut expected = None;
        if CATALOG.risky.iter().any(|n| n == name)
            && cfg.approval.get(name).is_none_or(|p| p != "auto")
        {
            expected = self.backend.revision(name, args)?;
            self.approve(name, args, epoch)?;
        }
        check_active()?;
        let cfg = self.config()?;
        if epoch != self.epoch.load(Ordering::Acquire)
            || !cfg.enabled_tools.iter().any(|n| n == name)
        {
            return Err(Error::new("cancel", "MCP request is no longer active"));
        }
        let result = self
            .backend
            .invoke(name, args, cfg.mask_secrets, expected.as_deref());
        // A partial stop or an installation error may leave committed state.
        if let Ok(mut changes) = self.changes.lock() {
            changes.observe(name, args);
        }
        result
    }

    fn call(&self, params: &Value, epoch: u64) -> Result<Value> {
        let name = required(params, "name")?;
        let args = params
            .get("arguments")
            .cloned()
            .unwrap_or_else(|| json!({}));
        let outcome = self.invoke(name, &args, epoch);
        let error = outcome.as_ref().err().map(|e| e.message.clone());
        let (data, failed) = match outcome {
            Ok(data) => {
                let partial = name == "stop_service"
                    && data["failed"].as_array().is_some_and(|v| !v.is_empty());
                (data, partial)
            }
            Err(e) => {
                let reason = if matches!(e.code, "disabled" | "cancel") {
                    e.message
                } else {
                    format!("Tool {name} failed: {}", e.message)
                };
                (Value::String(reason), true)
            }
        };
        if CATALOG.tool(name).is_some() {
            self.audit(name, args, !failed, error);
        }
        Ok(text(data, failed))
    }
    fn resource(&self, params: &Value, epoch: u64) -> Result<Value> {
        let uri = required(params, "uri")?;
        let cfg = self.config()?;
        let result = (|| {
            let def = CATALOG
                .enabled_resource(&cfg.enabled_tools, uri)
                .ok_or_else(|| {
                    Error::new(
                        "resource",
                        format!("Resource not enabled or unknown: {uri}"),
                    )
                })?;
            let args = if uri == "flyenv://services" {
                json!({"flags":CATALOG.queryable})
            } else {
                json!({})
            };
            let data = self.invoke(&def.required_tool, &args, epoch)?;
            Ok(
                json!({"contents":[{"uri":uri,"mimeType":def.mime_type,"text":serde_json::to_string_pretty(&data).map_err(|e|Error::new("json",e))?}]}),
            )
        })();
        self.audit(
            "read_resource",
            json!({"uri":uri}),
            result.is_ok(),
            result.as_ref().err().map(|e: &Error| e.message.clone()),
        );
        result
    }
    fn execute(&self, method: &str, params: &Value, epoch: u64) -> Result<Value> {
        check_active()?;
        let cfg = self.config()?;
        Ok(match method {
            "initialize" => {
                let version = params["protocolVersion"]
                    .as_str()
                    .filter(|v| {
                        transport::SUPPORTED
                            .split(", ")
                            .any(|supported| supported == *v)
                    })
                    .unwrap_or("2025-11-25");
                json!({"protocolVersion":version,"serverInfo":{"name":"flyenv","version":"1.0.0"},"capabilities":{"tools":{},"resources":{}}})
            }
            "ping" => json!({}),
            "tools/list" => json!({"tools":CATALOG.enabled_tools(&cfg.enabled_tools)}),
            "tools/call" => self.call(params, epoch)?,
            "resources/list" => json!({"resources":CATALOG.enabled_resources(&cfg.enabled_tools)}),
            "resources/read" => self.resource(params, epoch)?,
            _ => return Err(Error::new("method", "Method not found")),
        })
    }
    pub(super) fn dispatch(&self, request: Value, epoch: u64) -> Option<Value> {
        let id = request.get("id")?;
        let method = request.get("method")?.as_str()?;
        let result = self.execute(method, &request["params"], epoch);
        Some(match result {
            Ok(value) => json!({"jsonrpc":"2.0","id":id,"result":value}),
            Err(error) => {
                let code = match error.code {
                    "method" => -32601,
                    "params" => -32602,
                    _ => -32603,
                };
                json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":error.message}})
            }
        })
    }
}
