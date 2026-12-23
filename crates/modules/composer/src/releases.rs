//! FlyEnv's static macOS Composer releases are standalone PHARs.
use super::ComposerModule;
use flyenv_core::download::{
    InstallContext, Progress, github_release,
    managed_zip::{self, Publisher, RECEIPT},
};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider};
use flyenv_shared::{Error, Result, archive::Format};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

pub(super) type Packages = managed_zip::Packages<Composer>;
#[derive(Default)]
pub(super) struct Composer;

impl VersionProvider for ComposerModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.packages.catalog(&self.owner)
    }
    fn install(&self, version: &str) -> Result<Progress> {
        self.packages.install(&self.owner, version)
    }
    fn progress(&self) -> Result<Progress> {
        self.packages.transfer.snapshot()
    }
    fn cancel(&self) -> Result<Progress> {
        self.packages.transfer.cancel()
    }
    fn requires_delete_phrase(&self) -> bool {
        true
    }
    fn uninstall(&self, _version: &str) -> Result<()> {
        Err(Error::new(
            "ownership",
            "Confirm the current Composer installation",
        ))
    }
    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let identity =
            identity.ok_or_else(|| Error::new("ownership", "Refresh Composer before removal"))?;
        self.packages.remove(
            &self.owner,
            &self.operation,
            version,
            Some(identity),
            |_, _| Ok(()),
        )
    }
}

impl Publisher for Composer {
    const BIN: &'static str = "composer";
    const ARCHIVE: (Format, &'static str) = (Format::Zip, "phar");

    fn url(version: &str) -> String {
        format!("https://getcomposer.org/download/{version}/composer.phar")
    }
    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        github_release::catalog_for(cache, Self::BIN, Self::url)
    }
    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        _version: &str,
    ) -> Result<tempfile::TempDir> {
        ctx.ensure_active()?;
        let tree = tempfile::tempdir_in(staging.path())?;
        fs::copy(archive, tree.path().join(Self::EXECUTABLE))?;
        ctx.ensure_active()?;
        Ok(tree)
    }
    fn root(tree: &Path, _version: &str) -> PathBuf {
        tree.to_owned()
    }
    fn verify(_ctx: &InstallContext, root: &Path, _version: &str) -> Result<()> {
        fs::set_permissions(
            root.join(Self::EXECUTABLE),
            fs::Permissions::from_mode(0o700),
        )?;
        Ok(())
    }
    fn check_removal(root: &Path) -> Result<()> {
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            if !matches!(entry.file_name().to_str(), Some(Self::BIN | RECEIPT))
                || !entry.file_type()?.is_file()
            {
                return Err(Error::new(
                    "ownership",
                    format!(
                        "Preserve the unrecognized file at {}",
                        entry.path().display()
                    ),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
