use aes::Aes256;
use base64::{Engine, engine::general_purpose::STANDARD};
use block_modes::{BlockMode, Cbc, block_padding::NoPadding};
use des::TdesEde3;
use flyenv_shared::{Error, Result};
use md5::{Digest, Md5};
use rabbit::Rabbit;
use rabbit::cipher::{BlockCipher, BlockDecrypt, BlockEncrypt, NewBlockCipher};
use serde::Deserialize;

use crate::converters::Conversion;

const OPENSSL_SALTED: &[u8; 8] = b"Salted__";
const SALT_LENGTH: usize = 8;

#[derive(Clone, Copy, Debug, Deserialize)]
enum Algorithm {
    #[serde(rename = "AES")]
    Aes,
    #[serde(rename = "TripleDES")]
    TripleDes,
    #[serde(rename = "Rabbit")]
    Rabbit,
    #[serde(rename = "RC4")]
    Rc4,
}

impl Algorithm {
    fn key_and_iv_lengths(self) -> (usize, usize) {
        match self {
            Self::Aes => (32, 16),
            Self::TripleDes => (24, 8),
            Self::Rabbit => (16, 8),
            Self::Rc4 => (32, 0),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct EncryptTextInput {
    algorithm: Algorithm,
    text: String,
    secret: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct DecryptTextInput {
    algorithm: Algorithm,
    text: String,
    secret: String,
}

pub(crate) fn encrypt(input: EncryptTextInput) -> Result<Conversion> {
    let mut salt = [0; SALT_LENGTH];
    getrandom::fill(&mut salt).map_err(|error| Error::new("random", error))?;
    Ok(Conversion {
        text: encrypt_with_salt(
            input.algorithm,
            input.text.as_bytes(),
            input.secret.as_bytes(),
            salt,
        )?,
    })
}

pub(crate) fn decrypt(input: DecryptTextInput) -> Result<Conversion> {
    let decoded = cryptojs_base64_decode(&input.text);
    let (salt, ciphertext) = if decoded.len() >= 16 && decoded.starts_with(OPENSSL_SALTED) {
        (Some(&decoded[8..16]), &decoded[16..])
    } else {
        (None, decoded.as_slice())
    };

    let mut generated_salt = [0; SALT_LENGTH];
    let salt = match salt {
        Some(salt) => salt,
        None => {
            if getrandom::fill(&mut generated_salt).is_err() {
                return Ok(Conversion {
                    text: String::new(),
                });
            }
            &generated_salt
        }
    };

    let text = decrypt_with_salt(input.algorithm, ciphertext, input.secret.as_bytes(), salt);
    Ok(Conversion {
        text: text.unwrap_or_default(),
    })
}

fn encrypt_with_salt(
    algorithm: Algorithm,
    plaintext: &[u8],
    password: &[u8],
    salt: [u8; SALT_LENGTH],
) -> Result<String> {
    let (key_length, iv_length) = algorithm.key_and_iv_lengths();
    let (key, iv) = derive_key_and_iv(password, &salt, key_length, iv_length);
    let ciphertext = match algorithm {
        Algorithm::Aes => encrypt_cbc::<Aes256>(&key, &iv, plaintext, 16)?,
        Algorithm::TripleDes => encrypt_cbc::<TdesEde3>(&key, &iv, plaintext, 8)?,
        Algorithm::Rabbit => apply_rabbit(&key, &iv, plaintext),
        Algorithm::Rc4 => apply_rc4(&key, plaintext)?,
    };

    let mut openssl_bytes = Vec::with_capacity(16 + ciphertext.len());
    openssl_bytes.extend_from_slice(OPENSSL_SALTED);
    openssl_bytes.extend_from_slice(&salt);
    openssl_bytes.extend_from_slice(&ciphertext);
    Ok(STANDARD.encode(openssl_bytes))
}

fn decrypt_with_salt(
    algorithm: Algorithm,
    ciphertext: &[u8],
    password: &[u8],
    salt: &[u8],
) -> Option<String> {
    let (key_length, iv_length) = algorithm.key_and_iv_lengths();
    let (key, iv) = derive_key_and_iv(password, salt, key_length, iv_length);
    let plaintext = match algorithm {
        Algorithm::Aes => decrypt_cbc::<Aes256>(&key, &iv, ciphertext, 16)?,
        Algorithm::TripleDes => decrypt_cbc::<TdesEde3>(&key, &iv, ciphertext, 8)?,
        Algorithm::Rabbit => apply_rabbit(&key, &iv, ciphertext),
        Algorithm::Rc4 => apply_rc4(&key, ciphertext).ok()?,
    };
    String::from_utf8(cryptojs_unpad(algorithm, plaintext, ciphertext.len())).ok()
}

fn derive_key_and_iv(
    password: &[u8],
    salt: &[u8],
    key_length: usize,
    iv_length: usize,
) -> (Vec<u8>, Vec<u8>) {
    let required = key_length + iv_length;
    let mut material = Vec::with_capacity(required);
    let mut previous = Vec::new();

    while material.len() < required {
        let mut digest = Md5::new();
        digest.update(&previous);
        digest.update(password);
        digest.update(salt);
        previous = digest.finalize().to_vec();
        material.extend_from_slice(&previous);
    }

    let key = material[..key_length].to_vec();
    let iv = material[key_length..required].to_vec();
    (key, iv)
}

fn encrypt_cbc<C>(key: &[u8], iv: &[u8], plaintext: &[u8], block_length: usize) -> Result<Vec<u8>>
where
    C: BlockCipher + BlockEncrypt + BlockDecrypt + NewBlockCipher,
{
    let padded_length = (plaintext.len() / block_length + 1) * block_length;
    let mut buffer = Vec::with_capacity(padded_length);
    buffer.extend_from_slice(plaintext);
    buffer.resize(padded_length, (padded_length - plaintext.len()) as u8);
    Ok(Cbc::<C, NoPadding>::new_from_slices(key, iv)
        .map_err(|_| Error::new("cipher", "Could not initialize encryption"))?
        .encrypt_vec(&buffer))
}

fn decrypt_cbc<C>(key: &[u8], iv: &[u8], ciphertext: &[u8], block_length: usize) -> Option<Vec<u8>>
where
    C: BlockCipher + BlockEncrypt + BlockDecrypt + NewBlockCipher,
{
    if ciphertext.is_empty() {
        return Some(Vec::new());
    }
    let padded_length = ciphertext.len().div_ceil(block_length) * block_length;
    let mut padded_ciphertext = vec![0; padded_length];
    padded_ciphertext[..ciphertext.len()].copy_from_slice(ciphertext);

    Cbc::<C, NoPadding>::new_from_slices(key, iv)
        .ok()?
        .decrypt_vec(&padded_ciphertext)
        .ok()
}

fn apply_rabbit(key: &[u8], iv: &[u8], input: &[u8]) -> Vec<u8> {
    let key: [u8; 16] = key.try_into().unwrap_or_default();
    let iv: [u8; 8] = iv.try_into().unwrap_or_default();
    let mut output = input.to_vec();
    Rabbit::setup(key, iv).encrypt_inplace(&mut output);
    output
}

fn apply_rc4(key: &[u8], input: &[u8]) -> Result<Vec<u8>> {
    if key.is_empty() || key.len() > 256 {
        return Err(Error::new("cipher", "Could not initialize encryption"));
    }
    let mut state: Vec<u8> = (0..=u8::MAX).collect();
    let mut j = 0_u8;
    for index in 0..state.len() {
        j = j
            .wrapping_add(state[index])
            .wrapping_add(key[index % key.len()]);
        state.swap(index, usize::from(j));
    }
    let mut output = input.to_vec();
    let (mut i, mut j) = (0_u8, 0_u8);
    for byte in &mut output {
        i = i.wrapping_add(1);
        j = j.wrapping_add(state[usize::from(i)]);
        state.swap(usize::from(i), usize::from(j));
        let key_stream_index = state[usize::from(i)].wrapping_add(state[usize::from(j)]);
        *byte ^= state[usize::from(key_stream_index)];
    }
    Ok(output)
}

fn cryptojs_unpad(algorithm: Algorithm, mut plaintext: Vec<u8>, input_length: usize) -> Vec<u8> {
    if matches!(algorithm, Algorithm::Rabbit | Algorithm::Rc4) {
        return plaintext;
    }
    if input_length > 0 {
        let padding_byte_index = ((input_length - 1) / 4) * 4 + 3;
        let padding_length = plaintext.get(padding_byte_index).copied().unwrap_or(0);
        plaintext.truncate(input_length.saturating_sub(usize::from(padding_length)));
    }
    plaintext
}

fn cryptojs_base64_decode(value: &str) -> Vec<u8> {
    let mut output = Vec::with_capacity(value.len() * 3 / 4);
    let mut accumulator = 0_u32;
    let mut bits = 0_u8;
    for character in value.encode_utf16() {
        if character == u16::from(b'=') {
            break;
        }
        accumulator = (accumulator << 6) | u32::from(base64_value(character));
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            output.push((accumulator >> bits) as u8);
            accumulator &= (1 << bits) - 1;
        }
    }
    output
}

fn base64_value(character: u16) -> u8 {
    match character {
        65..=90 => (character - 65) as u8,
        97..=122 => (character - 97 + 26) as u8,
        48..=57 => (character - 48 + 52) as u8,
        43 => 62,
        47 => 63,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASSWORD: &[u8] = b"my secret key";
    const SALT: [u8; SALT_LENGTH] = [0, 1, 2, 3, 4, 5, 6, 7];
    const PLAINTEXT: &[u8] = "  中文🙂\n\0x  ".as_bytes();

    #[test]
    fn matches_cryptojs_42_openssl_salted_vectors_for_all_algorithms() {
        let vectors = [
            (
                Algorithm::Aes,
                "U2FsdGVkX18AAQIDBAUGB1hAkyGPHKrABhmAbhYr4Im0hqDjfKl8vzUBpSd9Fip/",
            ),
            (
                Algorithm::TripleDes,
                "U2FsdGVkX18AAQIDBAUGB6W5nEn8u+9K4fLj9XiHb/+iZR/Y6pf27w==",
            ),
            (
                Algorithm::Rabbit,
                "U2FsdGVkX18AAQIDBAUGB1iZohjIDVI5ji7A+R3zQWOw",
            ),
            (
                Algorithm::Rc4,
                "U2FsdGVkX18AAQIDBAUGBzJxZQlDeSMRXgO020RcbeRi",
            ),
        ];

        for (algorithm, expected) in vectors {
            assert_eq!(
                encrypt_with_salt(algorithm, PLAINTEXT, PASSWORD, SALT).unwrap(),
                expected,
                "{algorithm:?} encryption"
            );
            let ciphertext = cryptojs_base64_decode(expected);
            assert_eq!(
                decrypt_with_salt(algorithm, &ciphertext[16..], PASSWORD, &ciphertext[8..16])
                    .as_deref(),
                std::str::from_utf8(PLAINTEXT).ok(),
                "{algorithm:?} decryption"
            );
        }
    }

    #[test]
    fn matches_cryptojs_empty_input_and_secret_behavior() {
        for algorithm in [
            Algorithm::Aes,
            Algorithm::TripleDes,
            Algorithm::Rabbit,
            Algorithm::Rc4,
        ] {
            let ciphertext = encrypt_with_salt(algorithm, b"", b"", SALT).unwrap();
            let bytes = cryptojs_base64_decode(&ciphertext);
            assert_eq!(
                decrypt_with_salt(algorithm, &bytes[16..], b"", &bytes[8..16]),
                Some(String::new())
            );
        }
    }

    #[test]
    fn preserves_cryptojs_permissive_utf8_decryption_results() {
        assert_eq!(cryptojs_base64_decode("A中=="), [0]);
        assert_eq!(cryptojs_base64_decode("ab🙂+/="), [0x69, 0xb0, 0x00, 0xfb]);
        let valid_rc4 = "U2FsdGVkX18AAQIDBAUGB1M=";
        let bytes = cryptojs_base64_decode(valid_rc4);
        assert_eq!(
            decrypt_with_salt(Algorithm::Rc4, &bytes[16..], PASSWORD, &bytes[8..16]).as_deref(),
            Some("A")
        );
        assert_eq!(
            decrypt_with_salt(Algorithm::Rc4, &bytes[16..], b"wrong", &bytes[8..16]).as_deref(),
            Some("W")
        );

        let malformed_padding = "U2FsdGVkX18AAQIDBAUGB/6rLViUj8hH12yp+HYl91I=";
        let bytes = cryptojs_base64_decode(malformed_padding);
        assert_eq!(
            decrypt_with_salt(Algorithm::Aes, &bytes[16..], PASSWORD, &bytes[8..16]).as_deref(),
            Some("AAAAAAAAAAAAAA")
        );

        let truncated_ciphertext = "U2FsdGVkX18AAQIDBAUGB5nbctOjMM/zj+fShBJJi2Vy2AhjBj5ThmCH/tOp5SF4P8L+RTTTK4k0Hr5XdhNC6sZS6dtznRNHItVaE/mfczIuwW3GB5SIFQ5Gxsyj4mg=";
        let bytes = cryptojs_base64_decode(truncated_ciphertext);
        assert_eq!(
            decrypt_with_salt(Algorithm::Aes, &bytes[16..], PASSWORD, &bytes[8..16]).as_deref(),
            Some("a".repeat(37).as_str())
        );

        let truncated_ciphertext = "U2FsdGVkX18AAQIDBAUGB5nbctOjMM/zj+fShBJJi2Vy2AhjBj5ThmCH/tOp5SF4P8L+RTTTK4k0Hr5XdhNC6sZS6dtznRNHItVaE/mfczIuwW3GB5SIFQ5Gxsyj4g==";
        let bytes = cryptojs_base64_decode(truncated_ciphertext);
        assert_eq!(
            decrypt_with_salt(Algorithm::Aes, &bytes[16..], PASSWORD, &bytes[8..16]).as_deref(),
            Some("a".repeat(48).as_str())
        );

        let truncated_ciphertext = "U2FsdGVkX18AAQIDBAUGB5nbctOjMM/zj+fShBJJi2Vy2AhjBj5ThmCH/tOp5SF4P8L+RTTTK4k0Hr5XdhNC6sZS6dtznRNHItVaE/mfczIuwW3GB5SIFQ5Gxsw=";
        let bytes = cryptojs_base64_decode(truncated_ciphertext);
        assert_eq!(
            decrypt_with_salt(Algorithm::Aes, &bytes[16..], PASSWORD, &bytes[8..16]).as_deref(),
            Some("")
        );
    }

    #[test]
    fn encrypt_with_salt_uses_openssl_formatter() {
        let first = encrypt_with_salt(Algorithm::Aes, b"text", PASSWORD, SALT).unwrap();
        let second =
            encrypt_with_salt(Algorithm::Aes, b"text", PASSWORD, [7; SALT_LENGTH]).unwrap();
        assert_ne!(first, second);
        assert!(first.starts_with("U2FsdGVkX18"));
    }
}
