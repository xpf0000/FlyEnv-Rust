//! Maven publishes both active CDN versions and releases in the Apache archive.
use super::{MavenModule, release_order};
use flyenv_core::download::{Progress, github_release, managed_zip::Publisher};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider};
use flyenv_shared::{Error, Result, archive::Format};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct Maven;

fn url(version: &str, host: &str) -> String {
    let major = version.split('.').next().unwrap_or_default();
    format!(
        "https://{host}/maven/maven-{major}/{version}/binaries/apache-maven-{version}-bin.tar.gz"
    )
}

fn identify(version: &str, _: Option<&str>, received: &str) -> Option<String> {
    (Maven::valid(version) && Maven::accepts_url(version, received)).then(|| version.to_owned())
}

impl Publisher for Maven {
    const CACHED_ARCHIVE_PROGRESS: bool = cfg!(target_os = "macos");
    const BIN: &'static str = "maven";
    const EXECUTABLE: &'static str = "bin/mvn";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");
    fn extract(
        ctx: &flyenv_core::download::InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        version: &str,
    ) -> Result<tempfile::TempDir> {
        // The official 3.9.16 distribution includes lib/jansi-native/ twice.
        flyenv_shared::archive::unpack_targz_with_repeated_directory(
            archive,
            staging,
            512 * 1024 * 1024,
            &Path::new(&format!("apache-maven-{version}")).join("lib/jansi-native"),
            || ctx.ensure_active(),
        )
    }
    fn valid(version: &str) -> bool {
        version.len() <= 64
            && release_order(version).is_some()
            && version
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
    }
    fn url(version: &str) -> String {
        url(version, "dlcdn.apache.org")
    }
    fn accepts_url(version: &str, received: &str) -> bool {
        received == Self::url(version) || received == url(version, "archive.apache.org/dist")
    }
    fn sources(cache: &Path) -> Result<Vec<(String, String)>> {
        github_release::sourced_catalog(cache, Self::BIN, identify, None)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        Ok(Self::sources(cache)?
            .into_iter()
            .map(|(key, _)| key)
            .collect())
    }
    fn root(tree: &Path, version: &str) -> PathBuf {
        tree.join(format!("apache-maven-{version}"))
    }
}

impl VersionProvider for MavenModule {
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
            "Confirm the selected Maven installation",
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maven_releases_cannot_substitute_a_different_version_or_host() {
        let version = "4.0.0-rc-7";
        assert_eq!(
            identify(version, None, &Maven::url(version)).as_deref(),
            Some(version)
        );
        assert_eq!(
            identify("3.8.9", None, &url("3.8.9", "archive.apache.org/dist")).as_deref(),
            Some("3.8.9")
        );
        assert!(identify("3.8.9", None, &Maven::url(version)).is_none());
        assert!(identify(version, None, &url(version, "example.invalid")).is_none());
        assert!(!Maven::valid("../3.8.9"));
    }
}
