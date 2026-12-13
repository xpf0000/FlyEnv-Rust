use super::Distribution;
use flyenv_core::{
    download::{
        InstallContext,
        github_release::{self, Pins, Source},
        managed_zip::Publisher,
    },
    files::checked_private_file,
};
use flyenv_platform::{command::isolated_output, discovery::version_components};
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_cancellable, unpack_targz_with_file_alias},
};
use reqwest::{Client, Response};
use std::{
    fs,
    io::{self, Read},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::Duration,
};

const MAX_EXPANDED_ARCHIVE: u64 = 512 * 1024 * 1024;
const ARCH: &str = if cfg!(target_arch = "aarch64") {
    "arm64"
} else {
    "amd64"
};

#[derive(Default)]
pub struct Server(Pins);
#[derive(Default)]
pub struct Cli(Pins);

const SERVER: Source = Source {
    app: "temporal",
    repository: "temporalio/temporal",
    tag_prefix: "v",
    filename: |version| format!("temporal_{version}_darwin_{ARCH}.tar.gz"),
};
const CLI: Source = Source {
    app: "temporal-cli",
    repository: "temporalio/cli",
    tag_prefix: "v",
    filename: |version| format!("temporal_cli_{version}_darwin_{ARCH}.tar.gz"),
};

fn root(tree: &Path, bin: &str, archive_dir: &str) -> PathBuf {
    if tree.join(bin).exists() {
        tree.to_owned()
    } else {
        tree.join(archive_dir)
    }
}

pub(super) fn require_macos_executable(bin: &Path) -> Result<()> {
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
            "Temporal release contains an executable for another format or architecture",
        ));
    }
    Ok(())
}

fn verify<D: Distribution>(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
    let bin = checked_private_file(&root.join(D::BIN), root)?;
    require_macos_executable(&bin)?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
    let output = isolated_output(&mut probe(&bin, root), Duration::from_secs(15), || {
        ctx.ensure_active().map_err(io::Error::other)
    })?;
    ctx.ensure_active()?;
    if parse_version::<D>(output)? != version {
        return Err(Error::new(
            "version",
            "Executable does not report the selected Temporal release",
        ));
    }
    Ok(())
}

impl Publisher for Server {
    const BIN: &'static str = "temporal-server";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");
    const METADATA_SOURCE: &'static str = "GitHub release asset SHA-256";
    type Asset = u64;

    fn url(version: &str) -> String {
        SERVER.url(version)
    }
    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        SERVER.catalog(cache)
    }
    async fn verified_asset(&self, client: &Client, version: &str) -> Result<(u64, String)> {
        SERVER.verified_asset(&self.0, client, version).await
    }
    async fn asset(client: &Client, id: u64) -> Result<Response> {
        SERVER.asset(client, id).await
    }
    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        _version: &str,
    ) -> Result<tempfile::TempDir> {
        unpack_targz_with_file_alias(
            archive,
            staging,
            MAX_EXPANDED_ARCHIVE,
            Path::new("config/development.yaml"),
            Path::new("development-sqlite.yaml"),
            || ctx.ensure_active(),
        )
    }
    fn root(tree: &Path, version: &str) -> PathBuf {
        root(
            tree,
            Self::BIN,
            &format!("temporal_{version}_darwin_{ARCH}"),
        )
    }
    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        verify::<Self>(ctx, root, version)
    }
}

impl Publisher for Cli {
    const BIN: &'static str = "temporal";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");
    const METADATA_SOURCE: &'static str = "GitHub release asset SHA-256";
    type Asset = u64;

    fn url(version: &str) -> String {
        CLI.url(version)
    }
    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        CLI.catalog(cache)
    }
    async fn verified_asset(&self, client: &Client, version: &str) -> Result<(u64, String)> {
        CLI.verified_asset(&self.0, client, version).await
    }
    async fn asset(client: &Client, id: u64) -> Result<Response> {
        CLI.asset(client, id).await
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
            Self::ARCHIVE.0,
            MAX_EXPANDED_ARCHIVE,
            || ctx.ensure_active(),
        )
    }
    fn root(tree: &Path, version: &str) -> PathBuf {
        root(
            tree,
            Self::BIN,
            &format!("temporal_cli_{version}_darwin_{ARCH}"),
        )
    }
    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        verify::<Self>(ctx, root, version)
    }
}

pub(super) fn probe(bin: &Path, home: &Path) -> std::process::Command {
    let mut command = std::process::Command::new(bin);
    command
        .env_clear()
        .current_dir(home)
        .env("HOME", home)
        .env("TMPDIR", home)
        .env("PATH", "/usr/bin:/bin")
        .arg("--version");
    command
}

pub(super) fn parse_version<D: Distribution>(output: std::process::Output) -> Result<String> {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let version = stdout.lines().chain(stderr.lines()).find_map(|line| {
        if !D::DEV_SERVER && line.contains(" (Server ") {
            return None;
        }
        let version = line
            .trim()
            .strip_prefix("temporal version ")?
            .split_whitespace()
            .next()?;
        version_components(version)
            .is_some_and(|parts| (2..=5).contains(&parts.len()))
            .then_some(version)
    });
    if let (true, Some(version)) = (output.status.success(), version) {
        Ok(version.into())
    } else {
        Err(Error::new("version", "Expected a Temporal version banner"))
    }
}
