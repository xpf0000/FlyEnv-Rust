//! Integer counters transported as JSON numbers must round-trip exactly in JS.
use serde::{Deserialize, Deserializer, Serializer};

pub const MAX_INTEGER: u64 = (1u64 << 53) - 1;

pub fn serialize<S: Serializer>(value: &u64, serializer: S) -> Result<S::Ok, S::Error> {
    if *value > MAX_INTEGER {
        return Err(serde::ser::Error::custom(
            "counter exceeds the exact JavaScript integer range",
        ));
    }
    serializer.serialize_u64(*value)
}
pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
    let value = u64::deserialize(deserializer)?;
    if value > MAX_INTEGER {
        return Err(serde::de::Error::custom(
            "counter exceeds the exact JavaScript integer range",
        ));
    }
    Ok(value)
}
pub fn optional<S: Serializer>(value: &Option<u64>, serializer: S) -> Result<S::Ok, S::Error> {
    match value {
        Some(n) => serialize(n, serializer),
        None => serializer.serialize_none(),
    }
}
