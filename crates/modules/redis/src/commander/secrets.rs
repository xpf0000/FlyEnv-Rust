use super::package::store;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use flyenv_shared::{Error, Result};
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(super) struct Credentials {
    pub login: String,
    pub password: String,
    pub sso_secret: String,
}

fn random<const N: usize>() -> Result<String> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes)
        .map_err(|_| Error::new("random", "System randomness unavailable"))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

impl Credentials {
    pub fn read(root: &Path) -> Result<Option<Self>> {
        let path = root.join("redis-commander.credentials.json");
        if path.try_exists()? || path.is_symlink() {
            flyenv_core::files::checked_private_file(&path, root)?;
            if path.metadata()?.len() < 16384
                && let Ok(value) = serde_json::from_slice::<Self>(&fs::read(&path)?)
                && value.login == "flyenv"
                && value.password.len() >= 32
                && value.sso_secret.len() >= 32
                && [&value.password, &value.sso_secret].iter().all(|v| {
                    v.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
                })
            {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
                }
                return Ok(Some(value));
            }
        }
        Ok(None)
    }
    pub fn load(root: &Path) -> Result<Self> {
        if let Some(value) = Self::read(root)? {
            return Ok(value);
        }
        let path = root.join("redis-commander.credentials.json");
        let value = Self {
            login: "flyenv".into(),
            password: random::<32>()?,
            sso_secret: random::<32>()?,
        };
        store(
            &path,
            &serde_json::to_vec(&value)
                .map_err(|_| Error::new("credentials", "Cannot save private credentials"))?,
        )?;
        Ok(value)
    }

    pub fn url(&self, port: u16) -> Result<String> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| Error::new("clock", "Clock is before epoch"))?
            .as_secs();
        let payload =
            serde_json::json!({"iss":"FlyEnv","iat":now,"exp":now+60,"jti":random::<16>()?});
        let header = URL_SAFE_NO_PAD.encode(br#"{"alg":"HS256","typ":"JWT"}"#);
        let data = format!("{header}.{}", URL_SAFE_NO_PAD.encode(payload.to_string()));
        let mut mac = Hmac::<sha2::Sha256>::new_from_slice(self.sso_secret.as_bytes())
            .map_err(|_| Error::new("credentials", "Cannot sign Redis Commander URL"))?;
        mac.update(data.as_bytes());
        Ok(format!(
            "http://127.0.0.1:{port}/sso?access_token={data}.{}",
            URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes())
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sso_is_unique_signed_and_valid_for_sixty_seconds() {
        let root = tempfile::tempdir().unwrap();
        let credentials = Credentials::load(root.path()).unwrap();
        let a = credentials.url(8081).unwrap();
        let b = credentials.url(8081).unwrap();
        assert!(a != b);
        let raw = a
            .strip_prefix("http://127.0.0.1:8081/sso?access_token=")
            .unwrap();
        let (message, signature) = raw.rsplit_once('.').unwrap();
        let (header, payload) = message.split_once('.').unwrap();
        let header: serde_json::Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(header).unwrap()).unwrap();
        let payload: serde_json::Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(payload).unwrap()).unwrap();
        assert_eq!(header["alg"], "HS256");
        assert_eq!(payload["iss"], "FlyEnv");
        assert_eq!(
            payload["exp"].as_u64().unwrap() - payload["iat"].as_u64().unwrap(),
            60
        );
        assert_eq!(
            URL_SAFE_NO_PAD
                .decode(payload["jti"].as_str().unwrap())
                .unwrap()
                .len(),
            16
        );
        let mut mac =
            Hmac::<sha2::Sha256>::new_from_slice(credentials.sso_secret.as_bytes()).unwrap();
        mac.update(message.as_bytes());
        mac.verify_slice(&URL_SAFE_NO_PAD.decode(signature).unwrap())
            .unwrap();
    }
}
