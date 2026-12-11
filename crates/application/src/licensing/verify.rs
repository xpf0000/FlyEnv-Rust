use base64::{Engine, alphabet::STANDARD, engine::GeneralPurpose, engine::general_purpose::NO_PAD};
use rsa::{
    BoxedUint, RsaPublicKey, hazmat::rsa_encrypt, pkcs8::DecodePublicKey, traits::PublicKeyParts,
};
use std::sync::OnceLock;

const PUBLIC_KEY: &str = include_str!("legacy-public.pub");
static KEY: OnceLock<Option<RsaPublicKey>> = OnceLock::new();

pub(super) fn recover_offline_identity(code: &str) -> Option<String> {
    let key = KEY
        .get_or_init(|| RsaPublicKey::from_public_key_pem(PUBLIC_KEY).ok())
        .as_ref()?;
    recover(key, code)
}

fn recover(key: &RsaPublicKey, code: &str) -> Option<String> {
    if code.len() > 4096 {
        return None;
    }
    // Match the original Node Buffer alphabets, padding behavior and ignored bytes.
    let mut input = Vec::with_capacity(code.len());
    for byte in code.bytes().take_while(|byte| *byte != b'=') {
        match byte {
            b'-' => input.push(b'+'),
            b'_' => input.push(b'/'),
            b'+' | b'/' => input.push(byte),
            byte if byte.is_ascii_alphanumeric() => input.push(byte),
            _ => (),
        }
    }
    let encoding = GeneralPurpose::new(&STANDARD, NO_PAD.with_decode_allow_trailing_bits(true));
    let proof = encoding.decode(input).ok()?;
    if proof.len() != key.size() {
        return None;
    }
    let modulus = key.n().as_ref();
    let proof = BoxedUint::from_be_slice(&proof, modulus.bits_precision()).ok()?;
    if proof >= modulus {
        return None;
    }

    // The original issuer signs a raw identifier using PKCS#1 v1.5 type 1.
    // Recover it with the public key and require 00 01, >=8 FF bytes, 00 and nonempty UTF-8.
    let decoded = rsa_encrypt(key, &proof).ok()?.to_be_bytes();
    let padded = decoded.get(decoded.len().checked_sub(key.size())?..)?;
    let body = padded.strip_prefix(&[0, 1])?;
    let padding = body.iter().take_while(|byte| **byte == 0xff).count();
    if padding < 8 {
        return None;
    }
    let identity = body.get(padding..)?.strip_prefix(&[0])?;
    if identity.is_empty() {
        return None;
    }
    String::from_utf8(identity.to_vec()).ok()
}

#[cfg(test)]
pub(super) fn synthetic(code: &str) -> Option<String> {
    let key = RsaPublicKey::from_public_key_pem(include_str!(
        "../../tests/fixtures/license/synthetic-public.pub"
    ))
    .unwrap();
    recover(&key, code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::STANDARD as ENCODER;

    #[test]
    fn recovers_only_a_legacy_type_one_proof_from_the_correct_issuer() {
        let proof = include_str!("../../tests/fixtures/license/synthetic-code.txt").trim();
        assert_eq!(synthetic(proof).as_deref(), Some("test-machine-only"));
        assert_eq!(synthetic("not signed"), None);
        assert_eq!(synthetic(&ENCODER.encode([0; 256])), None);
        assert_eq!(synthetic(&ENCODER.encode([0xff; 256])), None);
        let unpadded = proof
            .trim_end_matches('=')
            .replace('+', "-")
            .replace('/', "_");
        assert_eq!(synthetic(&unpadded).as_deref(), Some("test-machine-only"));
        assert_eq!(recover_offline_identity(proof), None);
        assert_eq!(KEY.get().unwrap().as_ref().unwrap().n().bit_width(), 2048);
    }
}
