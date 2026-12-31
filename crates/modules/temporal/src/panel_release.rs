use super::releases::require_native_executable;
use flyenv_core::download::{
    InstallContext, client,
    github_release::{self, GOOS, Source},
    managed_zip::Publisher,
    network, read_bounded, request_io,
};
use flyenv_platform::command::isolated_output;
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_cancellable},
};
use serde::Deserialize;
use std::{
    io,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

#[derive(Default)]
pub(super) struct PanelRelease;

// The UI uses the native architecture even on Windows ARM. The two main
// releases instead follow the desktop version API's Windows x86 selection.
const ARCH: &str = if cfg!(target_arch = "aarch64") {
    "arm64"
} else {
    "amd64"
};
const LATEST: &str = "https://api.github.com/repos/temporalio/ui-server/releases/latest";
const SOURCE: Source = Source {
    app: "temporal-ui",
    repository: "temporalio/ui-server",
    tag_prefix: "v",
    filename: |version| format!("ui-server_{version}_{GOOS}_{ARCH}.tar.gz"),
};

#[derive(Deserialize)]
struct Latest {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}

fn release_version(bytes: &[u8]) -> Result<String> {
    let release: Latest =
        serde_json::from_slice(bytes).map_err(|err| Error::new("metadata", err))?;
    let version = release
        .tag_name
        .trim()
        .strip_prefix('v')
        .filter(|version| PanelRelease::valid(version) && !release.draft && !release.prerelease)
        .ok_or_else(|| Error::new("source", "Expected a stable Temporal UI release"))?;
    let asset = (SOURCE.filename)(version);
    if !release
        .assets
        .iter()
        .any(|item| item.name == asset && item.browser_download_url.trim() == SOURCE.url(version))
    {
        return Err(Error::new(
            "source",
            format!("No matching Temporal UI release asset: {asset}"),
        ));
    }
    Ok(version.into())
}

impl Publisher for PanelRelease {
    const BIN: &'static str = "ui-server";
    #[cfg(windows)]
    const EXECUTABLE: &'static str = "ui-server.exe";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");
    const MAX_PACKAGE: u64 = 64 * 1024 * 1024;

    const CACHED_ARCHIVE_PROGRESS: bool = true;
    const NATIVE_DESKTOP_LAYOUT: bool = true;

    fn desktop_profile(module: &Path) -> Option<&Path> {
        module.parent()?.parent()
    }

    fn desktop_layout(version: &str) -> Option<(PathBuf, String)> {
        Some(("temporal-ui".into(), (SOURCE.filename)(version)))
    }

    fn url(version: &str) -> String {
        SOURCE.url(version)
    }

    fn valid(version: &str) -> bool {
        github_release::valid(version)
    }

    fn catalog(_cache: &Path) -> Result<Vec<String>> {
        if !cfg!(all(
            any(windows, target_os = "macos", target_os = "linux"),
            any(target_arch = "aarch64", target_arch = "x86_64")
        )) {
            return Err(Error::new(
                "platform",
                "Temporal UI requires macOS, Windows or Linux on x86_64 or ARM64",
            ));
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

    fn root(tree: &Path, version: &str) -> PathBuf {
        if tree.join(Self::EXECUTABLE).is_file() {
            return tree.to_owned();
        }
        tree.join((SOURCE.filename)(version).trim_end_matches(".tar.gz"))
    }

    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        let bin =
            flyenv_core::service_files::checked_private_file(&root.join(Self::EXECUTABLE), root)?;
        require_native_executable(&bin)?;
        super::document::ensure_file(&root.join("version.txt"), root, version)?;
        // Some UI releases do not support --version. The original installer
        // still publishes a usable ui-server and records its release tag.
        let _ = (|| -> Result<()> {
            let mut command = Command::new(bin);
            command
                .env_clear()
                .env("HOME", root)
                .current_dir(root)
                .arg("--version");
            #[cfg(windows)]
            flyenv_platform::process::service_environment(&mut command, root, root);
            let output = isolated_output(&mut command, Duration::from_secs(15), || {
                ctx.ensure_active().map_err(io::Error::other)
            })?;
            if !output.status.success()
                || String::from_utf8_lossy(&output.stdout).trim()
                    != format!("Temporal UI version {version}")
            {
                return Err(Error::new("version", "Temporal UI version probe failed"));
            }
            Ok(())
        })();
        ctx.ensure_active()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selected_asset_must_exist_and_match_the_release() {
        let version = "2.60.1";
        let asset = (SOURCE.filename)(version);
        let url = SOURCE.url(version);
        let release = |name: &str, url: &str| {
            let json = serde_json::json!({"tag_name":"v2.60.1", "draft":false, "prerelease":false,
                "assets":[{"name":name, "browser_download_url":url}]});
            release_version(json.to_string().as_bytes())
        };
        assert_eq!(release(&asset, &url).unwrap(), version);
        assert!(release("other.tar.gz", &url).is_err());
        assert!(release(&asset, "https://example.com/other").is_err());
    }
}
