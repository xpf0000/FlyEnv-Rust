//! Decode the fixed original Site registry without loading the old Electron owner.
use base64::{Engine, engine::general_purpose::STANDARD};
use flyenv_hosts::LegacySiteBackup;
use flyenv_shared::{Error, Result};
use rsa::{RsaPublicKey, pkcs8::DecodePublicKey, traits::PublicKeyParts};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{path::Path, sync::OnceLock};

const PUBLIC_KEY: &str = include_str!("legacy-site-public.pub");
const MAX_JSON: usize = 5 * 1024 * 1024;
// Original NodeRSA splits private-encryption input at 86 bytes for this 1024-bit key.
const MAX_ENCODED: usize = (MAX_JSON.div_ceil(86) * 128).div_ceil(3) * 4;
static KEY: OnceLock<Option<RsaPublicKey>> = OnceLock::new();

fn invalid() -> Error {
    Error::new(
        "legacySites",
        "Choose a valid original host.json or hosts-custom.json copy",
    )
}

fn over_limit() -> Error {
    Error::new(
        "legacySitesLimit",
        "The site backup exceeds the 5 MiB JSON limit",
    )
}

fn rows(source: &str) -> Result<Vec<Value>> {
    let text = source.trim();
    if text.is_empty() || matches!(text.as_bytes()[0], b'[' | b'{') {
        if source.len() > MAX_JSON {
            return Err(over_limit());
        }
        return if text.is_empty() {
            Ok(Vec::new())
        } else {
            serde_json::from_str(text).map_err(|_| invalid())
        };
    }
    if text.len() > MAX_ENCODED {
        return Err(over_limit());
    }
    let encoded = STANDARD.decode(text).map_err(|_| invalid())?;
    let key = KEY
        .get_or_init(|| RsaPublicKey::from_public_key_pem(PUBLIC_KEY).ok())
        .as_ref()
        .ok_or_else(invalid)?;
    if encoded.is_empty() || encoded.len() % key.size() != 0 {
        return Err(invalid());
    }
    let mut data = Vec::new();
    for block in encoded.chunks_exact(key.size()) {
        let bytes = crate::legacy_rsa::recover_block(key, block).ok_or_else(invalid)?;
        if data.len() + bytes.len() > MAX_JSON {
            return Err(over_limit());
        }
        data.extend(bytes);
    }
    serde_json::from_slice(&data).map_err(|_| invalid())
}

pub(crate) fn read(root: &Path, path: &Path) -> Result<LegacySiteBackup> {
    let source = crate::settings::legacy::read_copy(root, path)?;
    Ok(LegacySiteBackup {
        digest: format!("{:x}", Sha256::digest(source.as_bytes())),
        rows: rows(&source)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    #[ignore = "run through tests/parity/legacy-sites/run.py with original fixtures"]
    fn decodes_backups_written_by_the_fixed_original_host_registry() {
        let encrypted = PathBuf::from(
            std::env::var_os("FLYENV_LEGACY_SITE_ENCRYPTED").expect("encrypted fixture path"),
        );
        let plaintext = PathBuf::from(
            std::env::var_os("FLYENV_LEGACY_SITE_PLAINTEXT").expect("plaintext fixture path"),
        );

        for path in [encrypted, plaintext] {
            let root = tempfile::tempdir().unwrap();
            let before = std::fs::read(&path).unwrap();
            let backup = read(root.path(), &path).unwrap();
            assert_eq!(backup.rows.len(), 2);
            assert_eq!(backup.rows[0]["id"], 1731234567890u64);
            assert_eq!(backup.rows[1]["id"], "park-fixture-0001");
            assert!(
                backup.rows[1]["ssl"]["cert"]
                    .as_str()
                    .unwrap()
                    .ends_with("missing.pem")
            );
            assert_eq!(backup.rows[0]["name"], "localhost");

            let app = crate::AppContext::open(root.path().into()).unwrap();
            let call = |operation: &str, args: Value| -> Value {
                serde_json::from_str(
                    &app.request(&format!("hosts.ext.{operation}"), &args.to_string())
                        .unwrap(),
                )
                .unwrap()
            };
            let source = serde_json::json!({"path":path});
            let destination = root.path().join("hosts/host.json");
            let preview = call("previewLegacySites", source.clone());
            assert_eq!(preview["count"], 2);
            assert!(!destination.exists());
            let cancelled = call(
                "cancelLegacySites",
                serde_json::json!({"token":preview["token"]}),
            );
            assert_eq!(cancelled, true);
            assert!(!destination.exists());
            let preview = call("previewLegacySites", source.clone());
            let imported = call(
                "applyLegacySites",
                serde_json::json!({"token":preview["token"]}),
            );
            assert_eq!(imported["items"][0]["id"], "1731234567890");
            assert_eq!(imported["items"][1]["id"], "park-fixture-0001");
            assert_eq!(imported["items"][0]["legacyReview"], true);
            assert_eq!(imported["items"][1]["legacyReview"], true);
            assert_eq!(call("previewLegacySites", source)["count"], 0);
            let stored: Value =
                serde_json::from_slice(&std::fs::read(destination).unwrap()).unwrap();
            assert_eq!(stored[0]["mark"], "站点备份");
            assert_eq!(stored[0]["cronJobs"], backup.rows[0]["cronJobs"]);
            assert_eq!(std::fs::read(path).unwrap(), before);
        }
    }
}
