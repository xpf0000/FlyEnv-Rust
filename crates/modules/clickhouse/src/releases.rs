//! Official ClickHouse macOS releases are bare binaries on the original feed.
use flyenv_core::download::{
    InstallContext,
    github_release::{self, Pins, Source},
    managed_zip::Publisher,
};
use flyenv_platform::{command::isolated_output, discovery::version_components};
use flyenv_shared::{Error, Result, archive::Format};
use reqwest::{Client, Response};
use std::{fs, io, os::unix::fs::PermissionsExt, path::Path, time::Duration};

#[derive(Default)]
pub(super) struct ClickHouseRelease(Pins);

const SOURCE: Source = Source {
    app: "clickhouse",
    repository: "ClickHouse/ClickHouse",
    tag_prefix: "v",
    filename: |_| {
        if cfg!(target_arch = "aarch64") {
            "clickhouse-macos-aarch64".into()
        } else {
            "clickhouse-macos".into()
        }
    },
};

fn version_key(version: &str) -> Option<Vec<u32>> {
    let (release, channel) = version.rsplit_once('-')?;
    if matches!(channel, "stable" | "lts") {
        return version_components(release).filter(|parts| parts.len() == 4);
    }
    None
}

impl Publisher for ClickHouseRelease {
    const BIN: &'static str = "clickhouse";
    const ARCHIVE: (Format, &'static str) = (Format::Zip, "bin");
    const MAX_PACKAGE: u64 = 384 * 1024 * 1024;
    const METADATA_SOURCE: &'static str = "GitHub release asset SHA-256";
    type Asset = u64;

    fn url(version: &str) -> String {
        SOURCE.url(version)
    }

    fn catalog(cache: &Path) -> Result<Vec<String>> {
        github_release::catalog_with_key(cache, Self::BIN, Self::url, version_key)
    }

    fn valid(version: &str) -> bool {
        version_key(version).is_some()
    }

    async fn verified_asset(&self, client: &Client, version: &str) -> Result<(u64, String)> {
        SOURCE.verified_asset(&self.0, client, version).await
    }

    async fn asset(client: &Client, id: u64) -> Result<Response> {
        SOURCE.asset(client, id).await
    }

    fn extract(
        ctx: &InstallContext,
        input: &Path,
        staging: &tempfile::TempDir,
        _version: &str,
    ) -> Result<tempfile::TempDir> {
        ctx.ensure_active()?;
        let tree = tempfile::tempdir_in(staging.path())?;
        let destination = tree.path().join(Self::EXECUTABLE);
        fs::copy(input, &destination)?;
        fs::set_permissions(destination, fs::Permissions::from_mode(0o700))?;
        ctx.ensure_active()?;
        Ok(tree)
    }

    fn root(tree: &Path, _version: &str) -> std::path::PathBuf {
        tree.to_owned()
    }

    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        let bin = flyenv_core::files::checked_private_file(&root.join(Self::EXECUTABLE), root)?;
        let output = isolated_output(
            &mut super::discovery::probe(&bin, root),
            Duration::from_secs(90),
            || ctx.ensure_active().map_err(io::Error::other),
        );
        ctx.ensure_active()?;
        let actual = super::discovery::parse(output?)?;
        if version.rsplit_once('-').map(|(number, _)| number) != Some(actual.as_str()) {
            return Err(Error::new(
                "version",
                "ClickHouse did not report the selected release",
            ));
        }
        Ok(())
    }
}
