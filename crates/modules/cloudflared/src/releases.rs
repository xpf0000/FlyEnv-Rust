//! Official Cloudflared macOS releases and their exact packaged contents.
use super::discovery::{parse_version, probe_in};
use flyenv_core::{
    download::{
        InstallContext,
        github_release::{self, Pins, Source},
        managed_zip::{Publisher, RECEIPT},
    },
    files::checked_private_file,
};
use flyenv_platform::command::isolated_output;
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_cancellable},
};
use reqwest::{Client, Response};
use std::{
    fs,
    io::{self, Read},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::Duration,
};

const FILES: [&str; 1] = ["cloudflared"];
const MAX_EXPANDED_ARCHIVE: u64 = 192 * 1024 * 1024;
const SOURCE: Source = Source {
    app: "cloudflare-tunnel",
    repository: "cloudflare/cloudflared",
    tag_prefix: "",
    filename: |_| {
        if cfg!(target_arch = "aarch64") {
            "cloudflared-darwin-arm64.tgz".into()
        } else {
            "cloudflared-darwin-amd64.tgz".into()
        }
    },
};

#[derive(Default)]
pub(super) struct CloudflaredRelease(Pins);

impl Publisher for CloudflaredRelease {
    const BIN: &'static str = "cloudflared";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tgz");
    const METADATA_SOURCE: &'static str = "Cloudflared GitHub asset digest";
    type Asset = u64;

    fn url(version: &str) -> String {
        SOURCE.url(version)
    }

    fn catalog(root: &Path) -> Result<Vec<String>> {
        SOURCE.catalog(root)
    }

    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }

    async fn verified_asset(&self, client: &Client, version: &str) -> Result<(u64, String)> {
        if !Self::valid(version) {
            return Err(Error::new("version", "Invalid Cloudflared release version"));
        }
        SOURCE.verified_asset(&self.0, client, version).await
    }

    async fn asset(client: &Client, id: u64) -> Result<Response> {
        SOURCE.asset(client, id).await
    }

    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        _version: &str,
    ) -> Result<tempfile::TempDir> {
        unpack_cancellable(
            archive,
            staging,
            Format::TarGz,
            MAX_EXPANDED_ARCHIVE,
            || ctx.ensure_active(),
        )
    }

    fn root(tree: &Path, _version: &str) -> PathBuf {
        let mut entries = match fs::read_dir(tree) {
            Ok(entries) => entries,
            Err(_) => return tree.to_owned(),
        };
        if let Some(Ok(entry)) = entries.next()
            && entry.file_type().is_ok_and(|t| t.is_dir())
            && entries.next().is_none()
        {
            return entry.path();
        }
        tree.to_owned()
    }

    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        check_entries(root, false)?;
        for file in FILES {
            checked_private_file(&root.join(file), root)?;
        }
        let bin = root.join(Self::BIN);
        require_macos_executable(&bin)?;
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
        let (_work, mut command) = probe_in(&bin, root)?;
        let output = isolated_output(&mut command, Duration::from_secs(12), || {
            ctx.ensure_active().map_err(io::Error::other)
        });
        ctx.ensure_active()?;
        if parse_version(output?)? != version {
            return Err(Error::new(
                "version",
                "Executable does not report the selected Cloudflared release",
            ));
        }
        Ok(())
    }

    fn check_removal(root: &Path) -> Result<()> {
        check_entries(root, true)
    }
}

fn check_entries(root: &Path, installed: bool) -> Result<()> {
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name();
        let allowed = name
            .to_str()
            .is_some_and(|name| FILES.contains(&name) || (installed && name == RECEIPT));
        if !allowed || !entry.file_type()?.is_file() {
            return Err(Error::new(
                if installed { "ownership" } else { "archive" },
                format!(
                    "Unexpected Cloudflared package entry: {}",
                    entry.path().display()
                ),
            ));
        }
        checked_private_file(&entry.path(), root)?;
    }
    Ok(())
}

fn require_macos_executable(bin: &Path) -> Result<()> {
    let mut header = [0; 16];
    fs::File::open(bin)?.read_exact(&mut header)?;
    let cpu = if cfg!(target_arch = "aarch64") {
        [0x0c, 0, 0, 1]
    } else {
        [0x07, 0, 0, 1]
    };
    if header[..4] != [0xcf, 0xfa, 0xed, 0xfe]
        || header[4..8] != cpu
        || header[12..16] != [2, 0, 0, 0]
    {
        return Err(Error::new(
            "architecture",
            "Cloudflared archive contains an executable for another format or architecture",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release_uses_tunnel_catalog_but_cli_repository_and_exact_tag() {
        assert_eq!(SOURCE.app, "cloudflare-tunnel");
        let arch = if cfg!(target_arch = "aarch64") {
            "arm64"
        } else {
            "amd64"
        };
        assert_eq!(
            CloudflaredRelease::url("2026.12.0"),
            format!(
                "https://github.com/cloudflare/cloudflared/releases/download/2026.12.0/cloudflared-darwin-{arch}.tgz"
            )
        );
        assert!(!CloudflaredRelease::valid("../x"));
    }

    #[test]
    fn single_enclosing_directory_is_allowed_but_unrelated_files_are_protected() -> Result<()> {
        let root = tempfile::tempdir()?;
        let dir = root.path().join("release");
        fs::create_dir(&dir)?;
        assert_eq!(CloudflaredRelease::root(root.path(), "2026.12.0"), dir);
        fs::write(dir.join("client-data"), "keep")?;
        assert!(CloudflaredRelease::check_removal(&dir).is_err());
        Ok(())
    }

    #[test]
    #[ignore = "Requires a locally verified official archive and GitHub release metadata"]
    fn offline_official_cli() -> Result<()> {
        let source = PathBuf::from(std::env::var_os("FLYENV_CLOUDFLARED_FIXTURE").unwrap());
        let metadata = fs::read(source.join("release.json"))?;
        let version = "2026.12.0";
        let (_asset, digest) = SOURCE.resolve(version, &metadata)?;
        let archive = source.join("cloudflared.tgz");
        use sha2::{Digest, Sha256};
        let actual = format!("{:x}", Sha256::digest(fs::read(&archive)?));
        assert_eq!(actual, digest.trim_start_matches("sha256:"));
        let staging = tempfile::tempdir()?;
        let tree = unpack_cancellable(
            &archive,
            &staging,
            Format::TarGz,
            MAX_EXPANDED_ARCHIVE,
            || Ok(()),
        )?;
        let dir = CloudflaredRelease::root(tree.path(), version);
        check_entries(&dir, false)?;
        let bin = dir.join("cloudflared");
        require_macos_executable(&bin)?;
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
        let (_private, mut probe) = probe_in(&bin, &dir)?;
        let output = isolated_output(&mut probe, Duration::from_secs(10), || Ok(()))?;
        assert_eq!(parse_version(output)?, version);
        Ok(())
    }
}
