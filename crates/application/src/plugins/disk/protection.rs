//! Read only the existing FlyEnv plugin installation UUID. The macOS account
//! must authorize the same Keychain item used by Electron's safeStorage.
//! No key creation, Keychain updates, plaintext fallback or bridge API.
use aes::Aes128;
use base64::{Engine, engine::general_purpose::STANDARD};
use block_modes::{BlockMode, Cbc, block_padding::Pkcs7};
use ring::pbkdf2;
use security_framework::passwords::{PasswordOptions, generic_password};
use std::{num::NonZeroU32, sync::Mutex};
use zeroize::Zeroizing;

struct Opened {
    envelope: String,
    identity: Option<Zeroizing<String>>,
}

pub(super) struct Protector {
    read: fn() -> Option<Zeroizing<Vec<u8>>>,
    opened: Mutex<Option<Opened>>,
}

impl Protector {
    #[cfg(test)]
    pub(super) fn fixture() -> Self {
        Self {
            read: || Some(Zeroizing::new(b"FlyEnv-test-account".to_vec())),
            opened: Mutex::default(),
        }
    }

    pub(super) fn account() -> Self {
        Self {
            read: || {
                let query = PasswordOptions::new_generic_password("FlyEnv Safe Storage", "FlyEnv");
                generic_password(query).ok().map(Zeroizing::new)
            },
            opened: Mutex::default(),
        }
    }

    // Each scan still reads and checks the file via its original directory
    // descriptor. Do not re-prompt for a denied item on every sidebar poll.
    pub(super) fn existing(&self, encoded: &str) -> Option<Zeroizing<String>> {
        let mut last = self.opened.lock().ok()?;
        if let Some(old) = last.as_ref().filter(|v| v.envelope == encoded) {
            return old.identity.clone();
        }
        let identity = self.open_uuid(encoded);
        *last = Some(Opened {
            envelope: encoded.to_owned(),
            identity: identity.clone(),
        });
        identity
    }

    fn open_uuid(&self, encoded: &str) -> Option<Zeroizing<String>> {
        // PluginManager.getInstallSecret stores randomUUID() through the
        // Electron 39 macOS OSCrypt v10 format. Reject other envelopes before
        // even consulting the account. These parameters are format constants.
        let mut buf = Zeroizing::new(STANDARD.decode(encoded).ok()?);
        if buf.len() != 3 + 48 || !buf.starts_with(b"v10") {
            return None;
        }
        let password = (self.read)()?;
        if password.is_empty() {
            return None;
        }
        let mut key = Zeroizing::new([0u8; 16]);
        pbkdf2::derive(
            pbkdf2::PBKDF2_HMAC_SHA1,
            NonZeroU32::new(1003)?,
            b"saltysalt",
            &password,
            key.as_mut(),
        );
        drop(password);
        let cipher = Cbc::<Aes128, Pkcs7>::new_from_slices(key.as_ref(), &[b' '; 16]).ok()?;
        let plain = cipher.decrypt(&mut buf[3..]).ok()?;
        let value = std::str::from_utf8(plain).ok()?;
        if value.len() != 36 || uuid::Uuid::try_parse(value).is_err() {
            return None;
        }
        Some(Zeroizing::new(value.to_owned()))
    }
}

// Static test material from node:crypto using only the synthetic test account.
#[cfg(test)]
pub(super) const UUID: &str = "c6886319-e478-4451-9fc9-87ea1edcd1c6";
#[cfg(test)]
pub(super) const ENVELOPE: &str =
    "djEwTOM1wWNAsPRjKl2/HJUz6RQpac2OIHhpLChB3N8PNuFhkoT5RhlJzITAGVeu3x5Q";

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn only_the_original_account_can_verify_the_saved_installation() {
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        let account = Protector {
            read: || {
                CALLS.fetch_add(1, Ordering::Relaxed);
                Some(Zeroizing::new(b"FlyEnv-test-account".to_vec()))
            },
            opened: Mutex::default(),
        };
        assert!(account.existing("not-an-envelope").is_none());
        assert!(account.existing(&STANDARD.encode([0; 51])).is_none());
        assert_eq!(CALLS.load(Ordering::Relaxed), 0);
        std::thread::scope(|s| {
            for _ in 0..6 {
                s.spawn(|| {
                    assert!(account.existing(ENVELOPE).is_some_and(|v| *v == UUID));
                });
            }
        });
        assert_eq!(CALLS.load(Ordering::Relaxed), 1);
        let other = Protector {
            read: || Some(Zeroizing::new(b"Other-test-account".to_vec())),
            opened: Mutex::default(),
        };
        assert!(other.existing(ENVELOPE).is_none());
        assert!(account.existing("missing").is_none());
        assert!(account.existing(ENVELOPE).is_some_and(|v| *v == UUID));
        assert_eq!(CALLS.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn authorization_denial_is_cached_for_the_unchanged_envelope() {
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        let denied = Protector {
            read: || {
                CALLS.fetch_add(1, Ordering::Relaxed);
                None
            },
            opened: Mutex::default(),
        };
        for _ in 0..4 {
            assert!(denied.existing(ENVELOPE).is_none());
        }
        assert_eq!(CALLS.load(Ordering::Relaxed), 1);
    }
}
