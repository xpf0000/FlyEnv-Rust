//! Official CLIProxyAPI macOS releases and their exact packaged contents.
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

const FILES: [&str; 5] = [
    "cli-proxy-api",
    "LICENSE",
    "README.md",
    "README_CN.md",
    "config.example.yaml",
];
const MAX_EXPANDED_ARCHIVE: u64 = 192 * 1024 * 1024;
const SOURCE: Source = Source {
    app: "cliproxyapi",
    repository: "router-for-me/CLIProxyAPI",
    tag_prefix: "v",
    filename: |v| {
        format!(
            "CLIProxyAPI_{v}_darwin_{}.tar.gz",
            if cfg!(target_arch = "aarch64") {
                "aarch64"
            } else {
                "amd64"
            }
        )
    },
};

#[derive(Default)]
pub(super) struct CliProxyApiRelease(Pins);

impl Publisher for CliProxyApiRelease {
    const BIN: &'static str = "cliproxyapi";
    const BUNDLED_CONFIG: Option<&'static str> = Some("config.example.yaml");
    const EXECUTABLE: &'static str = "cli-proxy-api";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tgz");
    const METADATA_SOURCE: &'static str = "CLIProxyAPI GitHub asset digest";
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
            return Err(Error::new("version", "Invalid CLIProxyAPI release version"));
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
        tree.to_owned()
    }

    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        check_entries(root, false)?;
        for file in FILES {
            checked_private_file(&root.join(file), root)?;
        }
        let bin = root.join(Self::EXECUTABLE);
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
                "Executable does not report the selected CLIProxyAPI release",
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
                    "Unexpected CLIProxyAPI package entry: {}",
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
            "CLIProxyAPI archive contains an executable for another format or architecture",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_pins_exact_native_asset_and_rejects_extra_files() -> Result<()> {
        assert_eq!(
            CliProxyApiRelease::dirname("7.2.113"),
            "cliproxyapi-7.2.113"
        );
        assert_eq!(CliProxyApiRelease::EXECUTABLE, "cli-proxy-api");
        let arch = if cfg!(target_arch = "aarch64") {
            "aarch64"
        } else {
            "amd64"
        };
        assert_eq!(
            CliProxyApiRelease::url("7.2.113"),
            format!(
                "https://github.com/router-for-me/CLIProxyAPI/releases/download/v7.2.113/CLIProxyAPI_7.2.113_darwin_{arch}.tar.gz"
            )
        );
        assert!(!CliProxyApiRelease::valid("../7.2.113"));
        let root = tempfile::tempdir()?;
        let bin = root.path().join("cli-proxy-api");
        fs::write(&bin, [0u8; 16])?;
        check_entries(root.path(), false)?;
        assert!(require_macos_executable(&bin).is_err());
        fs::write(root.path().join("custom"), "user data")?;
        assert!(CliProxyApiRelease::check_removal(root.path()).is_err());
        Ok(())
    }
}
