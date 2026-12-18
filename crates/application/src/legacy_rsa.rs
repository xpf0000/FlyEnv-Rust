use rsa::{BoxedUint, RsaPublicKey, hazmat::rsa_encrypt, traits::PublicKeyParts};

/// Recover one original FlyEnv PKCS#1 v1.5 type-1 block using the public key.
pub(crate) fn recover_block(key: &RsaPublicKey, proof: &[u8]) -> Option<Vec<u8>> {
    if proof.len() != key.size() {
        return None;
    }
    let modulus = key.n().as_ref();
    let signature = BoxedUint::from_be_slice(proof, modulus.bits_precision()).ok()?;
    if signature >= modulus {
        return None;
    }
    let decoded = rsa_encrypt(key, &signature).ok()?.to_be_bytes();
    let padded = decoded.get(decoded.len().checked_sub(key.size())?..)?;
    let body = padded.strip_prefix(&[0, 1])?;
    let padding = body.iter().take_while(|byte| **byte == 0xff).count();
    if padding < 8 {
        return None;
    }
    let payload = body.get(padding..)?.strip_prefix(&[0])?;
    (!payload.is_empty()).then(|| payload.to_vec())
}
