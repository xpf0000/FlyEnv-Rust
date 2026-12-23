//! macOS publishes a single executable, unlike the Caddy tarball.
use super::*;
use flyenv_core::{
    download::{InstallContext, github_release, managed_zip::RECEIPT},
    files::checked_private_file,
};
use flyenv_shared::archive::Format;
use std::{
    fs,
    io::{Read, Write},
};

const SOURCE: github_release::Source = github_release::Source {
    app: "frankenphp",
    repository: "php/frankenphp",
    tag_prefix: "v",
    filename: |_| {
        let arch = if cfg!(target_arch = "aarch64") {
            "arm64"
        } else {
            "x86_64"
        };
        format!("frankenphp-mac-{arch}")
    },
};

#[derive(Default)]
pub(super) struct FrankenRelease;

impl Publisher for FrankenRelease {
    const BIN: &'static str = "frankenphp";
    // The raw, extensionless download never goes through the archive reader.
    const ARCHIVE: (Format, &'static str) = (Format::Zip, "");

    fn url(version: &str) -> String {
        SOURCE.url(version)
    }

    fn catalog(cache: &Path) -> Result<Vec<String>> {
        // Base._fetchOnlineVersion resolves transport failures with no rows.
        // Keep invalid source identities and filesystem errors visible.
        match SOURCE.catalog(cache) {
            Err(error) if matches!(error.code, "network" | "catalog") => Ok(Vec::new()),
            result => result,
        }
    }

    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }

    fn flyenv_dirs(version: &str) -> Vec<PathBuf> {
        vec![Path::new(Self::BIN).join(version)]
    }

    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        _: &str,
    ) -> Result<tempfile::TempDir> {
        let tree = tempfile::tempdir_in(staging.path())?;
        // Copy bytes only to a fresh inode. No cache xattrs are inherited.
        // managed_zip applies 0755 and records the published file identity.
        let mut input = fs::File::open(archive)?;
        let mut output = fs::File::create_new(tree.path().join(Self::BIN))?;
        let mut buffer = [0u8; 65536];
        loop {
            ctx.ensure_active()?;
            let size = input.read(&mut buffer)?;
            if size == 0 {
                break;
            }
            output.write_all(&buffer[..size])?;
        }
        Ok(tree)
    }

    fn root(tree: &Path, _: &str) -> PathBuf {
        tree.to_owned()
    }

    fn check_removal(root: &Path) -> Result<()> {
        for item in fs::read_dir(root)? {
            let item = item?;
            if (item.file_name() != Self::BIN && item.file_name() != RECEIPT)
                || !item.file_type()?.is_file()
            {
                return Err(Error::new(
                    "ownership",
                    format!(
                        "Unexpected FrankenPHP package entry: {}",
                        item.path().display()
                    ),
                ));
            }
            checked_private_file(&item.path(), root)?;
        }
        Ok(())
    }
}

pub(super) fn catalog(
    packages: &Packages<FrankenRelease>,
    owner: &ManagedDirectory,
) -> Result<Vec<ReleaseInfo>> {
    let mut rows = packages.catalog(owner)?;
    // Only the original AppDir/frankenphp/<version> layout is eligible for
    // removal without a receipt, never an arbitrary scanned installation.
    for row in rows.iter_mut().filter(|row| !row.managed) {
        match packages.inspect_installation(owner, &row.version) {
            Ok(Some(identity)) => {
                row.installed = true;
                row.managed = true;
                row.removal_identity = Some(identity);
            }
            Ok(None) => {}
            Err(error) if matches!(error.code, "missing" | "ownership") => {}
            Err(error) => return Err(error),
        }
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use flyenv_core::download::TransferState;
    use std::{
        os::unix::fs::PermissionsExt,
        time::{Duration, Instant},
    };

    #[test]
    fn feed_pins_mac_asset_to_the_selected_php_release() -> Result<()> {
        let url = SOURCE.url("1.10.1");
        let parse = |url: &str| {
            SOURCE.versions(
                serde_json::json!({"code":200,"data":[{"version":"1.10.1","url":url}]})
                    .to_string()
                    .as_bytes(),
            )
        };
        assert_eq!(parse(&url)?, ["1.10.1"]);
        assert!(parse(&url.replace("mac-", "linux-")).is_err());
        assert!(parse(&url.replace("v1.10.1", "v1.10.2")).is_err());
        assert!(parse(&url.replace("php/frankenphp", "caddyserver/caddy")).is_err());
        Ok(())
    }

    #[test]
    fn static_copy_scan_and_confirmed_removal() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let module = frankenphp::new(
            &root,
            Arc::new(VersionCache::new(root.clone())),
            Arc::default(),
        )?;
        let provider = module.versions().expect("FrankenPHP version provider");
        let cache = module.owner.create_subdirectory(Path::new("cache"))?;
        fs::write(cache.join(github_release::CACHE), r#"["1.10.1"]"#)?;
        let source = cache.join("frankenphp-1.10.1");
        let fixture = b"#!/bin/sh\ntest \"$*\" = --version || exit 1\necho 'FrankenPHP v1.10.1 PHP 8.4.16 Caddy v2.10.2' >&2\n";
        fs::write(&source, fixture)?;
        assert!(!provider.catalog()?[0].installed);
        assert!(provider.install("1.10.2").is_err());
        let before = module.installation_revision();
        provider.install("1.10.1")?;
        let start = Instant::now();
        loop {
            let p = provider.progress()?;
            if p.state == TransferState::Installed {
                assert_eq!(p.bytes, 0);
                break;
            }
            assert!(
                start.elapsed() < Duration::from_secs(10)
                    && !matches!(p.state, TransferState::Error | TransferState::Cancelled),
                "{p:?}"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(module.installation_revision() > before);
        let dir = module.owner.path.join("packages/frankenphp-1.10.1");
        let bin = dir.join("frankenphp");
        assert_eq!(fs::read(&bin)?, fixture);
        assert_eq!(bin.metadata()?.permissions().mode() & 0o777, 0o755);
        assert!(
            module
                .scan(&[])?
                .iter()
                .any(|r| r.bin == bin && r.version == "1.10.1" && r.components["php"] == "8.4.16")
        );
        let row = provider.catalog()?.remove(0);
        assert!(row.managed && row.installed && row.removal_identity.is_some());
        assert!(
            provider
                .uninstall_confirmed(&row.version, Some("stale"))
                .is_err()
        );
        let remove = || provider.uninstall_confirmed(&row.version, row.removal_identity.as_deref());
        fs::write(dir.join("custom.ini"), "keep")?;
        assert!(remove().is_err());
        assert_eq!(fs::read(dir.join("custom.ini"))?, b"keep");
        fs::remove_file(dir.join("custom.ini"))?;
        assert!(remove()?.is_none());
        assert!(!dir.exists());
        assert!(source.exists());
        assert!(!provider.catalog()?[0].installed);
        Ok(())
    }

    #[test]
    #[ignore = "requires the original online feed and GitHub macOS asset"]
    fn live_cancel_retry_and_remove() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        let module = frankenphp::new(
            &root,
            Arc::new(VersionCache::new(root.clone())),
            Arc::default(),
        )?;
        let provider = module.versions().expect("FrankenPHP version provider");
        let rows = provider.catalog()?;
        let row = rows
            .iter()
            .find(|r| r.version == "1.10.1")
            .expect("official 1.10.1");
        eprintln!("{} releases, selected {}", rows.len(), row.url);
        assert!(!row.installed);
        let dir = module.owner.path.join("packages/frankenphp-1.10.1");
        let cached = module.owner.path.join("cache/frankenphp-1.10.1");
        for cancel in [true, false] {
            let first = provider.install(&row.version)?;
            assert_eq!(first.state, TransferState::Downloading);
            assert_eq!(first.bytes, 0);
            assert_eq!(provider.install(&row.version).unwrap_err().code, "busy");
            let start = Instant::now();
            let mut requested = false;
            loop {
                let p = provider.progress()?;
                if cancel && !requested && p.bytes > 0 && p.state == TransferState::Downloading {
                    eprintln!("request cancel at {} bytes of {:?}", p.bytes, p.total);
                    provider.cancel()?;
                    requested = true;
                }
                if matches!(p.state, TransferState::Installed | TransferState::Cancelled) {
                    eprintln!("{:?} at {} bytes of {:?}", p.state, p.bytes, p.total);
                    if cancel {
                        assert!(requested && p.state == TransferState::Cancelled);
                        assert!(!dir.exists() && !cached.exists());
                        assert_eq!(fs::read_dir(dir.parent().unwrap())?.count(), 0);
                    } else {
                        assert_eq!(p.state, TransferState::Installed);
                        assert_eq!(cached.metadata()?.len(), p.bytes);
                    }
                    break;
                }
                assert!(
                    start.elapsed() < Duration::from_secs(300) && p.state != TransferState::Error,
                    "{p:?}"
                );
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        let bin = dir.join("frankenphp");
        assert_eq!(bin.metadata()?.permissions().mode() & 0o777, 0o755);
        let actual = module
            .scan(&[])?
            .into_iter()
            .find(|r| r.bin == bin)
            .expect("managed FrankenPHP");
        assert_eq!(actual.version, row.version);
        eprintln!("{} components {:?}", actual.version, actual.components);
        let installed = provider
            .catalog()?
            .into_iter()
            .find(|r| r.version == row.version)
            .unwrap();
        assert!(installed.installed && installed.managed && installed.removal_identity.is_some());
        assert!(
            provider
                .uninstall_confirmed(&row.version, installed.removal_identity.as_deref())?
                .is_none()
        );
        assert!(!dir.exists() && cached.is_file());
        assert!(!module.scan(&[])?.iter().any(|r| r.bin == bin));
        eprintln!("confirmed removal cleared binary and retained cache");
        Ok(())
    }
}
