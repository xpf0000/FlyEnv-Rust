//! FlyEnv c39c72d, fork/RecordStore.ts. The engine resolves and leases a
//! single scope, then passes normalized requests. Only public MemoryResult
//! fields leave this module. The commit point is the record JSON rename.
mod deletion;
mod disk;
mod document;
#[cfg(test)]
mod tests;

use super::validation::is_uuid;
use chrono::{SecondsFormat, Utc};
use disk::Version;
use document::{matching_receipt, sha};
pub(super) use document::{request_digest, store_id};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
};
use uuid::Uuid;

type Result<T> = std::result::Result<T, &'static str>;
const RECORD_LIMIT: usize = 256 * 1024;
const BODY_LIMIT: usize = 16 * 1024;

fn load(
    dir: &Path,
    id: &str,
    expected_bytes: Option<usize>,
) -> Result<Option<(Value, usize, Version)>> {
    if !is_uuid(id) {
        return Err("invalid_input");
    }
    let (bytes, version) =
        match disk::read(dir, &["records"], &format!("{id}.json"), expected_bytes) {
            Ok(found) => found,
            Err("record_not_found") => return Ok(None),
            Err(code) => return Err(code),
        };
    let doc = serde_json::from_slice(&bytes).map_err(|_| "record_corrupt")?;
    document::validate(&doc, id)?;
    Ok(Some((doc, bytes.len(), version)))
}

pub(super) fn read_document(
    dir: &Path,
    id: &str,
    expected_bytes: Option<usize>,
) -> Result<Option<(Value, usize)>> {
    Ok(load(dir, id, expected_bytes)?.map(|(doc, size, _)| (doc, size)))
}

fn body(dir: &Path, snap: &Value) -> Result<String> {
    let (id, name) = snap["body_ref"]
        .as_str()
        .and_then(|s| s.split_once('/'))
        .ok_or("record_corrupt")?;
    let (bytes, _) = disk::read(dir, &["bodies", id], name, None)?;
    if snap["body_bytes"] != bytes.len() || snap["body_sha256"] != sha(&bytes) {
        return Err("body_corrupt");
    }
    String::from_utf8(bytes).map_err(|_| "body_corrupt")
}

fn get(dir: &Path, doc: &Value, request: &Value) -> Result<Value> {
    let selected = match request.get("revision") {
        None => &doc["current"],
        Some(r) => document::snapshots(doc)
            .find(|snap| &snap["revision"] == r)
            .ok_or("revision_not_found")?,
    };
    let mut metadata = selected.as_object().ok_or("record_corrupt")?.clone();
    for key in ["body_ref", "body_bytes", "body_sha256", "receipt"] {
        metadata.remove(key);
    }
    metadata.insert("content".into(), Value::String(body(dir, selected)?));
    Ok(json!({"outcome":"success","data":metadata}))
}

// In-memory only, as in ScopeCoordinator. On worker restart the persisted
// receipt is authoritative. Under a live lease a read failure must keep the
// write barrier up for the entire scope, even for a different record ID.
struct Pending {
    id: String,
    receipt: Value,
}
static UNKNOWN: LazyLock<Mutex<HashMap<PathBuf, Pending>>> = LazyLock::new(Mutex::default);
pub(super) fn reset(root: &Path) {
    UNKNOWN
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|path, _| !path.starts_with(root));
    deletion::reset(root);
}
pub(super) fn recover(dir: &Path) -> Result<Vec<Value>> {
    reconcile(dir).map_err(|_| "scope_commit_unknown")?;
    deletion::scan(dir)
}

fn reconcile(dir: &Path) -> Result<()> {
    let mut unknown = UNKNOWN.lock().map_err(|_| "scope_commit_unknown")?;
    let Some(pending) = unknown.get(dir) else {
        return Ok(());
    };
    if let Some((doc, _)) = read_document(dir, &pending.id, None)? {
        let receipt = &pending.receipt;
        let operation = receipt["operation"]
            .as_str()
            .ok_or("scope_commit_unknown")?;
        let actual = if operation == "forget" && doc["operation"] == "forget" {
            Some(&doc)
        } else {
            matching_receipt(&doc, operation, &receipt["request_id"])
        };
        if let Some(actual) = actual
            && actual["request_digest"] != receipt["request_digest"]
        {
            return Err("recovery_request_conflict");
        }
    }
    unknown.remove(dir);
    Ok(())
}

fn success(id: &str, revision: &Value) -> Value {
    json!({"outcome":"success","data":{"id":id,"revision":revision}})
}

fn commit(
    dir: &Path,
    id: &str,
    doc: &Value,
    content: Option<&str>,
    prior: Option<Version>,
) -> Result<Value> {
    let data = serde_json::to_vec(doc).map_err(|_| "record_corrupt")?;
    if data.len() > RECORD_LIMIT {
        return Err("record_too_large");
    }
    document::validate(doc, id)?;
    let current = &doc["current"];
    let warning = json!([{"code":"unreferenced_body_pending","id":id}]);
    disk::ensure(dir, &["records"])?;
    if let Some(text) = content {
        disk::ensure(dir, &["bodies", id])?;
        let (_, file) = current["body_ref"]
            .as_str()
            .and_then(|s| s.split_once('/'))
            .ok_or("record_corrupt")?;
        if disk::write(dir, &["bodies", id], file, text.as_bytes(), None).is_err() {
            return Ok(
                json!({"outcome":"failed","id":id,"error_code":"body_write_failed","warnings":warning}),
            );
        }
    }
    match disk::write(dir, &["records"], &format!("{id}.json"), &data, prior) {
        Ok(()) => Ok(success(id, &current["revision"])),
        Err("commit_unknown") => {
            UNKNOWN.lock().map_err(|_| "scope_commit_unknown")?.insert(
                dir.into(),
                Pending {
                    id: id.into(),
                    receipt: current["receipt"].clone(),
                },
            );
            Ok(
                json!({"outcome":"unknown","id":id,"revision":current["revision"],"error_code":"record_commit_unknown"}),
            )
        }
        Err(_) => {
            let mut result = json!({"outcome":"failed","id":id,"error_code":"record_write_failed"});
            if content.is_some() {
                result["warnings"] = warning;
            }
            Ok(result)
        }
    }
}

fn mutate(
    dir: &Path,
    id: &str,
    method: &str,
    input: &Value,
    digest: String,
    existing: Option<(Value, usize, Version)>,
) -> Result<Value> {
    let now = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
    let (mut doc, prior, revision, patch) = if let Some((mut doc, _, stamp)) = existing {
        let current = &doc["current"];
        let revision = current["revision"].as_u64().ok_or("record_corrupt")?;
        if let Some(receipt) = matching_receipt(&doc, method, &input["request_id"]) {
            if receipt["request_digest"] != digest {
                return Ok(
                    json!({"outcome":"conflict","id":id,"revision":revision,"error_code":"request_conflict"}),
                );
            }
            // Replays predate the optimistic revision check, including after restart.
            return Ok(success(id, &receipt["result_revision"]));
        }
        if method == "store" {
            return Ok(json!({"outcome":"conflict","id":id,"error_code":"request_conflict"}));
        }
        if input["expected_revision"] != revision {
            return Ok(
                json!({"outcome":"conflict","id":id,"revision":revision,"error_code":"revision_conflict"}),
            );
        }
        let previous = current.clone();
        doc["history"]
            .as_array_mut()
            .ok_or("record_corrupt")?
            .push(previous);
        doc["current"]["change_reason"] = input["reason"].clone();
        (doc, Some(stamp), revision + 1, &input["changes"])
    } else {
        if method != "store" {
            return Err("record_not_found");
        }
        let doc = json!({"schema_version":1,"history":[],"current":{"id":id,"change_reason":"initial","created_at":now}});
        (doc, None, 1, input)
    };
    let current = &mut doc["current"];
    for (key, value) in patch.as_object().ok_or("invalid_input")? {
        if !matches!(
            key.as_str(),
            "content" | "scope" | "project_path" | "create_project" | "request_id"
        ) {
            current[key] = value.clone();
        }
    }
    current["revision"] = json!(revision);
    if current["updated_at"]
        .as_str()
        .is_none_or(|t| t < now.as_str())
    {
        current["updated_at"] = Value::String(now);
    }
    current["receipt"] = json!({"operation":method,"request_id":input["request_id"],"request_digest":digest,"result_revision":revision});
    let content = patch["content"]
        .as_str()
        .filter(|s| current["body_bytes"] != s.len() || current["body_sha256"] != sha(s));
    if let Some(text) = content {
        if text.is_empty() || text.len() > BODY_LIMIT {
            return Err("invalid_input");
        }
        current["body_ref"] = Value::String(format!("{id}/{}.md", Uuid::new_v4()));
        current["body_bytes"] = json!(text.len());
        current["body_sha256"] = Value::String(sha(text));
    } else {
        body(dir, current)?;
    }
    commit(dir, id, &doc, content, prior)
}

fn run(key: &str, dir: &Path, method: &str, input: &Value) -> Result<Value> {
    let id = match method {
        "store" => store_id(key, input["request_id"].as_str().ok_or("invalid_input")?),
        "update" | "get" | "forget" => input["id"].as_str().ok_or("invalid_input")?.to_owned(),
        _ => return Err("invalid_method"),
    };
    let existing = load(dir, &id, None)?;
    if let Some((doc, _, stamp)) = &existing {
        if method == "forget" {
            return Ok(deletion::forget(key, dir, &id, input, doc, *stamp));
        }
        if doc["operation"] == "forget" {
            return Ok(
                json!({"outcome":"deleted","id":id,"revision":doc["deleted_revision"],"error_code":"deleted"}),
            );
        }
        if method == "get" {
            return get(dir, doc, input);
        }
    } else if method != "store" {
        return Err("record_not_found");
    }
    mutate(
        dir,
        &id,
        method,
        input,
        request_digest(key, method, input),
        existing,
    )
}

pub fn call(scope_key: &str, scope_dir: &Path, method: &str, input: Value) -> Value {
    if !matches!(input["scope"].as_str(),Some("global") if scope_key=="global")
        && !matches!(input["scope"].as_str(),Some("project") if scope_key.starts_with("project:"))
    {
        return json!({"outcome":"failed","error_code":"scope_mismatch"});
    }
    let Ok(warnings) = recover(scope_dir) else {
        return json!({"outcome":"unknown","error_code":"scope_commit_unknown"});
    };
    let mut result = run(scope_key, scope_dir, method, &input)
        .unwrap_or_else(|code| json!({"outcome":"failed","error_code":code}));
    if !warnings.is_empty() {
        let mut all = result["warnings"]
            .take()
            .as_array()
            .cloned()
            .unwrap_or_default();
        all.extend(warnings);
        all.truncate(100);
        result["warnings"] = Value::Array(all);
    }
    result
}
