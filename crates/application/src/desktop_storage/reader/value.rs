//! Blink's serialized script value envelope and the V8 clone subset produced
//! by JSON.parse(JSON.stringify(projects)) and StorageSetAsync. Object references,
//! external blobs and executable objects do not belong to this data model.
use super::{
    Result,
    bytes::{Bytes, uncompress},
    invalid,
};
use serde_json::{Map, Number, Value};

pub(super) fn decode_bounded(raw: &[u8], available: &mut usize, name: &str) -> Result<Value> {
    let mut input = Bytes(raw);
    let expanded;
    if let Some(data) = input.0.strip_prefix(&[0xff, 17, 2]) {
        expanded = uncompress(data)?;
        input = Bytes(&expanded);
    }
    *available = available.checked_sub(input.0.len()).ok_or_else(invalid)?;
    if input.byte()? != 0xff {
        return Err(invalid());
    }
    let blink = input.varint()?;
    if blink >= 16 {
        if blink >= 21 {
            // SerializedScriptValue's trailer offset (u64) and length (u32).
            if input.byte()? != 0xfe || input.take(12)? != [0; 12] {
                return Err(invalid());
            }
        }
        if input.byte()? != 0xff {
            return Err(invalid());
        }
        input.varint()?;
    }
    let mut budget = 200_000;
    // Settings V2 used Object.keys(modelProfiles) as the fallback model
    // order. serde_json's sorted map cannot represent this information.
    let mut order = Vec::new();
    let path = if name == "flyenv-llama-cpp-settings-v2" {
        Some(&["data", "modelProfiles"][..])
    } else {
        None
    };
    let mut value = read(&mut input, 0, &mut budget, path, &mut order)?;
    if path.is_some() && value["data"]["modelProfiles"].is_object() {
        value["data"]["profileOrder"] = Value::Array(order);
    }
    if !input.0.iter().all(|b| *b == 0) {
        return Err(invalid());
    }
    Ok(value)
}

fn tag(input: &mut Bytes<'_>) -> Result<u8> {
    loop {
        let next = input.byte()?;
        if next != 0 {
            return Ok(next);
        }
    }
}

fn string(input: &mut Bytes<'_>, kind: u8) -> Result<String> {
    let raw = input.field()?;
    match kind {
        b'"' => Ok(raw.iter().copied().map(char::from).collect()),
        b'S' => String::from_utf8(raw.to_vec()).map_err(|_| invalid()),
        b'c' if raw.len().is_multiple_of(2) => {
            let words = raw
                .as_chunks::<2>()
                .0
                .iter()
                .copied()
                .map(u16::from_le_bytes);
            char::decode_utf16(words)
                .collect::<std::result::Result<String, _>>()
                .map_err(|_| invalid())
        }
        _ => Err(invalid()),
    }
}

fn integer(input: &mut Bytes<'_>, kind: u8) -> Result<i64> {
    let n = u32::try_from(input.varint()?).map_err(|_| invalid())?;
    Ok(if kind == b'I' {
        i64::from(((n >> 1) as i32) ^ -((n & 1) as i32))
    } else {
        i64::from(n)
    })
}

fn read(
    input: &mut Bytes<'_>,
    depth: usize,
    budget: &mut usize,
    path: Option<&[&str]>,
    order: &mut Vec<Value>,
) -> Result<Value> {
    if depth > 64 || *budget == 0 {
        return Err(invalid());
    }
    *budget -= 1;
    match tag(input)? {
        b'_' | b'0' => Ok(Value::Null),
        b'F' => Ok(Value::Bool(false)),
        b'T' => Ok(Value::Bool(true)),
        kind @ (b'I' | b'U') => Ok(Value::from(integer(input, kind)?)),
        b'N' => {
            let n = f64::from_bits(input.number(8)?);
            // V8 stores Date.now() and other large integers as doubles. Match
            // JSON.stringify for exactly representable integral JS numbers.
            if n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0 {
                Ok(Value::from(n as i64))
            } else {
                Ok(Value::Number(Number::from_f64(n).ok_or_else(invalid)?))
            }
        }
        kind @ (b'"' | b'c' | b'S') => Ok(Value::String(string(input, kind)?)),
        b'o' => {
            let mut fields = Map::new();
            loop {
                let kind = tag(input)?;
                if kind == b'{' {
                    break;
                }
                let key = match kind {
                    b'I' | b'U' => integer(input, kind)?.to_string(),
                    _ => string(input, kind)?,
                };
                let next = path
                    .and_then(|p| p.split_first())
                    .and_then(|(field, rest)| (*field == key).then_some(rest));
                if path == Some(&[][..]) {
                    order.push(Value::String(key.clone()));
                }
                if fields
                    .insert(key, read(input, depth + 1, budget, next, order)?)
                    .is_some()
                {
                    return Err(invalid());
                }
            }
            if input.size()? != fields.len() {
                return Err(invalid());
            }
            Ok(Value::Object(fields))
        }
        b'A' => {
            let count = input.size()?;
            if count > *budget || count > input.0.len() {
                return Err(invalid());
            }
            let items = (0..count)
                .map(|_| read(input, depth + 1, budget, None, order))
                .collect::<Result<Vec<_>>>()?;
            if tag(input)? != b'$' || input.varint()? != 0 || input.size()? != count {
                return Err(invalid());
            }
            Ok(Value::Array(items))
        }
        _ => Err(invalid()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn decode(raw: &[u8]) -> Result<Value> {
        let mut budget = 2048;
        decode_bounded(raw, &mut budget, "")
    }

    #[test]
    fn js_numbers_reach_integer_fields_and_preserve_fractions() -> Result<()> {
        let decode_n = |n: f64| decode(&[&[0xff, 15, b'N'][..], &n.to_le_bytes()].concat());
        assert_eq!(
            decode_n(1_714_651_189_123.0)?.as_u64(),
            Some(1_714_651_189_123)
        );
        assert_eq!(decode_n(-1.5)?.as_f64(), Some(-1.5));
        assert!(decode_n(f64::NAN).is_err());
        Ok(())
    }

    #[test]
    fn numeric_object_keys_reach_json_without_collisions() -> Result<()> {
        let data = decode(&[255, 15, b'o', b'I', 2, b'T', b'U', 128, 2, b'F', b'{', 2])?;
        assert_eq!(data, serde_json::json!({"1":true,"256":false}));
        assert!(decode(&[255, 15, b'o', b'I', 2, b'T', b'"', 1, b'1', b'F', b'{', 2]).is_err());
        Ok(())
    }

    #[test]
    fn unsupported_or_incomplete_values_are_not_empty_lists() {
        for raw in [
            &[255, 15, b'A', 1, b'I', 2][..],
            &[255, 17, 1, 0],
            &[255, 15, b'^', 1],
            &[255, 15, b'c', 1, 1],
            &[255, 15, b'['],
            &[255, 15, b'o', b'{', 1],
        ] {
            assert!(decode(raw).is_err());
        }
    }
}
