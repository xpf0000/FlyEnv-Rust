//! Go's Static tab uses FlyEnv's platform feed. GVM has its own independent source.
use super::{GoModule, release, releases};
use flyenv_core::download::{Progress, github_release, managed_zip::Publisher};
use flyenv_module_api::{download::ReleaseInfo, module::VersionProvider};
use flyenv_shared::{Error, Result, archive::Format};
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct Go;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PreviousReceipt {
    version: String,
    filename: String,
    #[serde(default, rename = "sha256")]
    _digest: Option<String>,
}

impl Publisher for Go {
    const CACHED_ARCHIVE_PROGRESS: bool = cfg!(target_os = "macos");
    const BIN: &'static str = "go";
    const EXECUTABLE: &'static str = "bin/go";
    const INSTALL_MARKER: Option<&'static str> = Some("bin/gofmt");
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");
    const EXPANDED_LIMIT: Option<u64> = Some(512 * 1024 * 1024);
    fn valid(version: &str) -> bool {
        release(version).is_some() && releases::archive_suffix().is_some()
    }
    fn url(version: &str) -> String {
        format!(
            "https://go.dev/dl/go{version}{}",
            releases::archive_suffix().unwrap_or_default()
        )
    }
    fn sources(cache: &Path) -> Result<Vec<(String, String)>> {
        let mut rows = github_release::sourced_catalog(
            cache,
            "golang",
            |version, _, url| {
                (Self::valid(version) && Self::url(version) == url).then(|| version.to_owned())
            },
            None,
        )?;
        rows.sort_by_cached_key(|(version, _)| std::cmp::Reverse(release(version)));
        Ok(rows)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        Ok(Self::sources(cache)?
            .into_iter()
            .map(|(version, _)| version)
            .collect())
    }
    fn accepts_legacy_receipt(version: &str, text: &str) -> bool {
        serde_json::from_str::<PreviousReceipt>(text).is_ok_and(|receipt| {
            receipt.version == version
                && releases::archive_suffix()
                    .is_some_and(|suffix| receipt.filename == format!("go{version}{suffix}"))
        })
    }
    fn root(tree: &Path, _: &str) -> PathBuf {
        tree.join("go")
    }
}

impl VersionProvider for GoModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.packages.catalog(self.projects.owner())
    }
    fn removal_identity(&self, version: &str) -> Result<Option<String>> {
        self.packages
            .removal_identity(self.projects.owner(), version)
    }
    fn install(&self, version: &str) -> Result<Progress> {
        if !self.packages.listed(version)? {
            return Err(Error::new("catalog", "Refresh versions before installing"));
        }
        self.packages.install(self.projects.owner(), version)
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
            "Confirm the selected Go installation",
        ))
    }
    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        let Some(token) = identity.filter(|v| !v.is_empty() && Go::valid(version)) else {
            return self.uninstall(version).map(|_| None);
        };
        let bin = self
            .projects
            .root()
            .join(Go::DIRECTORY)
            .join(Go::dirname(version))
            .join(Go::EXECUTABLE);
        self.projects.with_runtime_idle(&bin, || {
            self.packages.remove(
                self.projects.owner(),
                &self.operation,
                version,
                Some(token),
                |_, _| Ok(()),
            )
        })
    }
}
