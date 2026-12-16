//! Logical deletion precedes cleanup. The public result never contains the
//! cleanup inventory or the old record (MemoryEngine.resolvedSingle).
use super::{Pending, Result, UNKNOWN, Version, disk, document, is_uuid, load, request_digest};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
};

fn receipt(tomb: &Value) -> Value {
    json!({"id":tomb["id"],"revision":tomb["deleted_revision"],"cleanup_state":tomb["cleanup_state"]})
}

fn commit(dir: &Path, id: &str, tomb: &Value, prior: Version) -> Result<()> {
    document::validate(tomb, id)?;
    let bytes = serde_json::to_vec(tomb).map_err(|_| "record_corrupt")?;
    if bytes.len() > super::RECORD_LIMIT {
        return Err("record_too_large");
    }
    #[cfg(test)]
    if tomb["cleanup_state"] == "complete" && disk::FAULT.get() == "complete" {
        return Err("record_write_failed");
    }
    let result = disk::write(
        dir,
        &["records"],
        &format!("{id}.json"),
        &bytes,
        Some(prior),
    );
    if result == Err("commit_unknown") {
        UNKNOWN.lock().map_err(|_| "scope_commit_unknown")?.insert(
            dir.into(),
            Pending {
                id: id.into(),
                receipt: tomb.clone(),
            },
        );
    }
    result
}

fn managed_body(name: &str) -> bool {
    if name.strip_suffix(".md").is_some_and(is_uuid) {
        return true;
    }
    name.to_ascii_lowercase()
        .strip_prefix(".memory-")
        .and_then(|s| s.strip_suffix(".tmp"))
        .and_then(|s| s.split_once(".md-"))
        .is_some_and(|(id, nonce)| is_uuid(id) && is_uuid(nonce))
}

fn clean(dir: &Path, id: &str) -> bool {
    let mut done = true;
    let body = ["bodies", id];
    let bodies = disk::entries(dir, &body, |fd, name| {
        if !managed_body(name) || disk::remove_managed(dir, &body, fd, name).is_err() {
            done = false;
        }
        Ok(())
    });
    let prefix = format!(".memory-{id}.json-");
    let temps = disk::entries(dir, &["records"], |fd, name| {
        if name
            .strip_prefix(&prefix)
            .and_then(|s| s.strip_suffix(".tmp"))
            .is_some_and(is_uuid)
            && disk::remove_managed(dir, &["records"], fd, name).is_err()
        {
            done = false;
        }
        Ok(())
    });
    done && bodies.is_ok() && temps.is_ok()
}

fn pending(tomb: &Value) -> Value {
    json!({"outcome":"partial","data":receipt(tomb),"error_code":"deletion_pending"})
}

fn finish(dir: &Path, id: &str, tomb: &Value) -> Value {
    // Never remove a body if the pending marker was replaced or rolled back.
    let Ok(Some((current, _, stamp))) = load(dir, id, None) else {
        return pending(tomb);
    };
    if current != *tomb || !clean(dir, id) {
        return pending(tomb);
    }
    let mut complete = current;
    complete["cleanup_state"] = json!("complete");
    complete["outcome"] = json!("success");
    match commit(dir, id, &complete, stamp) {
        Ok(()) => json!({"outcome":"success","data":receipt(&complete)}),
        Err(code) => {
            let unknown = code == "commit_unknown";
            json!({"outcome":if unknown {"unknown"} else {"partial"},"data":receipt(tomb),
                "error_code":if unknown {"deletion_receipt_unknown"} else {"deletion_receipt_pending"},
                "warnings":[{"code":"content_cleanup_complete"}]})
        }
    }
}

pub(super) fn forget(
    key: &str,
    dir: &Path,
    id: &str,
    input: &Value,
    doc: &Value,
    stamp: Version,
) -> Value {
    let digest = request_digest(key, "forget", input);
    if doc["operation"] == "forget" {
        let same = doc["request_id"] == input["request_id"];
        if same && doc["request_digest"] != digest {
            return json!({"outcome":"conflict","id":id,"error_code":"request_conflict"});
        }
        if doc["cleanup_state"] == "complete" {
            return json!({"outcome":if same {"success"} else {"already_deleted"},"data":receipt(doc)});
        }
        return if same {
            finish(dir, id, doc)
        } else {
            pending(doc)
        };
    }
    let revision = &doc["current"]["revision"];
    if revision != &input["expected_revision"] {
        return json!({"outcome":"conflict","id":id,"revision":revision,"error_code":"revision_conflict"});
    }
    let tomb = json!({"schema_version":1,"operation":"forget","id":id,
        "deleted_revision":revision.as_u64().unwrap_or_default()+1,"request_id":input["request_id"],
        "request_digest":digest,"cleanup_state":"pending","outcome":"partial"});
    match commit(dir, id, &tomb, stamp) {
        Ok(()) => finish(dir, id, &tomb),
        Err("commit_unknown") => {
            json!({"outcome":"unknown","id":id,"error_code":"deletion_commit_unknown"})
        }
        Err(_) => json!({"outcome":"failed","id":id,"error_code":"deletion_commit_failed"}),
    }
}

// Same lifetime as the worker. Restore may replace a scope at the same path.
type Recovered = HashMap<PathBuf, (u64, u64)>;
static RECOVERED: LazyLock<Mutex<Recovered>> = LazyLock::new(Mutex::default);

pub(super) fn reset(root: &Path) {
    RECOVERED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|path, _| !path.starts_with(root));
}
pub(super) fn scan(dir: &Path) -> Result<Vec<Value>> {
    let identity = dir
        .symlink_metadata()
        .ok()
        .filter(|m| m.is_dir())
        .map(|m| (m.dev(), m.ino()));
    if let Some(value) = identity
        && RECOVERED
            .lock()
            .map_err(|_| "scope_commit_unknown")?
            .get(dir)
            == Some(&value)
    {
        return Ok(Vec::new());
    }
    let mut warnings = vec![];
    let result = disk::entries(dir, &["records"], |_, name| {
        let Some(id) = name.strip_suffix(".json").filter(|s| is_uuid(s)) else {
            return Ok(());
        };
        let code = match load(dir, id, None) {
            Ok(Some((doc, _, _))) if doc["cleanup_state"] == "pending" => {
                let result = finish(dir, id, &doc);
                match result["outcome"].as_str() {
                    Some("unknown") => return Err("scope_commit_unknown"),
                    Some("success") => return Ok(()),
                    _ => result["error_code"]
                        .as_str()
                        .unwrap_or("deletion_pending")
                        .to_owned(),
                }
            }
            Err(code) => code.to_owned(),
            _ => return Ok(()),
        };
        if warnings.len() < 100 {
            warnings.push(json!({"code":code,"id":id}))
        }
        Ok(())
    });
    if let Err(code) = result {
        if code == "scope_commit_unknown" {
            return Err(code);
        }
        if warnings.len() < 100 {
            warnings.push(json!({"code":code}))
        }
    }
    if let Some(identity) = identity {
        RECOVERED
            .lock()
            .map_err(|_| "scope_commit_unknown")?
            .insert(dir.into(), identity);
    }
    Ok(warnings)
}
