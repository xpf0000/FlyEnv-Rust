use flyenv_core::download::{
    InstallContext, client,
    github_release::{self, Pins, Source},
    managed_zip::Publisher,
    network, read_bounded, request_io,
};
use flyenv_platform::command::isolated_output;
use flyenv_shared::{Error, Result, archive::Format};
use reqwest::{Client, Response};
use serde::Deserialize;
use std::{
    fs, io,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

#[derive(Default)]
pub(super) struct PanelRelease(Pins);

const SOURCE: Source = Source {
    app: "ch-ui",
    repository: "caioricciuti/ch-ui",
    tag_prefix: "v",
    filename: |_| {
        if cfg!(target_arch = "aarch64") {
            "ch-ui-darwin-arm64".into()
        } else {
            "ch-ui-darwin-amd64".into()
        }
    },
};
const LATEST: &str = "https://api.github.com/repos/caioricciuti/ch-ui/releases/latest";

impl Publisher for PanelRelease {
    const BIN: &'static str = "ch-ui";
    const ARCHIVE: (Format, &'static str) = (Format::Zip, "bin");
    const MAX_PACKAGE: u64 = 96 * 1024 * 1024;
    const METADATA_SOURCE: &'static str = "GitHub release asset SHA-256";
    type Asset = u64;

    fn url(version: &str) -> String {
        SOURCE.url(version)
    }

    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }

    fn catalog(_cache: &Path) -> Result<Vec<String>> {
        #[derive(Deserialize)]
        struct Latest {
            tag_name: String,
            draft: bool,
            prerelease: bool,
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
                    "Unexpected CH-UI release metadata URL",
                ));
            }
            let bytes = read_bounded(
                response,
                512 * 1024,
                Error::new("size", "CH-UI release metadata too large"),
            )
            .await?;
            let reported: Latest =
                serde_json::from_slice(&bytes).map_err(|err| Error::new("metadata", err))?;
            let version = reported
                .tag_name
                .strip_prefix('v')
                .filter(|version| Self::valid(version) && !reported.draft && !reported.prerelease)
                .ok_or_else(|| Error::new("source", "Expected a stable CH-UI release"))?;
            SOURCE.resolve(version, &bytes)?;
            Ok(vec![version.into()])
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
        download: &Path,
        staging: &tempfile::TempDir,
        _version: &str,
    ) -> Result<tempfile::TempDir> {
        ctx.ensure_active()?;
        let tree = tempfile::tempdir_in(staging.path())?;
        let destination = tree.path().join(Self::EXECUTABLE);
        fs::copy(download, &destination)?;
        fs::set_permissions(destination, fs::Permissions::from_mode(0o700))?;
        ctx.ensure_active()?;
        Ok(tree)
    }

    fn root(tree: &Path, _version: &str) -> PathBuf {
        tree.to_owned()
    }

    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        let bin = flyenv_core::files::checked_private_file(&root.join("ch-ui"), root)?;
        let mut command = Command::new(bin);
        command
            .env_clear()
            .env("HOME", root)
            .current_dir(root)
            .arg("version");
        let output = isolated_output(&mut command, Duration::from_secs(15), || {
            ctx.ensure_active().map_err(io::Error::other)
        });
        ctx.ensure_active()?;
        let output = output?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        if !output.status.success()
            || !stdout
                .split_whitespace()
                .any(|word| word.trim_start_matches('v') == version)
        {
            return Err(Error::new(
                "version",
                "CH-UI did not report the selected release",
            ));
        }
        Ok(())
    }
}
