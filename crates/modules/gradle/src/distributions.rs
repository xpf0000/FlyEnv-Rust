use super::GradleModule;
use flyenv_core::download::{Progress, github_release, managed_zip::Publisher};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider};
use flyenv_platform::discovery::version_components;
use flyenv_shared::{Error, Result};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct Gradle;

impl Publisher for Gradle {
    const CACHED_ARCHIVE_PROGRESS: bool = cfg!(target_os = "macos");
    const BIN: &'static str = "gradle";
    const EXECUTABLE: &'static str = "bin/gradle";
    const MAX_PACKAGE: u64 = 192 * 1024 * 1024;

    fn url(version: &str) -> String {
        format!("https://services.gradle.org/distributions/gradle-{version}-bin.zip")
    }

    fn valid(version: &str) -> bool {
        version_components(version).is_some()
    }

    fn catalog(cache: &Path) -> Result<Vec<String>> {
        github_release::catalog_with_key(cache, Self::BIN, Self::url, version_components)
    }

    fn root(tree: &Path, version: &str) -> PathBuf {
        tree.join(Self::dirname(version))
    }
}

impl VersionProvider for GradleModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.packages.catalog(&self.owner)
    }
    fn removal_identity(&self, version: &str) -> Result<Option<String>> {
        self.packages.removal_identity(&self.owner, version)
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
    fn uninstall(&self, _: &str) -> Result<()> {
        Err(Error::new(
            "ownership",
            "Confirm the selected Gradle installation",
        ))
    }
    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let Some(token) = identity.filter(|v| !v.is_empty()) else {
            return self.uninstall(version).map(|_| None);
        };
        self.packages.remove(
            &self.owner,
            &self.operation,
            version,
            Some(token),
            |_, _| Ok(()),
        )
    }
}
