//! FlyEnv c39c72d plugins/ai-memory/core/{validation,limits}.ts.
//! Normalize before scope resolution and request hashing. serde_json already
//! rejects unpaired UTF-16 code units when decoding a string (bd29ebda).
use chrono::{DateTime, SecondsFormat, Utc};
use regex::Regex;
use serde_json::{Map, Value, json};
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;

type Object = Map<String, Value>;
type Checked<T> = Result<T, &'static str>;
const INVALID: &str = "invalid_input";
const MAX_INTEGER: u64 = (1 << 53) - 1;
const BODY_BYTES: usize = 16 * 1024;
const REQUIRED: &[&str] = &["type", "topic", "title", "summary", "tags", "source"];
const OPTIONAL: &[&str] = &["status", "pinned", "expires_at", "occurred_at"];

fn ensure(condition: bool) -> Checked<()> {
    condition.then_some(()).ok_or(INVALID)
}

fn only(obj: &Object, keys: &[&[&str]]) -> Checked<()> {
    ensure(
        obj.keys()
            .all(|key| keys.iter().any(|group| group.contains(&key.as_str()))),
    )
}

pub fn is_uuid(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 36
        && matches!(bytes[14], b'1'..=b'8')
        && matches!(bytes[19], b'8' | b'9' | b'a' | b'b' | b'A' | b'B')
        && uuid::Uuid::try_parse_ascii(bytes).is_ok()
}

fn raw_text(v: &Value, max: usize) -> Checked<&str> {
    let s = v.as_str().ok_or(INVALID)?;
    ensure(!s.is_empty() && s.len() <= max * 4 && !s.contains('\0') && s.chars().count() <= max)?;
    Ok(s)
}

fn text(v: &Value, max: usize) -> Checked<&str> {
    // JS trim includes BOM but not Unicode NEXT LINE.
    let s = raw_text(v, max)?
        .trim_matches(|c: char| c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}'));
    ensure(!s.is_empty())?;
    Ok(s)
}

fn timestamp(v: &Value) -> Checked<String> {
    static UTC: LazyLock<Option<Regex>> = LazyLock::new(|| {
        Regex::new(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-5][0-9](?:\.[0-9]{1,3})?Z$")
            .ok()
    });
    let s = text(v, 40)?;
    ensure(UTC.as_ref().ok_or(INVALID)?.is_match(s))?;
    let date = s.parse::<DateTime<Utc>>().map_err(|_| INVALID)?;
    Ok(date.to_rfc3339_opts(SecondsFormat::Millis, true))
}

fn integer(v: &mut Value, max: u64) -> Checked<()> {
    // JSON 2.0 and 2e0 have the same Number representation as 2 in JS.
    let n = v.as_f64().ok_or(INVALID)?;
    ensure(n >= 1.0 && n <= max as f64 && n.fract() == 0.0)?;
    *v = Value::from(n as u64);
    Ok(())
}

fn uuid_field(obj: &mut Object, key: &str) -> Checked<()> {
    let v = obj.get_mut(key).ok_or(INVALID)?;
    let id = v.as_str().filter(|s| is_uuid(s)).ok_or(INVALID)?;
    *v = Value::String(id.to_ascii_lowercase());
    Ok(())
}

fn strings(v: &Value, count: usize, max: usize, tags: bool) -> Checked<Value> {
    let items = v.as_array().ok_or(INVALID)?;
    ensure(items.len() <= count)?;
    let mut result = Vec::with_capacity(items.len());
    for item in items {
        let s = text(item, max)?;
        if tags {
            let tag = Value::String(s.nfkc().collect::<String>().to_lowercase());
            if !result.contains(&tag) {
                result.push(tag);
            }
        } else {
            result.push(Value::String(s.into()));
        }
    }
    Ok(Value::Array(result))
}

fn source(value: &mut Value) -> Checked<()> {
    let obj = value.as_object_mut().ok_or(INVALID)?;
    only(
        obj,
        &[&["kind", "agent", "description", "uri", "session_id"]],
    )?;
    ensure(matches!(
        obj.get("kind").and_then(Value::as_str),
        Some("user_statement" | "tool_result" | "document" | "agent_inference")
    ))?;
    for (key, max) in [
        ("agent", 120),
        ("description", 600),
        ("uri", 2048),
        ("session_id", 128),
    ] {
        if let Some(v) = obj.get_mut(key) {
            *v = Value::String(text(v, max)?.into());
        } else if matches!(key, "agent" | "description") {
            return Err(INVALID);
        }
    }
    Ok(())
}

// Shared fields have the same rules in search filters, changes and drafts.
fn fields(obj: &mut Object) -> Checked<()> {
    for (key, v) in obj {
        match key.as_str() {
            "type" => ensure(matches!(
                v.as_str(),
                Some(
                    "preference"
                        | "fact"
                        | "event"
                        | "procedure"
                        | "project_state"
                        | "decision"
                        | "observation"
                        | "note"
                )
            ))?,
            "title" => *v = Value::String(text(v, 120)?.into()),
            "topic" => *v = Value::String(text(v, 160)?.into()),
            "summary" => *v = Value::String(text(v, 600)?.into()),
            "reason" => *v = Value::String(text(v, 600)?.into()),
            "tags" => *v = strings(v, 12, 64, true)?,
            "queries" => *v = strings(v, 8, 240, false)?,
            "cursor" => *v = Value::String(text(v, 4096)?.into()),
            "content" => ensure(raw_text(v, BODY_BYTES)?.len() <= BODY_BYTES)?,
            "source" => source(v)?,
            "status" => ensure(matches!(v.as_str(), Some("active" | "archived")))?,
            "pinned" | "include_global" | "include_expired" | "create_project" => {
                ensure(v.is_boolean())?
            }
            "expires_at" | "occurred_at" if !v.is_null() => *v = Value::String(timestamp(v)?),
            "revision" | "expected_revision" => integer(v, MAX_INTEGER)?,
            "limit" => integer(v, 20)?,
            _ => {}
        }
    }
    Ok(())
}

/// Persisted snapshots carry a body reference instead of inline Markdown.
/// Validate metadata without rewriting historical values or receipt digests.
/// The record reader checks identity, revisions, references and receipts.
pub fn check_metadata(metadata: &Value) -> Checked<()> {
    fn check(v: &Value) -> Checked<()> {
        let obj = v.as_object().ok_or(INVALID)?;
        only(
            obj,
            &[
                REQUIRED,
                OPTIONAL,
                &[
                    "id",
                    "revision",
                    "created_at",
                    "updated_at",
                    "change_reason",
                    "body_ref",
                    "body_sha256",
                    "body_bytes",
                    "receipt",
                ],
            ],
        )?;
        let mut draft = Object::new();
        for &key in REQUIRED.iter().chain(OPTIONAL) {
            if let Some(value) = obj.get(key) {
                draft.insert(key.into(), value.clone());
            } else if !matches!(key, "occurred_at" | "expires_at") {
                return Err(INVALID);
            }
        }
        fields(&mut draft)?;
        text(&v["change_reason"], 600)?;
        for key in ["created_at", "updated_at"] {
            ensure(timestamp(&v[key])? == v[key])?;
        }
        Ok(())
    }
    check(metadata).map_err(|_| "record_corrupt")
}

fn scope(obj: &Object) -> Checked<()> {
    match obj.get("scope").and_then(Value::as_str) {
        Some("project") => {
            // Preserve the protocol's path spellings. Real paths and project
            // identity are resolved later by the macOS project registry.
            static ABSOLUTE: LazyLock<Option<Regex>> =
                LazyLock::new(|| Regex::new(r"^(?:/|[A-Za-z]:[\\/]|\\\\[^\\]+\\[^\\]+)").ok());
            ensure(
                ABSOLUTE
                    .as_ref()
                    .ok_or(INVALID)?
                    .is_match(raw_text(obj.get("project_path").ok_or(INVALID)?, 8192)?),
            )
        }
        Some("global") => ensure(
            !["project_path", "include_global", "create_project"]
                .iter()
                .any(|k| obj.contains_key(*k)),
        ),
        _ => Err(INVALID),
    }
}

pub fn validate(method: &str, mut raw: Value) -> Checked<Value> {
    let obj = raw.as_object_mut().ok_or(INVALID)?;
    scope(obj)?;
    let common: &[&str] = &["scope", "project_path"];
    match method {
        "search" => {
            only(
                obj,
                &[
                    common,
                    &[
                        "queries",
                        "type",
                        "topic",
                        "tags",
                        "include_global",
                        "status",
                        "include_expired",
                        "limit",
                        "cursor",
                    ],
                ],
            )?;
            obj.entry("limit").or_insert(json!(8));
        }
        "get" => {
            only(obj, &[common, &["id", "revision"]])?;
            uuid_field(obj, "id")?;
        }
        "store" => {
            only(
                obj,
                &[
                    common,
                    REQUIRED,
                    OPTIONAL,
                    &["content", "request_id", "create_project"],
                ],
            )?;
            ensure(REQUIRED.iter().all(|k| obj.contains_key(*k)) && obj.contains_key("content"))?;
            uuid_field(obj, "request_id")?;
            obj.entry("status").or_insert(json!("active"));
            obj.entry("pinned").or_insert(json!(false));
        }
        "update" | "forget" => {
            let changes: &[&str] = if method == "update" {
                &["changes", "reason"]
            } else {
                &[]
            };
            only(
                obj,
                &[common, &["id", "expected_revision", "request_id"], changes],
            )?;
            uuid_field(obj, "id")?;
            uuid_field(obj, "request_id")?;
            ensure(obj.contains_key("expected_revision"))?;
            if method == "update" {
                ensure(obj.contains_key("reason"))?;
                let patch = obj
                    .get_mut("changes")
                    .and_then(Value::as_object_mut)
                    .ok_or(INVALID)?;
                only(patch, &[REQUIRED, OPTIONAL, &["content"]])?;
                ensure(!patch.is_empty())?;
                fields(patch)?;
            }
        }
        _ => return Err(INVALID),
    }
    fields(obj)?;
    Ok(raw)
}

#[cfg(test)]
mod tests;
