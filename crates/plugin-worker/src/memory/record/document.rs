//! c39c72d core/validation.ts and fork/RecordStore.ts. Metadata-only reads
//! must validate the entire revision chain without opening any body.
use super::super::validation::{check_metadata, is_uuid};
use super::{BODY_LIMIT, Result};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use uuid::Uuid;

pub(super) fn sha(bytes: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn store_id(scope_key: &str, request: &str) -> String {
    let hash = Sha256::digest(format!("flyenv-ai-memory/store/v1\0{scope_key}\0{request}"));
    let mut bytes = [0; 16];
    bytes.copy_from_slice(&hash[..16]);
    bytes[6] = bytes[6] & 0x0f | 0x80;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    Uuid::from_bytes(bytes).to_string()
}

pub fn request_digest(scope_key: &str, operation: &str, input: &Value) -> String {
    // All supported keys are ASCII. Explicitly sort even if another target
    // enables serde_json's preserve_order feature through Cargo unification.
    let mut value = json!({"scope":scope_key, "operation":operation, "input":input});
    if let Some(fields) = value["input"].as_object_mut() {
        fields.remove("scope");
        fields.remove("project_path");
    }
    value.sort_all_objects();
    sha(value.to_string())
}

fn digest(v: &Value) -> bool {
    v.as_str().is_some_and(|s| {
        s.len() == 64
            && s.bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
    })
}

fn uuid(value: &Value) -> bool {
    value.as_str().is_some_and(is_uuid)
}

fn tombstone(v: &Value, id: &str) -> bool {
    v.as_object().is_some_and(|obj| obj.len() == 8)
        && v["id"] == id
        && v["deleted_revision"]
            .as_u64()
            .is_some_and(|n| (2..=9_007_199_254_740_991).contains(&n))
        && uuid(&v["request_id"])
        && digest(&v["request_digest"])
        && matches!(
            (v["cleanup_state"].as_str(), v["outcome"].as_str()),
            (Some("pending"), Some("partial")) | (Some("complete"), Some("success"))
        )
}

fn body_reference(v: &Value, id: &str) -> bool {
    v.as_str()
        .and_then(|s| s.split_once('/'))
        .is_some_and(|(owner, file)| owner == id && file.strip_suffix(".md").is_some_and(is_uuid))
}

pub(super) fn snapshots(doc: &Value) -> impl Iterator<Item = &Value> {
    doc["history"]
        .as_array()
        .into_iter()
        .flatten()
        .chain(std::iter::once(&doc["current"]))
}

pub(super) fn matching_receipt<'a>(
    doc: &'a Value,
    operation: &str,
    request: &Value,
) -> Option<&'a Value> {
    snapshots(doc)
        .map(|s| &s["receipt"])
        .find(|r| r["operation"] == operation && &r["request_id"] == request)
}

pub(super) fn validate(doc: &Value, id: &str) -> Result<()> {
    const CORRUPT: &str = "record_corrupt";
    let fields = doc.as_object().ok_or(CORRUPT)?;
    if doc["schema_version"] != 1 {
        return Err("record_schema_unsupported");
    }
    if !is_uuid(id) {
        return Err(CORRUPT);
    }
    if doc["operation"] == "forget" {
        return tombstone(doc, id).then_some(()).ok_or(CORRUPT);
    }
    if fields.len() != 3 || !doc["history"].is_array() || !doc["current"].is_object() {
        return Err(CORRUPT);
    }
    let mut receipts = HashSet::new();
    for (index, snap) in snapshots(doc).enumerate() {
        check_metadata(snap).map_err(|_| CORRUPT)?;
        let receipt = &snap["receipt"];
        let operation = if index == 0 { "store" } else { "update" };
        if snap["id"] != id
            || snap["revision"].as_u64() != Some(index as u64 + 1)
            || !digest(&snap["body_sha256"])
            || !snap["body_bytes"]
                .as_u64()
                .is_some_and(|n| (1..=BODY_LIMIT as u64).contains(&n))
            || !body_reference(&snap["body_ref"], id)
            || snap["created_at"] != doc["current"]["created_at"]
            || (index == 0 && snap["change_reason"] != "initial")
            || !receipt.as_object().is_some_and(|o| o.len() == 4)
            || receipt["operation"] != operation
            || !uuid(&receipt["request_id"])
            || !digest(&receipt["request_digest"])
            || receipt["result_revision"] != snap["revision"]
            || !receipts.insert((operation, receipt["request_id"].as_str()))
        {
            return Err(CORRUPT);
        }
    }
    Ok(())
}
