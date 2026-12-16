//! Cursor v1 is shared with FlyEnv. JS hashes filters in the field insertion
//! order of validateInput(), regardless of incoming request key order.
use super::Snapshot;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Serialize, Serializer, ser::SerializeMap};
use serde_json::Value;
use sha2::{Digest, Sha256};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Cursor<'a> {
    v: u8,
    fingerprint: String,
    scopes: Vec<(&'a str, &'a str)>,
    pub offset: usize,
    pub as_of: i64,
}

fn fingerprint(input: &Value) -> Option<String> {
    let mut data = Vec::new();
    let mut serializer = serde_json::Serializer::new(&mut data);
    let mut filters = serializer.serialize_map(None).ok()?;
    for key in [
        "scope",
        "limit",
        "queries",
        "tags",
        "topic",
        "type",
        "status",
        "include_global",
        "include_expired",
    ] {
        if let Some(value) = input.get(key) {
            filters.serialize_entry(key, value).ok()?;
        }
    }
    filters.end().ok()?;
    Some(format!("{:x}", Sha256::digest(data)))
}

fn safe_number(value: &Value) -> Option<i64> {
    let number = value.as_f64()?;
    (number.fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(&number))
        .then_some(number as i64)
}

impl<'a> Cursor<'a> {
    pub fn read(snapshots: &'a [Snapshot], input: &Value, now: i64) -> Option<Self> {
        let mut scopes: Vec<_> = snapshots
            .iter()
            .map(|s| (s.key.as_str(), s.generation.as_str()))
            .collect();
        scopes.sort_by_key(|pair| pair.0);
        let mut cursor = Self {
            v: 1,
            fingerprint: fingerprint(input)?,
            scopes,
            offset: 0,
            as_of: now,
        };
        if let Some(text) = input["cursor"].as_str() {
            // Node accepts padded Base64 and Base64URL for the same value.
            let raw = text
                .trim_end_matches('=')
                .replace('+', "-")
                .replace('/', "_");
            let data = URL_SAFE_NO_PAD.decode(raw).ok()?;
            let parsed: Value = serde_json::from_slice(&data).ok()?;
            if parsed["v"].as_f64() != Some(1.0)
                || parsed["fingerprint"] != cursor.fingerprint
                || parsed["scopes"] != serde_json::to_value(&cursor.scopes).ok()?
            {
                return None;
            }
            cursor.offset = usize::try_from(safe_number(&parsed["offset"])?).ok()?;
            cursor.as_of = safe_number(&parsed["asOf"])?;
            if cursor.as_of > now {
                return None;
            }
        }
        Some(cursor)
    }
    pub fn encode(&self, offset: usize) -> Result<String, &'static str> {
        let next = Self {
            v: 1,
            fingerprint: self.fingerprint.clone(),
            scopes: self.scopes.clone(),
            offset,
            as_of: self.as_of,
        };
        let bytes = serde_json::to_vec(&next).map_err(|_| "cursor_invalid")?;
        Ok(URL_SAFE_NO_PAD.encode(bytes))
    }
}
