use base64::{Engine, alphabet::STANDARD, engine::GeneralPurpose, engine::general_purpose::NO_PAD};
use rsa::{Pkcs1v15Sign, RsaPublicKey, pkcs8::DecodePublicKey};
use std::sync::OnceLock;

const PUBLIC_KEY: &str = include_str!("legacy-public.pub");
static KEY: OnceLock<Option<RsaPublicKey>> = OnceLock::new();

pub(super) fn matches_offline_code(code: &str, machine_id: &str) -> bool {
    KEY.get_or_init(|| RsaPublicKey::from_public_key_pem(PUBLIC_KEY).ok())
        .as_ref()
        .is_some_and(|key| verify(key, code, machine_id))
}

fn verify(key: &RsaPublicKey, code: &str, machine_id: &str) -> bool {
    if code.len() > 4096 || machine_id.is_empty() {
        return false;
    }
    // Legacy Node Buffer accepts either alphabet, optional padding, and whitespace.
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
    encoding.decode(input).is_ok_and(|proof| {
        key.verify(
            Pkcs1v15Sign::new_unprefixed(),
            machine_id.as_bytes(),
            &proof,
        )
        .is_ok()
    })
}

#[cfg(test)]
pub(super) fn synthetic(code: &str, machine_id: &str) -> bool {
    let key = RsaPublicKey::from_public_key_pem(include_str!(
        "../../tests/fixtures/license/synthetic-public.pub"
    ))
    .unwrap();
    verify(&key, code, machine_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rsa::traits::PublicKeyParts;

    #[test]
    fn verifies_a_legacy_format_proof_for_only_its_own_machine_and_key() {
        let synthetic = RsaPublicKey::from_public_key_pem(include_str!(
            "../../tests/fixtures/license/synthetic-public.pub"
        ))
        .unwrap();
        let proof = include_str!("../../tests/fixtures/license/synthetic-code.txt").trim();
        assert!(verify(&synthetic, proof, "test-machine-only"));
        assert!(!verify(&synthetic, proof, "synthetic-other-machine"));
        assert!(!verify(&synthetic, "not signed", "test-machine-only"));
        assert!(!verify(&synthetic, proof, ""));
        let unpadded = proof
            .trim_end_matches('=')
            .replace('+', "-")
            .replace('/', "_");
        assert!(verify(&synthetic, &unpadded, "test-machine-only"));
        assert!(!matches_offline_code(proof, "test-machine-only"));
        assert_eq!(KEY.get().unwrap().as_ref().unwrap().n().bit_width(), 2048);
    }
}
