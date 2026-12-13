use super::releases::require_macos_executable;
use flyenv_core::download::{
    InstallContext, client,
    github_release::{self, Pins, Source},
    managed_zip::Publisher,
    network, read_bounded, request_io,
};
use flyenv_platform::command::isolated_output;
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_cancellable},
};
use reqwest::{Client, Response};
use serde::Deserialize;
use std::{
    io,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

#[derive(Default)]
pub(super) struct PanelRelease(Pins);

const LATEST: &str = "https://api.github.com/repos/temporalio/ui-server/releases/latest";
const ARCH: &str = if cfg!(target_arch = "aarch64") {
    "arm64"
} else {
    "amd64"
};
const SOURCE: Source = Source {
    app: "temporal-ui",
    repository: "temporalio/ui-server",
    tag_prefix: "v",
    filename: |version| format!("ui-server_{version}_darwin_{ARCH}.tar.gz"),
};

#[derive(Deserialize)]
struct Latest {
    tag_name: String,
    draft: bool,
    prerelease: bool,
}

fn release_version(bytes: &[u8]) -> Result<String> {
    let release: Latest =
        serde_json::from_slice(bytes).map_err(|err| Error::new("metadata", err))?;
    let version = release
        .tag_name
        .strip_prefix('v')
        .filter(|version| PanelRelease::valid(version) && !release.draft && !release.prerelease)
        .ok_or_else(|| Error::new("source", "Expected a stable Temporal UI release"))?;
    SOURCE.resolve(version, bytes)?;
    Ok(version.into())
}

impl Publisher for PanelRelease {
    const BIN: &'static str = "ui-server";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");
    const MAX_PACKAGE: u64 = 64 * 1024 * 1024;
    const METADATA_SOURCE: &'static str = "GitHub release asset SHA-256";
    type Asset = u64;

    fn url(version: &str) -> String {
        SOURCE.url(version)
    }

    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }

    fn catalog(_cache: &Path) -> Result<Vec<String>> {
        if !cfg!(all(
            target_os = "macos",
            any(target_arch = "aarch64", target_arch = "x86_64")
        )) {
            return Err(Error::new("platform", "Temporal UI requires macOS"));
        }
        request_io(async {
            let response = client()?
                .get(LATEST)
                .timeout(Duration::from_secs(30))
                .send()
                .await
                .map_err(network)?
                .error_for_status()
                .map_err(network)?;
            if response.url().as_str() != LATEST {
                return Err(Error::new(
                    "source",
                    "Unexpected Temporal UI release metadata URL",
                ));
            }
            let bytes = read_bounded(
                response,
                512 * 1024,
                Error::new("size", "Temporal UI release metadata is too large"),
            )
            .await?;
            Ok(vec![release_version(&bytes)?])
        })
    }

    async fn verified_asset(&self, client: &Client, version: &str) -> Result<(u64, String)> {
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
        unpack_cancellable(archive, staging, Self::ARCHIVE.0, Self::MAX_PACKAGE, || {
            ctx.ensure_active()
        })
    }

    fn root(tree: &Path, _version: &str) -> PathBuf {
        tree.to_owned()
    }

    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        let bin = flyenv_core::files::checked_private_file(&root.join(Self::EXECUTABLE), root)?;
        require_macos_executable(&bin)?;
        let mut command = Command::new(bin);
        command
            .env_clear()
            .env("HOME", root)
            .current_dir(root)
            .arg("--version");
        let output = isolated_output(&mut command, Duration::from_secs(15), || {
            ctx.ensure_active().map_err(io::Error::other)
        });
        ctx.ensure_active()?;
        let output = output?;
        if !output.status.success()
            || String::from_utf8_lossy(&output.stdout).trim()
                != format!("Temporal UI version {version}")
        {
            return Err(Error::new(
                "version",
                "Temporal UI did not report the selected release",
            ));
        }
        Ok(())
    }
}
