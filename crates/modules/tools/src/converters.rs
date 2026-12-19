use base64::{
    Engine,
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE_NO_PAD},
};
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use sha2::Digest;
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct HashTextInput {
    pub text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HashDigest {
    pub algorithm: String,
    pub binary: String,
    pub hex: String,
    pub base64: String,
    pub base64url: String,
}

pub(crate) fn hash_text(input: HashTextInput) -> Result<Vec<HashDigest>> {
    use md5::Md5;
    use ripemd::Ripemd160;
    use sha1::Sha1;
    use sha2::{Sha224, Sha256, Sha384, Sha512};
    use sha3::Keccak512;

    let bytes = input.text.as_bytes();
    Ok(vec![
        digest("MD5", &Md5::digest(bytes)),
        digest("SHA1", &Sha1::digest(bytes)),
        digest("SHA256", &Sha256::digest(bytes)),
        digest("SHA224", &Sha224::digest(bytes)),
        digest("SHA512", &Sha512::digest(bytes)),
        digest("SHA384", &Sha384::digest(bytes)),
        digest("SHA3", &Keccak512::digest(bytes)),
        digest("RIPEMD160", &Ripemd160::digest(bytes)),
    ])
}

fn digest(algorithm: &str, bytes: &[u8]) -> HashDigest {
    use base64::Engine;
    use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};

    HashDigest {
        algorithm: algorithm.into(),
        binary: bytes.iter().map(|byte| format!("{byte:08b}")).collect(),
        hex: bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
        base64: STANDARD.encode(bytes),
        base64url: URL_SAFE_NO_PAD.encode(bytes),
    }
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
    fn hash_text_matches_original_algorithms_and_encodings() {
        let rows = hash_text(HashTextInput { text: "abc".into() }).unwrap();
        assert_eq!(
            rows.iter()
                .map(|row| row.algorithm.as_str())
                .collect::<Vec<_>>(),
            [
                "MD5",
                "SHA1",
                "SHA256",
                "SHA224",
                "SHA512",
                "SHA384",
                "SHA3",
                "RIPEMD160"
            ]
        );
        assert_eq!(rows[0].hex, "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(rows[1].hex, "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(
            rows[2].hex,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            rows[3].hex,
            "23097d223405d8228642a477bda255b32aadbce4bda0b3f7e36c9da7"
        );
        assert_eq!(
            rows[4].hex,
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
        );
        assert_eq!(
            rows[5].hex,
            "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7"
        );
        assert_eq!(
            rows[6].hex,
            "18587dc2ea106b9a1563e32b3312421ca164c7f1f07bc922a9c83d77cea3a1e5d0c69910739025372dc14ac9642629379540c17e2a65b19d77aa511a9d00bb96"
        );
        assert_eq!(rows[7].hex, "8eb208f7e05d987a9b044a8e98c6b087f15a0bfc");
        for row in rows {
            assert_eq!(row.binary.len(), row.hex.len() * 4);
            assert_eq!(
                row.base64,
                base64::engine::general_purpose::STANDARD.encode(
                    base64::engine::general_purpose::URL_SAFE_NO_PAD
                        .decode(&row.base64url)
                        .unwrap()
                )
            );
            assert!(!row.base64url.contains('='));
        }
    }

    #[test]
    fn hash_text_matches_empty_and_utf8_crlf_vectors() {
        let cases = [
            (
                "",
                [
                    "d41d8cd98f00b204e9800998ecf8427e",
                    "da39a3ee5e6b4b0d3255bfef95601890afd80709",
                    "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
                    "d14a028c2a3a2bc9476102bb288234c415a2b01f828ea62ac5b3e42f",
                    "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e",
                    "38b060a751ac96384cd9327eb1b1e36a21fdb71114be07434c0cc7bf63f6e1da274edebfe76f65fbd51ad2f14898b95b",
                    "0eab42de4c3ceb9235fc91acffe746b29c29a8c366b7c60e4e67c466f36a4304c00fa9caf9d87976ba469bcbe06713b435f091ef2769fb160cdab33d3670680e",
                    "9c1185a5c5e9fc54612808977ee8f548b2258d31",
                ],
            ),
            (
                "你好abc\r\n",
                [
                    "a9ebfedcf4d417ebbf6220ae3709971b",
                    "5b79921febf79dbb0947d6cf2d8b9417a6461400",
                    "f72c89ab6d7ee4cce417bd7c30108ddea157e93eed2e5e40e4983aafa76fd865",
                    "2aa48b9a702926adeb8b0f5051764165d0374d472ffc0a23ff4e0b1e",
                    "faaf64d9cdf2578ff92f66379fb5356217afe674fb65acf71ba1d1363c86bc3d815dea5a8893b8b24e71a199d80e31d1d0eea59217f366441875623c46f94b48",
                    "be8d4d89c5981ed82accd4e9fddb74051a842d6495e305c8b08eb8b1c0bfd245bd594b74f1192b5d0277bd4008d6bc04",
                    "fa7269a69c064cb1609837c0846b0ab0a453d0b794fc222431108ab80822364a6bb6b708773942e60a979fbb65e9960b7372dea988aa15015eb45775f3c2ba2d",
                    "4f1da91c346427f05e7a53c2f8993df1319e3d52",
                ],
            ),
        ];

        for (text, expected_hex) in cases {
            let rows = hash_text(HashTextInput { text: text.into() }).unwrap();
            for (row, expected) in rows.iter().zip(expected_hex) {
                assert_eq!(row.hex, expected, "{}", row.algorithm);
                let bytes: Vec<u8> = expected
                    .as_bytes()
                    .chunks_exact(2)
                    .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
                    .collect();
                let binary = bytes
                    .iter()
                    .map(|byte| format!("{byte:08b}"))
                    .collect::<String>();
                assert_eq!(row.binary, binary, "{} binary", row.algorithm);
                assert_eq!(
                    row.base64,
                    STANDARD.encode(&bytes),
                    "{} base64",
                    row.algorithm
                );
                assert_eq!(
                    row.base64url,
                    URL_SAFE_NO_PAD.encode(&bytes),
                    "{} base64url",
                    row.algorithm
                );
            }
        }
    }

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
