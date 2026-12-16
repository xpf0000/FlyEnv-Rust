//! Keep comments, ordering and untouched syntax in the user's JSONC. All
//! offsets below are byte positions in the original, validated UTF-8 input.
use super::{Client, Result, Row, Value, display, invalid};
use serde::de::IgnoredAny;
use std::{collections::HashSet, ops::Range};

fn masked(text: &str) -> Result<String> {
    let mut bytes = text.as_bytes().to_vec();
    let mut i = 0;
    let mut comma = None;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                comma = None;
                i += 1;
                while i < bytes.len() {
                    match bytes[i] {
                        b'\\' => i += 2,
                        b'"' => {
                            i += 1;
                            break;
                        }
                        _ => i += 1,
                    }
                }
            }
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                let start = i;
                while i < bytes.len() && !matches!(bytes[i], b'\r' | b'\n') {
                    i += 1;
                }
                bytes[start..i].fill(b' ');
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                let start = i;
                i += 2;
                while i + 1 < bytes.len() && !bytes[i..].starts_with(b"*/") {
                    i += 1;
                }
                if i + 1 >= bytes.len() {
                    return Err(invalid());
                }
                i += 2;
                bytes[start..i].fill(b' ');
            }
            b',' => {
                comma = Some(i);
                i += 1;
            }
            b'}' | b']' => {
                if let Some(at) = comma.take() {
                    if !matches!(
                        bytes[..at].iter().rev().find(|b| !b.is_ascii_whitespace()),
                        Some(b'"' | b'}' | b']' | b'e' | b'l' | b'0'..=b'9')
                    ) {
                        return Err(invalid());
                    }
                    bytes[at] = b' ';
                }
                i += 1;
            }
            c => {
                if !c.is_ascii_whitespace() {
                    comma = None
                }
                i += 1;
            }
        }
    }
    String::from_utf8(bytes).map_err(|_| invalid())
}

struct Field {
    name: String,
    key: usize,
    value: Range<usize>,
}
struct Object {
    start: usize,
    fields: Vec<Field>,
}

fn skip(text: &str, i: usize) -> usize {
    text.len() - text[i..].trim_start().len()
}

fn parse_at<T: serde::de::DeserializeOwned>(text: &str, i: usize) -> Result<(T, usize)> {
    let mut stream = serde_json::Deserializer::from_str(&text[i..]).into_iter::<T>();
    let item = stream.next().ok_or_else(invalid)?.map_err(|_| invalid())?;
    Ok((item, i + stream.byte_offset()))
}

fn object(text: &str, start: usize) -> Result<Object> {
    if text.as_bytes().get(start) != Some(&b'{') {
        return Err(invalid());
    }
    let mut fields = vec![];
    let mut names = HashSet::new();
    let mut key = skip(text, start + 1);
    while text.as_bytes().get(key) != Some(&b'}') {
        let (name, end) = parse_at::<String>(text, key)?;
        if !names.insert(name.clone()) {
            return Err(invalid());
        }
        let from = skip(text, skip(text, end) + 1);
        let (_, to) = parse_at::<IgnoredAny>(text, from)?;
        fields.push(Field {
            name,
            key,
            value: from..to,
        });
        let next = skip(text, to);
        if text.as_bytes().get(next) != Some(&b',') {
            break;
        }
        key = skip(text, next + 1);
    }
    Ok(Object { start, fields })
}

struct Document {
    clean: String,
    root: Object,
    servers: Option<Object>,
    section: &'static str,
}
impl Document {
    fn parse(client: Client, text: &str) -> Result<Self> {
        let section = if client == Client::OpenCode {
            "mcp"
        } else {
            "mcpServers"
        };
        let clean = if client == Client::OpenCode {
            masked(text)?
        } else {
            text.to_owned()
        };
        serde_json::from_str::<Value>(&clean).map_err(|_| invalid())?;
        let root = object(&clean, skip(&clean, 0))?;
        let servers = root
            .fields
            .iter()
            .find(|f| f.name == section)
            .map(|f| object(&clean, f.value.start))
            .transpose()?;
        Ok(Self {
            clean,
            root,
            servers,
            section,
        })
    }
}

// Legacy Antigravity files can keep servers at the root alongside preferences.
// Only a recognizable endpoint or executable grants a row and its edit actions.
fn legacy_server(value: &Value) -> bool {
    ["command", "serverUrl", "url", "httpUrl"]
        .iter()
        .any(|key| value[key].as_str().is_some_and(|s| !s.trim().is_empty()))
}

pub(super) fn list(client: Client, text: &str) -> Result<Vec<Row>> {
    let doc = Document::parse(client, text)?;
    let map = match &doc.servers {
        Some(map) => map,
        None if client == Client::Antigravity => &doc.root,
        None => return Ok(vec![]),
    };
    let mut rows = Vec::new();
    for field in &map.fields {
        let value = serde_json::from_str(&doc.clean[field.value.clone()]).map_err(|_| invalid())?;
        if doc.servers.is_some() || legacy_server(&value) {
            rows.push(display(client, &field.name, &value));
        }
    }
    Ok(rows)
}

pub(super) fn edit(client: Client, text: &str, name: &str, entry: Option<Value>) -> Result<String> {
    let doc = Document::parse(client, text)?;
    let mut next = text.to_owned();
    let map = doc.servers.as_ref().unwrap_or(&doc.root);
    let mut flat = false;
    if client == Client::Antigravity && doc.servers.is_none() {
        for field in &map.fields {
            let value =
                serde_json::from_str(&doc.clean[field.value.clone()]).map_err(|_| invalid())?;
            if legacy_server(&value) {
                flat = true
            } else if field.name == name {
                return Err(invalid());
            }
        }
        if flat && name == doc.section {
            return Err(invalid());
        }
    }
    let found = if flat || doc.servers.is_some() {
        map.fields.iter().position(|f| f.name == name)
    } else {
        None
    };
    match (found, entry) {
        (Some(i), Some(value)) => {
            next.replace_range(map.fields[i].value.clone(), &value.to_string())
        }
        (None, Some(value)) => {
            let mut pair = format!("{}: {}", Value::String(name.into()), value);
            if doc.servers.is_none() && !flat {
                pair = format!("\"{}\": {{{pair}}}", doc.section);
            }
            // Insert after the last value but before its optional trailing comma.
            if let Some(last) = map.fields.last() {
                next.insert_str(last.value.end, &format!(",\n    {pair}"));
            } else {
                next.insert_str(map.start + 1, &format!("\n    {pair}\n"));
            }
        }
        (Some(i), None) => {
            let field = &map.fields[i];
            if i + 1 < map.fields.len() {
                let comma = skip(&doc.clean, field.value.end);
                next.remove(comma);
            } else if i > 0 {
                let comma = skip(&doc.clean, map.fields[i - 1].value.end);
                next.replace_range(field.key..field.value.end, "");
                next.remove(comma);
                Document::parse(client, &next)?;
                return Ok(next);
            } else if client == Client::OpenCode {
                // The final optional comma was masked together with comments.
                let end = skip(&doc.clean, field.value.end);
                let tail = &text[field.value.end..end];
                if let Some(index) = trailing_comma(tail) {
                    next.remove(field.value.end + index);
                }
            }
            next.replace_range(field.key..field.value.end, "");
        }
        (None, None) => return Ok(next),
    }
    Document::parse(client, &next)?;
    Ok(next)
}

fn trailing_comma(text: &str) -> Option<usize> {
    let mut tail = text.trim_start();
    loop {
        if tail.starts_with(',') {
            return Some(text.len() - tail.len());
        }
        if tail.starts_with("//") {
            tail = tail[tail.find(['\n', '\r'])?..].trim_start();
        } else {
            let comment = tail.strip_prefix("/*")?;
            tail = comment[comment.find("*/")? + 2..].trim_start();
        }
    }
}
