use flyenv_core::download::{InstallContext, github_release, managed_zip::Publisher};
use flyenv_shared::{Result, archive::Format};
use std::{
    fs::{self},
    path::{Path, PathBuf},
};

#[derive(Default)]
pub(super) struct MkCert;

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

impl Publisher for MkCert {
    const BIN: &'static str = "mkcert";
    // The publisher supplies a single executable. extract() bypasses the
    // default archive reader after the common worker checks the SHA256.
    const ARCHIVE: (Format, &'static str) = (Format::Zip, "bin");
    const MAX_PACKAGE: u64 = 32 * 1024 * 1024;

    fn url(version: &str) -> String {
        SOURCE.url(version)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        SOURCE.catalog(cache)
    }
    fn valid(version: &str) -> bool {
        github_release::valid(version)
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
    use std::{
        sync::Arc,
        time::{Duration, Instant},
    };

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
                assert_eq!(progress.sha256, None);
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
