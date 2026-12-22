//! Official Caddy macOS releases and their exact packaged contents.
use super::discovery::{parse_version, probe_in};
use flyenv_core::{
    download::{
        InstallContext,
        github_release::{self, Pins, Source},
        managed_zip::{ArchiveDigest, Publisher, RECEIPT},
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

const FILES: [&str; 3] = ["caddy", "LICENSE", "README.md"];
const MAX_EXPANDED_ARCHIVE: u64 = 192 * 1024 * 1024;
const SOURCE: Source = Source {
    app: "caddy",
    repository: "caddyserver/caddy",
    tag_prefix: "v",
    filename: |version| {
        let arch = if cfg!(target_arch = "aarch64") {
            "arm64"
        } else {
            "amd64"
        };
        format!("caddy_{version}_mac_{arch}.tar.gz")
    },
};

#[derive(Default)]
pub(super) struct CaddyRelease(Pins);

impl Publisher for CaddyRelease {
    const BIN: &'static str = "caddy";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");
    const ARCHIVE_DIGEST: ArchiveDigest = ArchiveDigest::Sha512;
    const METADATA_SOURCE: &'static str = "Caddy release checksums (SHA-512)";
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
            return Err(Error::new("version", "Invalid Caddy release version"));
        }
        SOURCE
            .verified_asset_with_sha512(
                &self.0,
                client,
                version,
                &format!("caddy_{version}_checksums.txt"),
            )
            .await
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
        tree.to_owned()
    }

    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        check_entries(root, Tree::Staging)?;
        for file in FILES {
            checked_private_file(&root.join(file), root)?;
        }
        let bin = root.join(Self::BIN);
        require_macos_executable(&bin)?;
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
        let home = tempfile::tempdir_in(root)?;
        let mut command = probe_in(&bin, home.path());
        let output = isolated_output(&mut command, Duration::from_secs(12), || {
            ctx.ensure_active().map_err(io::Error::other)
        });
        ctx.ensure_active()?;
        let reported = parse_version(output?)?;
        if reported != version {
            return Err(Error::new(
                "version",
                "Executable does not report the selected Caddy release",
            ));
        }
        Ok(())
    }

    fn check_removal(root: &Path) -> Result<()> {
        check_entries(root, Tree::Installed)
    }
}

enum Tree {
    Staging,
    Installed,
}

fn check_entries(root: &Path, tree: Tree) -> Result<()> {
    let installed = matches!(tree, Tree::Installed);
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name();
        let allowed = name
            .to_str()
            .is_some_and(|name| FILES.contains(&name) || (installed && name == RECEIPT));
        if !allowed || !entry.file_type()?.is_file() {
            return Err(Error::new(
                if installed { "ownership" } else { "archive" },
                format!("Unexpected Caddy package entry: {}", entry.path().display()),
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
            "Caddy archive contains an executable for another format or architecture",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feed_is_architecture_bound_and_removal_refuses_foreign_files() -> Result<()> {
        let data = |url: String| {
            serde_json::json!({"code":200,"data":[
                {"version":"2.9.1","url":SOURCE.url("2.9.1")},
                {"version":"2.11.9","url":url}
            ]})
            .to_string()
        };
        let url = SOURCE.url("2.11.9");
        assert_eq!(
            SOURCE.versions(data(url.clone()).as_bytes())?,
            ["2.11.9", "2.9.1"]
        );
        assert!(
            SOURCE
                .versions(data(url.replace("_mac_", "_linux_")).as_bytes())
                .is_err()
        );
        assert!(
            SOURCE
                .versions(data(url.replace("github.com", "example.org")).as_bytes())
                .is_err()
        );
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        fs::write(root.join("caddy"), b"not an executable")?;
        assert!(require_macos_executable(&root.join("caddy")).is_err());
        fs::write(root.join("Caddyfile"), b"user document")?;
        assert_eq!(
            CaddyRelease::check_removal(&root).unwrap_err().code,
            "ownership"
        );
        assert_eq!(fs::read(root.join("Caddyfile"))?, b"user document");
        Ok(())
    }
}
