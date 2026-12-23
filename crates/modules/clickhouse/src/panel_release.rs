use flyenv_core::download::{
    InstallContext, client,
    github_release::{self, Source},
    managed_zip::Publisher,
    network, read_bounded, request_io,
};
use flyenv_shared::{Error, Result, archive::Format};
use serde::Deserialize;
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Default)]
pub(super) struct PanelRelease;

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
            Ok(vec![version.into()])
        })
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
}
