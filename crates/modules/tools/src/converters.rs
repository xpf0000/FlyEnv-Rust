use base64::{
    Engine,
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE_NO_PAD},
};
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const LIMIT: usize = 8 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Direction {
    Encode,
    Decode,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Base64Input {
    pub direction: Direction,
    pub text: String,
    pub url_safe: bool,
}

#[derive(Serialize)]
pub(crate) struct Conversion {
    pub text: String,
}

pub(crate) fn convert(input: Base64Input) -> Result<Conversion> {
    if input.text.len() > LIMIT {
        return Err(Error::new("size", "The converter input exceeds 8 MiB"));
    }
    let text = match input.direction {
        Direction::Encode if input.url_safe => URL_SAFE_NO_PAD.encode(input.text.as_bytes()),
        Direction::Encode => STANDARD.encode(input.text.as_bytes()),
        Direction::Decode => decode(&input.text, input.url_safe)?,
    };
    Ok(Conversion { text })
}

fn decode(text: &str, url_safe: bool) -> Result<String> {
    let content = text
        .strip_prefix("data:")
        .and_then(|body| body.split_once(";base64,"))
        .filter(|(metadata, _)| !metadata.contains(['\r', '\n', '\u{2028}', '\u{2029}']))
        .map_or(text, |(_, content)| content);
    let decoded = if url_safe {
        let mut normalized = Vec::with_capacity(content.len());
        for byte in content.bytes() {
            match byte {
                b'-' => normalized.push(b'+'),
                b'_' => normalized.push(b'/'),
                b'+' | b'/' => normalized.push(byte),
                byte if byte.is_ascii_alphanumeric() => normalized.push(byte),
                _ => {}
            }
        }
        STANDARD_NO_PAD.decode(normalized)
    } else {
        let normalized: String = content
            .chars()
            .filter(|&ch| ch != '\u{feff}' && (!ch.is_whitespace() || ch == '\u{0085}'))
            .collect();
        STANDARD.decode(normalized)
    }
    .map_err(|_| Error::new("base64", "Invalid base64 string"))?;
    Ok(String::from_utf8_lossy(&decoded).into_owned())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct UriInput {
    pub direction: Direction,
    pub text: String,
}

pub(crate) fn uri_component(input: UriInput) -> Result<Conversion> {
    if input.text.len() > LIMIT {
        return Err(Error::new("size", "The converter input exceeds 8 MiB"));
    }
    let text = match input.direction {
        Direction::Encode => encode_uri_component(&input.text),
        Direction::Decode => decode_uri_component(&input.text)?,
    };
    Ok(Conversion { text })
}

fn encode_uri_component(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut result = String::with_capacity(input.len());
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            result.push(char::from(byte));
        } else {
            result.push('%');
            result.push(char::from(HEX[(byte >> 4) as usize]));
            result.push(char::from(HEX[(byte & 15) as usize]));
        }
    }
    result
}

fn decode_uri_component(input: &str) -> Result<String> {
    let invalid = || Error::new("url", "Invalid percent-encoded text");
    let mut output = Vec::with_capacity(input.len());
    let mut bytes = input.bytes();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let high = bytes.next().and_then(|ch| char::from(ch).to_digit(16));
            let low = bytes.next().and_then(|ch| char::from(ch).to_digit(16));
            output.push(
                (high
                    .zip(low)
                    .map(|(high, low)| (high << 4) | low)
                    .ok_or_else(invalid)?) as u8,
            );
        } else {
            output.push(byte);
        }
    }
    String::from_utf8(output).map_err(|_| invalid())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct UrlInput {
    pub url: String,
}

#[derive(Serialize)]
pub(crate) struct Parameter {
    pub name: String,
    pub value: String,
}

#[derive(Serialize)]
pub(crate) struct UrlParts {
    pub protocol: String,
    pub username: String,
    pub password: String,
    pub hostname: String,
    pub port: String,
    pub pathname: String,
    pub search: String,
    pub params: Vec<Parameter>,
}

pub(crate) fn url(input: UrlInput) -> Result<UrlParts> {
    if input.url.len() > LIMIT {
        return Err(Error::new("size", "The URL exceeds 8 MiB"));
    }
    let value = url::Url::parse(&input.url).map_err(|error| Error::new("url", error))?;
    let mut params: Vec<Parameter> = Vec::new();
    let mut positions = BTreeMap::<String, usize>::new();
    for (name, value) in value.query_pairs() {
        if let Some(index) = positions.get(name.as_ref()) {
            params[*index].value = value.into_owned();
        } else {
            let name = name.into_owned();
            positions.insert(name.clone(), params.len());
            params.push(Parameter {
                name,
                value: value.into_owned(),
            });
        }
    }
    // Object.entries lists canonical array-index keys before other properties.
    params.sort_by_cached_key(|row| {
        row.name
            .parse::<u32>()
            .ok()
            .filter(|number| *number != u32::MAX && row.name == number.to_string())
            .map_or(u64::MAX, u64::from)
    });
    Ok(UrlParts {
        protocol: format!("{}:", value.scheme()),
        username: value.username().into(),
        password: value.password().unwrap_or_default().into(),
        hostname: value.host_str().unwrap_or_default().into(),
        port: value
            .port()
            .map(|port| port.to_string())
            .unwrap_or_default(),
        pathname: value.path().into(),
        search: value
            .query()
            .filter(|query| !query.is_empty())
            .map(|query| format!("?{query}"))
            .unwrap_or_default(),
        params,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirrors_unicode_and_canonical_base64() {
        let source = "你好, 🌍\n";
        assert_eq!(
            convert(Base64Input {
                direction: Direction::Encode,
                text: source.into(),
                url_safe: false
            })
            .unwrap()
            .text,
            "5L2g5aW9LCDwn4yNCg=="
        );
        assert_eq!(
            convert(Base64Input {
                direction: Direction::Encode,
                text: "😀".into(),
                url_safe: true
            })
            .unwrap()
            .text,
            "8J-YgA"
        );
        assert_eq!(
            decode("data:text/plain;base64, Zm9v\nYg==", false).unwrap(),
            "foob"
        );
        assert_eq!(decode("8J-YgA=\n!", true).unwrap(), "😀");
        assert_eq!(decode("/w==", false).unwrap(), "�");
        assert_eq!(decode("Z\u{00a0}g==", false).unwrap(), "f");
        assert_eq!(decode("Z\u{feff}g==", false).unwrap(), "f");
        assert!(decode("Z\u{0085}g==", false).is_err());
        for value in ["Zh==", "Zg", "Z#g=="] {
            assert!(decode(value, false).is_err());
        }
    }

    #[test]
    fn uri_component_keeps_javascript_safe_punctuation_and_rejects_bad_utf8() {
        let source = "Hello world :) + 你好 / !()*~'";
        let encoded = "Hello%20world%20%3A)%20%2B%20%E4%BD%A0%E5%A5%BD%20%2F%20!()*~'";
        assert_eq!(encode_uri_component(source), encoded);
        assert_eq!(decode_uri_component(encoded).unwrap(), source);
        assert_eq!(decode_uri_component("a+b").unwrap(), "a+b");
        for invalid in ["%", "%Q0", "%E2%82", "%FF"] {
            assert!(decode_uri_component(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn url_preserves_the_original_field_and_parameter_behavior() {
        let parsed = url(UrlInput {
            url:
                "https://local%20user:p%40ss@[::1]:3000/a?tag=one&tag=two&space=a+b&empty=#section"
                    .into(),
        })
        .unwrap();
        assert_eq!(parsed.protocol, "https:");
        assert_eq!(parsed.hostname, "[::1]");
        assert_eq!(parsed.username, "local%20user");
        assert_eq!(parsed.password, "p%40ss");
        assert_eq!(parsed.port, "3000");
        assert_eq!(parsed.pathname, "/a");
        assert_eq!(parsed.search, "?tag=one&tag=two&space=a+b&empty=");
        assert_eq!(
            parsed
                .params
                .iter()
                .map(|row| (row.name.as_str(), row.value.as_str()))
                .collect::<Vec<_>>(),
            [("tag", "two"), ("space", "a b"), ("empty", "")]
        );
        assert!(
            url(UrlInput {
                url: "relative/file".into()
            })
            .is_err()
        );
        let numeric = url(UrlInput {
            url: "https://example.test/?z=x&10=a&2=b&z=y&02=leading".into(),
        })
        .unwrap();
        assert_eq!(
            numeric
                .params
                .iter()
                .map(|row| row.name.as_str())
                .collect::<Vec<_>>(),
            ["2", "10", "z", "02"]
        );
    }
}
