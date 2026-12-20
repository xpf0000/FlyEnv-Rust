//! JSON order and number formatting belong to the JS editor. Keep the exact
//! decoded text for verification, including whitespace in external tokens.
use super::converters::Conversion;
use base64::{
    Engine,
    engine::{GeneralPurpose, GeneralPurposeConfig, general_purpose::URL_SAFE_NO_PAD},
};
use flyenv_shared::{Error, Result};
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Sha384, Sha512};

#[derive(Deserialize)]
pub(crate) enum Algorithm {
    #[serde(rename = "none")]
    None,
    HS256,
    HS384,
    HS512,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Input {
    algorithm: Algorithm,
    secret: String,
    header: String,
    payload: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Parts {
    header: String,
    payload: String,
}

pub(crate) fn sign(input: Input) -> Result<Conversion> {
    let body = format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(input.header),
        URL_SAFE_NO_PAD.encode(input.payload)
    );
    let key = input.secret.as_bytes();
    let signature = match input.algorithm {
        Algorithm::None => String::new(),
        Algorithm::HS256 => digest::<Hmac<Sha256>>(key, &body)?,
        Algorithm::HS384 => digest::<Hmac<Sha384>>(key, &body)?,
        Algorithm::HS512 => digest::<Hmac<Sha512>>(key, &body)?,
    };
    Ok(Conversion {
        text: format!("{body}.{signature}"),
    })
}

fn digest<M: Mac + KeyInit>(key: &[u8], body: &str) -> Result<String> {
    let mut mac = M::new_from_slice(key).map_err(|_| Error::new("jwt", "Invalid HMAC key"))?;
    mac.update(body.as_bytes());
    Ok(URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes()))
}

pub(crate) fn read(parts: Parts) -> Result<Parts> {
    Ok(Parts {
        header: decode(parts.header)?,
        payload: decode(parts.payload)?,
    })
}

fn decode(mut part: String) -> Result<String> {
    // Vue normalizes URL characters and pads before atob strips whitespace.
    let padding = (4 - part.len() % 4) % 4;
    part.extend(std::iter::repeat_n('=', padding));
    part.retain(|c| !c.is_ascii_whitespace());
    // atob also accepts unpadded input after whitespace removal. Partial
    // padding, however, must still fail.
    if !part.ends_with('=') {
        part.extend(std::iter::repeat_n('=', (4 - part.len() % 4) % 4));
    }
    let engine = GeneralPurpose::new(
        &base64::alphabet::STANDARD,
        GeneralPurposeConfig::new().with_decode_allow_trailing_bits(true),
    );
    let bytes = engine
        .decode(part.replace('-', "+").replace('_', "/"))
        .map_err(|_| Error::new("jwt", "Invalid base64 string"))?;
    Ok(
        String::from_utf8_lossy(bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes))
            .into_owned(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jwt_read_matches_text_decoder() {
        for data in ["e30", "e30 ", "e30=", "e31", "77u/e30="] {
            assert_eq!(decode(data.into()).unwrap(), "{}");
        }
        assert_eq!(decode("_w".into()).unwrap(), "�");
        assert!(decode("YQ= ".into()).is_err());
        assert!(decode("%".into()).is_err());
        assert!(decode("a".into()).is_err());
    }

    #[test]
    fn jwt_rejects_unlisted_algorithms() {
        let data = r#"{"algorithm":"RS256","header":"{}","payload":"{}","secret":""}"#;
        assert!(serde_json::from_str::<Input>(data).is_err());
    }
}
