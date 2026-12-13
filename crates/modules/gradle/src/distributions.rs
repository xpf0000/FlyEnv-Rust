use super::GradleModule;
use flyenv_core::{
    download::{
        InstallContext, Progress, github_release, managed_zip::Publisher, network, parse_sha256,
        read_bounded,
    },
    files::checked_private_file,
};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider};
use flyenv_platform::discovery::version_components;
use flyenv_shared::{Error, Result};
use reqwest::{Client, Response};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Default)]
pub(super) struct Gradle;

impl Publisher for Gradle {
    const BIN: &'static str = "gradle";
    const EXECUTABLE: &'static str = "bin/gradle";
    const MAX_PACKAGE: u64 = 192 * 1024 * 1024;
    const METADATA_SOURCE: &'static str = "https://services.gradle.org/distributions/";
    type Asset = String;

    fn url(version: &str) -> String {
        format!("{}gradle-{version}-bin.zip", Self::METADATA_SOURCE)
    }

    fn valid(version: &str) -> bool {
        version_components(version).is_some()
    }

    fn catalog(cache: &Path) -> Result<Vec<String>> {
        github_release::catalog_with_key(cache, Self::BIN, Self::url, version_components)
    }

    async fn verified_asset(&self, client: &Client, version: &str) -> Result<(String, String)> {
        let url = Self::url(version);
        let checksum = format!("{url}.sha256");
        let response = client
            .get(&checksum)
            .timeout(Duration::from_secs(30))
            .send()
            .await
            .map_err(network)?
            .error_for_status()
            .map_err(network)?;
        if response.url().as_str() != checksum
            && response.url().as_str()
                != checksum.replace("services.gradle.org/", "downloads.gradle.org/")
        {
            return Err(Error::new("source", "Unexpected Gradle checksum URL"));
        }
        let bytes = read_bounded(
            response,
            128,
            Error::new("size", "Gradle checksum too long"),
        )
        .await?;
        let hash = parse_sha256(&format!(
            "sha256:{}",
            String::from_utf8_lossy(&bytes).trim()
        ))?;
        Ok((url, hash))
    }

    async fn asset(client: &Client, url: String) -> Result<Response> {
        client
            .get(url)
            .timeout(Duration::from_secs(600))
            .send()
            .await
            .map_err(network)?
            .error_for_status()
            .map_err(network)
    }

    fn root(tree: &Path, version: &str) -> PathBuf {
        tree.join(Self::dirname(version))
    }

    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        // A JVM is a dependency of the version probe, not of archive installation.
        let bin = checked_private_file(&root.join(Self::EXECUTABLE), root)?;
        checked_private_file(
            &root.join(format!("lib/gradle-launcher-{version}.jar")),
            root,
        )?;
        fs::set_permissions(bin, fs::Permissions::from_mode(0o700))?;
        ctx.ensure_active()
    }
}

impl VersionProvider for GradleModule {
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
