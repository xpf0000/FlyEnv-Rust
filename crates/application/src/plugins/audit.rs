//! PluginMCPAudit.ts and MCPAudit.logPlugin at c39c72d. Volatile detail
//! never feeds the file projection. Ownership survives disable and removal.
use chrono::{SecondsFormat, Utc};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, VecDeque},
    time::Duration,
};

const SEARCH: &str = "flyenv_memory_search";
fn fields(name: &str) -> &'static [&'static str] {
    match name {
        SEARCH => &[
            "scope",
            "project_path",
            "queries",
            "type",
            "topic",
            "tags",
            "include_global",
            "status",
            "include_expired",
            "limit",
        ],
        "flyenv_memory_get" => &["scope", "project_path", "id", "revision"],
        "flyenv_memory_store" => &[
            "scope",
            "project_path",
            "type",
            "topic",
            "title",
            "summary",
            "tags",
            "source",
            "status",
            "pinned",
            "expires_at",
            "occurred_at",
            "request_id",
            "create_project",
        ],
        "flyenv_memory_update" => &[
            "scope",
            "project_path",
            "id",
            "expected_revision",
            "request_id",
            "reason",
            "changes",
        ],
        "flyenv_memory_forget" => &[
            "scope",
            "project_path",
            "id",
            "expected_revision",
            "request_id",
        ],
        _ => &[],
    }
}

fn without_content(value: &Value) -> Value {
    match value {
        Value::Object(obj) => Value::Object(
            obj.iter()
                .filter(|(k, _)| k.as_str() != "content")
                .map(|(k, v)| (k.clone(), without_content(v)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(without_content).collect()),
        other => other.clone(),
    }
}

pub(super) fn error_code(raw: &Value, detailed: bool) -> &'static str {
    match raw.as_str().unwrap_or_default() {
        "project_unregistered" if detailed => "project_unregistered",
        "tool_unavailable" => "tool_unavailable",
        "tool_disabled" => "tool_disabled",
        "plugin_stale_generation" => "plugin_stale_generation",
        "plugin_owner_stopping" => "plugin_owner_stopping",
        "plugin_owner_busy" => "plugin_owner_busy",
        "plugin_closed_or_stopping" => "plugin_closed_or_stopping",
        "plugin_unavailable" => "plugin_unavailable",
        "plugin_initialization_failed" => "plugin_initialization_failed",
        "plugin_exit_timeout" => "plugin_exit_timeout",
        "plugin_result_unknown" => "plugin_result_unknown",
        "plugin_request_failed" => "plugin_request_failed",
        "invalid_input" => "invalid_input",
        "cancelled" => "cancelled",
        _ => "operation_failed",
    }
}

fn receipt_id(value: &Value) -> bool {
    let Some(raw) = value.as_str() else {
        return false;
    };
    let bytes = raw.as_bytes();
    bytes.len() == 36
        && matches!(bytes[14], b'1'..=b'8')
        && matches!(bytes[19], b'8' | b'9' | b'a' | b'A' | b'b' | b'B')
        && uuid::Uuid::try_parse_ascii(bytes).is_ok()
}

fn identity(client: &Value) -> Value {
    let name = client["name"]
        .as_str()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let known = matches!(
        name.as_str(),
        "codex" | "kimi" | "claude" | "claude-code" | "flyenv"
    );
    let mut data =
        json!({"name":if known {name.as_str()} else {"other"}, "source":"self-reported"});
    if let Some(version) = client["version"].as_str()
        && version.len() <= 14
        && version.split('.').count() == 3
        && version
            .split('.')
            .all(|s| (1..=4).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit()))
    {
        data["version"] = json!(version);
    }
    data
}

fn common(args: &Value, result: &Value, elapsed: Duration, client: Option<&Value>) -> Value {
    let outcome = result["outcome"]
        .as_str()
        .filter(|v| {
            matches!(
                *v,
                "success"
                    | "partial"
                    | "failed"
                    | "conflict"
                    | "unknown"
                    | "deleted"
                    | "already_deleted"
                    | "busy"
                    | "cancelled"
                    | "disabled"
            )
        })
        .unwrap_or("failed");
    let millis = (elapsed.as_nanos() + 500_000) / 1_000_000;
    let mut row = json!({
        "time":Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
        "outcome":outcome,
        "duration_ms":millis.min(u64::MAX as u128) as u64,
    });
    for key in ["id", "request_id"] {
        if let Some(value) = [&result[key], &result["data"][key], &args[key]]
            .into_iter()
            .find(|v| !v.is_null())
            && receipt_id(value)
        {
            row[key] = value.clone();
        }
    }
    if let Some(revision) = [&result["revision"], &result["data"]["revision"]]
        .into_iter()
        .find(|v| !v.is_null())
        .and_then(Value::as_u64)
        .filter(|v| (1..=9_007_199_254_740_991).contains(v))
    {
        row["revision"] = json!(revision);
    }
    if let Some(client) = client.filter(|v| v.is_object()) {
        row["client"] = identity(client);
    }
    row
}

/// The caller adds only the registered tool and plugin ID. Never persist a
/// raw name supplied by a client, or derive this row from volatile detail.
pub(super) fn metadata(
    _name: &str,
    args: &Value,
    result: &Value,
    elapsed: Duration,
    client: Option<&Value>,
) -> Value {
    let mut row = common(args, result, elapsed, client);
    row["args"] = json!({});
    row["success"] = json!(matches!(
        row["outcome"].as_str(),
        Some("success" | "already_deleted")
    ));
    if let Some(code) = result.get("error_code") {
        row["error"] = json!(error_code(code, false));
    }
    row
}

fn details(row: &mut Value, name: &str, args: &Value, result: &Value) {
    let keys = fields(name);
    let mut request = json!({});
    for &key in keys {
        if let Some(value) = args.get(key) {
            request[key] = without_content(value);
        }
    }
    if name == SEARCH && args.get("cursor").is_some() {
        request["cursor_provided"] = json!(true);
    }
    let detailed = !keys.is_empty();
    let mut response = json!({"outcome":row["outcome"]});
    if let Some(code) = result.get("error_code") {
        row["error_code"] = json!(error_code(code, detailed));
        response["error_code"] = row["error_code"].clone();
    }
    if detailed {
        for key in ["data", "warnings"] {
            if let Some(value) = result.get(key) {
                response[key] = without_content(value);
            }
        }
    }
    if name == SEARCH
        && let Some(data) = response.get_mut("data").and_then(Value::as_object_mut)
        && data.remove("next_cursor").is_some()
    {
        data.insert("has_next_cursor".to_owned(), json!(true));
    }
    if let Some(flag) = result.get("isError") {
        response["isError"] = json!(flag == true);
    }
    row["request"] = request;
    row["response"] = response;
}

#[derive(Default)]
pub(super) struct Audit {
    tools: HashMap<String, String>,
    rows: VecDeque<Value>,
    sequence: u64,
}
impl Audit {
    pub(super) fn register(&mut self, plugin_id: &str, names: &[String]) {
        for name in names {
            self.tools.insert(name.clone(), plugin_id.to_owned());
        }
    }
    pub(super) fn owner(&self, name: &str) -> Option<&str> {
        self.tools.get(name).map(String::as_str)
    }
    pub(super) fn log(
        &mut self,
        name: &str,
        args: &Value,
        result: &Value,
        elapsed: Duration,
        client: Option<&Value>,
    ) {
        let mut row = common(args, result, elapsed, client);
        self.sequence += 1;
        row["call_id"] = json!(self.sequence);
        if let Some(plugin) = self.owner(name) {
            row["pluginId"] = json!(plugin);
            row["tool"] = json!(name);
        } else {
            row["tool"] = json!("unknown_tool");
        }
        let data = &result["data"];
        if let Some(hits) = [&data["results"], &data["hits"]]
            .into_iter()
            .find(|v| !v.is_null())
            .and_then(Value::as_array)
        {
            row["hit_count"] = json!(hits.len());
        }
        if let Some(truncated) = data["truncated"].as_bool() {
            row["truncated"] = json!(truncated);
        }
        details(&mut row, name, args, result);
        if self.rows.len() == 200 {
            self.rows.pop_front();
        }
        self.rows.push_back(row);
    }
    pub(super) fn list(&self, plugin_id: &str) -> Value {
        Value::Array(
            self.rows
                .iter()
                .filter(|r| r["pluginId"] == plugin_id)
                .cloned()
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests;
