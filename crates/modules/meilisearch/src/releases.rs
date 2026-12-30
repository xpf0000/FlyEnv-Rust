//! Upstream publishes one executable. The archive remains in the download cache.
use flyenv_core::download::{
    InstallContext, github_release,
    managed_zip::{Publisher, RECEIPT},
};
use flyenv_platform::command::isolated_output;
use flyenv_shared::{Error, Result, archive::Format};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Default)]
pub(super) struct Release;

const TARGET: &str = match (cfg!(target_os = "macos"), cfg!(target_arch = "aarch64")) {
    (true, true) => "macos-apple-silicon",
    (true, false) => "macos-amd64",
    (false, true) => "linux-aarch64",
    (false, false) => "linux-amd64",
};

impl Publisher for Release {
    const BIN: &'static str = "meilisearch";
    const CACHED_ARCHIVE_PROGRESS: bool = true;
    const ARCHIVE: (Format, &'static str) = (Format::Zip, "");

    fn url(version: &str) -> String {
        format!(
            "https://github.com/meilisearch/meilisearch/releases/download/v{version}/meilisearch-{TARGET}"
        )
    }
    fn catalog(root: &Path) -> Result<Vec<String>> {
        github_release::catalog_for(root, Self::BIN, Self::url)
    }
    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }
    fn desktop_layout(version: &str) -> Option<(PathBuf, String)> {
        Some((Self::dirname(version).into(), Self::dirname(version)))
    }
    fn root(tree: &Path, _version: &str) -> PathBuf {
        tree.to_owned()
    }
    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        _version: &str,
    ) -> Result<tempfile::TempDir> {
        ctx.ensure_active()?;
        let tree = tempfile::tempdir_in(staging.path())?;
        fs::copy(archive, tree.path().join(Self::BIN))?;
        ctx.ensure_active()?;
        Ok(tree)
    }
    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        let mut cmd = super::discovery::probe(&root.join(Self::BIN), root);
        let result = isolated_output(&mut cmd, Duration::from_secs(5), || {
            ctx.ensure_active().map_err(io::Error::other)
        });
        ctx.ensure_active()?;
        if super::discovery::release_version(&result?)? != version {
            return Err(Error::new(
                "version",
                "The Meilisearch binary does not match the release",
            ));
        }
        Ok(())
    }
    fn check_removal(dir: &Path) -> Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            if !entry.file_type()?.is_file()
                || !matches!(entry.file_name().to_str(), Some(Self::BIN | RECEIPT))
            {
                return Err(Error::new("ownership", entry.path().display()));
            }
        }
        Ok(())
    }
}
