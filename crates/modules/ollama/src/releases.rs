//! Official Ollama macOS releases and their exact packaged contents.
use super::discovery::{parse_version, probe_in, version_key};
use flyenv_core::{
    download::{
        InstallContext,
        github_release::{self, Pins, Source},
        managed_zip::{Publisher, RECEIPT},
    },
    files::checked_private_file,
};
use flyenv_platform::command::isolated_output;
use flyenv_shared::{Error, Result, archive::Format};
use reqwest::{Client, Response};
use std::{
    io,
    path::{Path, PathBuf},
    time::Duration,
};

const SOURCE: Source = Source {
    app: "ollama",
    repository: "ollama/ollama",
    tag_prefix: "v",
    filename: |_| "ollama-darwin.tgz".into(),
};

#[derive(Default)]
pub(super) struct OllamaRelease(Pins);

impl Publisher for OllamaRelease {
    const BIN: &'static str = "ollama";
    const MAX_PACKAGE: u64 = 512 * 1024 * 1024;
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tgz");
    const METADATA_SOURCE: &'static str = "Ollama GitHub asset digest";
    type Asset = u64;

    fn url(version: &str) -> String {
        SOURCE.url(version)
    }

    fn catalog(root: &Path) -> Result<Vec<String>> {
        github_release::catalog_matching(root, SOURCE.app, version_key, official_url)
    }

    fn valid(version: &str) -> bool {
        version_key(version).is_some()
            && version
                .split_once("-rc")
                .map_or(version, |(v, _)| v)
                .split('.')
                .count()
                == 3
    }

    async fn verified_asset(&self, client: &Client, version: &str) -> Result<(u64, String)> {
        if !Self::valid(version) {
            return Err(Error::new("version", "Invalid Ollama release version"));
        }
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
        super::archive::unpack(archive, staging, || ctx.ensure_active())
    }

    fn root(tree: &Path, _version: &str) -> PathBuf {
        tree.to_owned()
    }

    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        let bin = checked_private_file(&root.join(Self::BIN), root)?;
        super::archive::identity(root)?;
        let (_work, mut command) = probe_in(&bin, root)?;
        let output = isolated_output(&mut command, Duration::from_secs(12), || {
            ctx.ensure_active().map_err(io::Error::other)
        });
        ctx.ensure_active()?;
        if parse_version(output?)? != version {
            return Err(Error::new(
                "version",
                "Executable does not report the selected Ollama release",
            ));
        }
        Ok(())
    }

    fn prepare(ctx: &InstallContext, bin: &Path, _cache: &Path) -> Result<Option<String>> {
        ctx.ensure_active()?;
        let directory = bin
            .parent()
            .ok_or_else(|| Error::new("path", "Missing Ollama directory"))?;
        super::archive::identity(directory).map(Some)
    }

    fn check_resources(root: &Path, expected: Option<&str>) -> Result<()> {
        checked_private_file(&root.join(RECEIPT), root)?;
        if Some(super::archive::identity(root)?.as_str()) != expected {
            return Err(Error::new(
                "ownership",
                "Ollama installation changed. Preserve the installation and model files.",
            ));
        }
        Ok(())
    }
}

// The only macOS CLI archive published by this source is ollama-darwin.tgz.
// Query parameters are not part of the cache extension or the asset identity.
fn official_url(version: &str, url: &str) -> bool {
    let path = url.split(['?', '#']).next().unwrap_or_default();
    OllamaRelease::valid(version) && path == OllamaRelease::url(version)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn only_accepts_the_official_cli_for_the_selected_tag() {
        let url = "https://github.com/ollama/ollama/releases/download/v0.40.23-rc0/ollama-darwin.tgz?download=1";
        assert!(official_url("0.40.23-rc0", url));
        assert!(!official_url("0.40.23", url));
        assert!(!official_url(
            "0.40.23-rc0",
            &url.replace("github.com", "example.com")
        ));
        assert!(!OllamaRelease::valid("../0.35.1"));
    }

    #[test]
    #[ignore = "Requires a previously verified official macOS distribution"]
    fn isolated_official_archive() -> Result<()> {
        let src = std::env::var_os("FLYENV_OLLAMA_ARCHIVE").unwrap();
        let staging = tempfile::tempdir()?;
        let tree = super::super::archive::unpack(Path::new(&src), &staging, || Ok(()))?;
        let root = tree.path();
        let (private, mut command) = probe_in(&root.join("ollama"), root)?;
        let output = isolated_output(&mut command, Duration::from_secs(12), || Ok(()))?;
        drop(private);
        assert_eq!(parse_version(output)?, "0.35.1");
        assert!(root.join("llama-server").is_file());
        assert!(root.join("libggml.dylib").is_file());
        assert!(root.join("mlx_metal_v3/mlx.metallib").is_file());
        let id = super::super::archive::identity(root)?;
        fs::write(root.join(RECEIPT), "receipt")?;
        OllamaRelease::check_resources(root, Some(&id))?;
        fs::write(root.join("model"), "must be preserved")?;
        assert!(OllamaRelease::check_resources(root, Some(&id)).is_err());
        Ok(())
    }
}
