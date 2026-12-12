//! FlyEnv's static macOS Composer releases are signed standalone PHARs.
use super::{ComposerModule, discovery};
use base64::{Engine, engine::general_purpose::STANDARD};
use flyenv_core::download::{
    InstallContext, Progress, github_release,
    managed_zip::{self, Publisher, RECEIPT, SignedBinary},
    network, read_bounded,
};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider};
use flyenv_shared::{Error, Result};
use reqwest::{Client, Response};
use rsa::{
    RsaPublicKey,
    pkcs1v15::{Signature, VerifyingKey},
    pkcs8::DecodePublicKey,
    signature::hazmat::PrehashVerifier,
};
use sha2::{Digest, Sha384};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};

pub(super) type Packages = managed_zip::Packages<Composer>;
#[derive(Default)]
pub(super) struct Composer;

impl VersionProvider for ComposerModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.packages.catalog(&self.owner)
    }
    fn install(&self, version: &str) -> Result<Progress> {
        self.packages.install(&self.owner, version)
    }
    fn progress(&self) -> Result<Progress> {
        self.packages.transfer.snapshot()
    }
    fn cancel(&self) -> Result<Progress> {
        self.packages.transfer.cancel()
    }
    fn requires_delete_phrase(&self) -> bool {
        true
    }
    fn uninstall(&self, _version: &str) -> Result<()> {
        Err(Error::new(
            "ownership",
            "Confirm the current Composer installation",
        ))
    }
    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let identity =
            identity.ok_or_else(|| Error::new("ownership", "Refresh Composer before removal"))?;
        self.packages.remove(
            &self.owner,
            &self.operation,
            version,
            Some(identity),
            |_, _| Ok(()),
        )
    }
}

fn signature_error(cause: impl ToString) -> Error {
    Error::new("checksum", cause)
}

fn signature(encoded: &str) -> Result<Signature> {
    let bytes = STANDARD.decode(encoded).map_err(signature_error)?;
    if bytes.len() != 512 {
        return Err(signature_error("Invalid Composer release signature length"));
    }
    Signature::try_from(bytes.as_slice()).map_err(signature_error)
}

fn verify_phar(file: &Path, signature: &Signature, check: impl Fn() -> Result<()>) -> Result<bool> {
    // Public key for tags from https://composer.github.io/releases.pub,
    // also embedded in the official installer. Never trust a downloaded key.
    let der = STANDARD
        .decode(include_str!("releases/tags.der.b64").trim())
        .map_err(signature_error)?;
    let key = RsaPublicKey::from_public_key_der(&der).map_err(signature_error)?;
    let mut bytes = fs::File::open(file)?;
    let mut digest = Sha384::new();
    let mut buffer = [0u8; 65536];
    loop {
        check()?;
        let count = bytes.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        digest.update(&buffer[..count]);
    }
    Ok(VerifyingKey::<Sha384>::new(key)
        .verify_prehash(&digest.finalize(), signature)
        .is_ok())
}

async fn request(http: &Client, url: &str) -> Result<Response> {
    let response = http
        .get(url)
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(network)?
        .error_for_status()
        .map_err(network)?;
    if response.url().as_str() != url {
        return Err(Error::new("source", "Unexpected Composer redirect"));
    }
    Ok(response)
}

impl Publisher for Composer {
    const BIN: &'static str = "composer";
    const SIGNED_BINARY: Option<SignedBinary> = Some(SignedBinary {
        extension: "phar",
        verify: |ctx, file, version, proof| {
            // A malformed cached signature is a miss. Fetch the official one
            // before deciding whether to replace the cached command.
            let Ok(signature) = signature(proof) else {
                return Ok(false);
            };
            if !verify_phar(file, &signature, || ctx.ensure_active())? {
                return Ok(false);
            }
            // A valid signature for a different version is not a cache hit.
            let actual = discovery::read_version(file, || {
                ctx.ensure_active().map_err(std::io::Error::other)
            });
            ctx.ensure_active()?;
            Ok(actual? == version)
        },
    });
    const METADATA_SOURCE: &'static str = "Composer RSA/SHA-384";
    type Asset = String;
    fn url(version: &str) -> String {
        format!("https://getcomposer.org/download/{version}/composer.phar")
    }
    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        github_release::catalog_for(cache, Self::BIN, Self::url)
    }
    async fn verified_asset(&self, http: &Client, version: &str) -> Result<(String, String)> {
        let url = Self::url(version);
        let response = request(http, &format!("{url}.sig")).await?;
        let bytes = read_bounded(
            response,
            4096,
            signature_error("Oversized Composer signature"),
        )
        .await?;
        let data: serde_json::Value = serde_json::from_slice(&bytes).map_err(signature_error)?;
        let proof = data["sha384"]
            .as_str()
            .ok_or_else(|| signature_error("Missing SHA-384 signature"))?;
        signature(proof)?;
        Ok((url, proof.to_owned()))
    }
    async fn asset(client: &Client, url: String) -> Result<Response> {
        request(client, &url).await
    }
    fn root(tree: &Path, _version: &str) -> PathBuf {
        tree.to_owned()
    }
    fn verify(ctx: &InstallContext, root: &Path, _version: &str) -> Result<()> {
        use std::os::unix::fs::MetadataExt;
        ctx.ensure_active()?;
        // The detached signature and PHAR version were checked before chmod.
        let meta = root.join(Self::BIN).symlink_metadata()?;
        if !meta.is_file() || meta.mode() & 0o7777 != 0o700 {
            return Err(Error::new(
                "ownership",
                "Expected a private Composer command",
            ));
        }
        Ok(())
    }
    fn check_removal(root: &Path) -> Result<()> {
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            if !matches!(entry.file_name().to_str(), Some(Self::BIN | RECEIPT))
                || !entry.file_type()?.is_file()
            {
                return Err(Error::new(
                    "ownership",
                    format!(
                        "Preserve the unrecognized file at {}",
                        entry.path().display()
                    ),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
