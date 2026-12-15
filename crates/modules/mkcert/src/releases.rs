use flyenv_core::{
    download::{InstallContext, github_release, managed_zip::Publisher, network},
    files::checked_private_file,
};
use flyenv_shared::{Error, Result, archive::Format};
use reqwest::{Client, Response};
use std::{
    fs::{self, File},
    io::Read,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

#[derive(Default)]
pub(super) struct MkCert(github_release::Pins);

const ARM: bool = cfg!(target_arch = "aarch64");
const SOURCE: github_release::Source = github_release::Source {
    app: "mkcert",
    repository: "FiloSottile/mkcert",
    tag_prefix: "v",
    filename: |version| {
        let arch = if ARM { "arm64" } else { "amd64" };
        format!("mkcert-v{version}-darwin-{arch}")
    },
};

// Computed from the six original OneEnv macOS assets downloaded from
// FiloSottile/mkcert. The mirror independently lists the same v1.4.4
// digests. These pins are local integrity baselines, not signatures.
fn pinned(asset: &str) -> Option<&'static str> {
    match asset {
        "mkcert-v1.4.4-darwin-arm64" => {
            Some("c8af0df44bce04359794dad8ea28d750437411d632748049d08644ffb66a60c6")
        }
        "mkcert-v1.4.4-darwin-amd64" => {
            Some("a32dfab51f1845d51e810db8e47dcf0e6b51ae3422426514bf5a2b8302e97d4e")
        }
        "mkcert-v1.3.0-darwin-amd64" => {
            Some("e2c15555f12349391ec5953e2fde2fa97bd285029d13116f73383ba6b2ad88ed")
        }
        "mkcert-v1.2.0-darwin-amd64" => {
            Some("8746c774342b6b9d7036243f36912ce8913c6f9e74da35666314e421f62629e3")
        }
        "mkcert-v1.1.2-darwin-amd64" => {
            Some("d2cfda6efcb92ee386398b89fa297a075660b02549a3ef2d09392f4d7efb26d2")
        }
        "mkcert-v1.0.1-darwin-amd64" => {
            Some("4d337380c77a27a9bc4d7715f676efc31cbe81c1e75bdb057d3f808ab249847d")
        }
        _ => None,
    }
}

impl Publisher for MkCert {
    const BIN: &'static str = "mkcert";
    // The publisher supplies a single executable. extract() bypasses the
    // default archive reader after the common worker checks the SHA256.
    const ARCHIVE: (Format, &'static str) = (Format::Zip, "bin");
    const MAX_PACKAGE: u64 = 32 * 1024 * 1024;
    const METADATA_SOURCE: &'static str = "Pinned SHA256 of official mkcert executable";
    type Asset = String;

    fn url(version: &str) -> String {
        SOURCE.url(version)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        SOURCE.catalog(cache)
    }
    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }
    async fn verified_asset(&self, client: &Client, version: &str) -> Result<(String, String)> {
        let digest = match pinned(&(SOURCE.filename)(version)) {
            Some(hash) => hash.to_owned(),
            None => SOURCE.verified_asset(&self.0, client, version).await?.1,
        };
        Ok((SOURCE.url(version), digest))
    }
    async fn asset(client: &Client, url: String) -> Result<Response> {
        let response = client
            .get(&url)
            .send()
            .await
            .and_then(Response::error_for_status)
            .map_err(|error| network(error.without_url()))?;
        let target = response.url();
        if target.as_str() != url
            && (target.scheme() != "https"
                || target.host_str() != Some("release-assets.githubusercontent.com"))
        {
            return Err(Error::new("source", "Unexpected MkCert asset redirect"));
        }
        Ok(response)
    }
    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        _: &str,
    ) -> Result<tempfile::TempDir> {
        ctx.ensure_active()?;
        let tree = tempfile::tempdir_in(staging.path())?;
        fs::copy(archive, tree.path().join(Self::BIN))?;
        ctx.ensure_active()?;
        Ok(tree)
    }
    fn root(tree: &Path, _: &str) -> PathBuf {
        tree.to_owned()
    }
    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        let bin = checked_private_file(&root.join(Self::BIN), root)?;
        let cpu = if ARM { 12 } else { 7 };
        let mut header = [0; 8];
        File::open(&bin)?.read_exact(&mut header)?;
        if header != [0xcf, 0xfa, 0xed, 0xfe, cpu, 0, 0, 1] {
            return Err(Error::new(
                "architecture",
                "Unexpected MkCert Mach-O architecture",
            ));
        }
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
        let mut command = Command::new(&bin);
        command
            .env_clear()
            .current_dir(root)
            .env("HOME", root)
            .arg("--version");
        let output =
            flyenv_platform::command::command_output(&mut command, Duration::from_secs(20))?;
        if super::provider::parse(output)? != version {
            return Err(Error::new("version", "Unexpected mkcert version"));
        }
        ctx.ensure_active()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::Provider;
    use flyenv_module_api::{
        download::TransferState,
        module::{InstallationProvider, VersionProvider},
    };
    use flyenv_platform::version_cache::VersionCache;
    use std::{sync::Arc, time::Instant};

    #[test]
    fn one_env_must_match_the_macos_asset_and_release() {
        let version = "1.4.4";
        let catalog = |url: String| {
            serde_json::to_vec(
                &serde_json::json!({"code":200,"data":[{"version":version,"url":url}]}),
            )
            .unwrap()
        };
        let url = MkCert::url(version);
        assert_eq!(SOURCE.versions(&catalog(url.clone())).unwrap(), [version]);
        assert!(
            SOURCE
                .versions(&catalog(url.replace("darwin-", "other-")))
                .is_err()
        );
        assert!(SOURCE.versions(&catalog(MkCert::url("1.4.3"))).is_err());
        assert!(pinned(&(SOURCE.filename)(version)).is_some());
        assert!(pinned("mkcert-1.4.4-darwin-arm64.zip").is_none());
    }

    #[test]
    #[ignore = "requires the original MkCert catalog and official macOS release"]
    fn official_install_and_uninstall() {
        let root = tempfile::tempdir().unwrap();
        let provider = Provider::new(
            root.path(),
            Arc::new(VersionCache::new(root.path().join("cache"))),
            Arc::default(),
        )
        .unwrap();
        let version = "1.4.4";
        let owner = root.path().join("mkcert");
        let cached = std::env::var_os("FLYENV_MKCERT_BINARY");
        let rows = provider.catalog().unwrap();
        let row = rows.iter().find(|row| row.version == version).unwrap();
        eprintln!("{} candidates, selected {}", rows.len(), row.url);
        if let Some(archive) = &cached {
            fs::copy(
                archive,
                owner
                    .join("cache")
                    .join(format!("mkcert-{version}.{}", MkCert::ARCHIVE.1)),
            )
            .unwrap();
        }
        provider.install(version).unwrap();
        let started = Instant::now();
        loop {
            let progress = provider.progress().unwrap();
            if progress.state == TransferState::Installed {
                eprintln!("{progress:?}");
                assert_eq!(
                    progress.sha256.as_deref(),
                    pinned(&(SOURCE.filename)(version))
                );
                assert_eq!(progress.bytes == 0, cached.is_some());
                break;
            }
            assert!(
                started.elapsed().as_secs() < 300
                    && !matches!(
                        progress.state,
                        TransferState::Error | TransferState::Cancelled
                    ),
                "{progress:?}"
            );
            std::thread::sleep(Duration::from_millis(250));
        }
        let dir = owner.join("packages").join(MkCert::dirname(version));
        let bin = dir.join("mkcert").canonicalize().unwrap();
        assert!(
            provider
                .scan(&[])
                .unwrap()
                .iter()
                .any(|item| item.bin == bin && item.version == version)
        );
        assert_eq!(provider.verified_bin(&bin).unwrap(), bin);
        let installed = provider
            .catalog()
            .unwrap()
            .into_iter()
            .find(|row| row.version == version && row.installed && row.managed)
            .unwrap();
        provider
            .uninstall_confirmed(version, installed.removal_identity.as_deref())
            .unwrap();
        assert!(!dir.exists());
        assert!(provider.verified_bin(&bin).is_err());
    }
}
