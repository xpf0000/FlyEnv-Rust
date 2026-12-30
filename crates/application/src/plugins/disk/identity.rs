use super::Scope;
use flyenv_shared::Result;
use std::path::Path;
use zeroize::Zeroizing;

impl Scope {
    // Discovery and transaction checks must accept exactly the same identity.
    // An unreadable protected value must never be used as a plaintext secret.
    pub(in crate::plugins) fn existing_secret(&self) -> Result<Option<Zeroizing<String>>> {
        let path = Path::new(".plugin-install-secret");
        if !self.exists(path)? {
            return Ok(None);
        }
        let raw = Zeroizing::new(self.text(path, 16384)?);
        let text = raw.trim();
        if let Some(_encoded) = text.strip_prefix("enc:") {
            #[cfg(target_os = "macos")]
            if let super::desktop::Location::RunPath(Some(protection)) = &self.desktop {
                return Ok(protection.existing(_encoded));
            }
            return Ok(None);
        }
        Ok((!text.is_empty()).then(|| Zeroizing::new(text.to_owned())))
    }

    pub(in crate::plugins) fn verification_secret(&self) -> Result<Option<Zeroizing<String>>> {
        let identity = self.existing_secret()?;
        #[cfg(target_os = "macos")]
        if self.desktop_installation() && identity.is_none() {
            return Err(flyenv_shared::Error::new(
                "plugin_identity",
                "Plugin installation identity unavailable; existing records were preserved",
            ));
        }
        Ok(identity)
    }
}
