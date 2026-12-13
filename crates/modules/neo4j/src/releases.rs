//! Only the official Neo4j Community macOS/Unix archive in the original feed.
use flyenv_core::{
    download::{
        InstallContext, github_release, managed_zip::Publisher, network, parse_sha256, read_bounded,
    },
    files::checked_private_file,
};
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_cancellable},
};
use reqwest::{Client, Response};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Default)]
pub(super) struct Community;

const ORIGIN: &str = "https://dist.neo4j.org";
const MAX_EXPANDED_RELEASE: u64 = 768 * 1024 * 1024;

impl Publisher for Community {
    const BIN: &'static str = "neo4j";
    const EXECUTABLE: &'static str = "bin/neo4j";
    const MAX_PACKAGE: u64 = 384 * 1024 * 1024;
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");
    const METADATA_SOURCE: &'static str = "Neo4j Community release SHA-256";
    type Asset = String;

    fn url(version: &str) -> String {
        format!("{ORIGIN}/neo4j-community-{version}-unix.tar.gz")
    }

    fn valid(version: &str) -> bool {
        github_release::valid(version) && !super::policy::java_majors(version).is_empty()
    }

    fn catalog(cache: &Path) -> Result<Vec<String>> {
        github_release::catalog_for(cache, Self::BIN, Self::url)
    }

    async fn verified_asset(
        &self,
        client: &Client,
        version: &str,
    ) -> Result<(Self::Asset, String)> {
        if !Self::valid(version) {
            return Err(Error::new("version", "Unsupported Neo4j Community release"));
        }
        let archive = Self::url(version);
        let checksum = format!("{archive}.sha256");
        let response = client
            .get(&checksum)
            .timeout(Duration::from_secs(30))
            .send()
            .await
            .map_err(network)?
            .error_for_status()
            .map_err(network)?;
        if response.url().as_str() != checksum {
            return Err(Error::new(
                "source",
                "Unexpected Neo4j release checksum URL",
            ));
        }
        let data = read_bounded(
            response,
            1024,
            Error::new("size", "Neo4j checksum is too large"),
        )
        .await?;
        let value = std::str::from_utf8(&data)
            .map_err(|err| Error::new("checksum", err))?
            .trim();
        Ok((archive, parse_sha256(&format!("sha256:{value}"))?))
    }

    async fn asset(client: &Client, archive: String) -> Result<Response> {
        let response = client
            .get(&archive)
            .send()
            .await
            .map_err(network)?
            .error_for_status()
            .map_err(network)?;
        if response.url().as_str() != archive {
            return Err(Error::new(
                "source",
                "Unexpected Neo4j community release URL",
            ));
        }
        Ok(response)
    }

    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        _version: &str,
    ) -> Result<tempfile::TempDir> {
        unpack_cancellable(
            archive,
            staging,
            Format::TarGz,
            MAX_EXPANDED_RELEASE,
            || ctx.ensure_active(),
        )
    }

    fn root(tree: &Path, version: &str) -> PathBuf {
        tree.join(format!("neo4j-community-{version}"))
    }

    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        let launcher = checked_private_file(&root.join(Self::EXECUTABLE), root)?;
        fs::set_permissions(launcher, fs::Permissions::from_mode(0o755))?;
        checked_private_file(&root.join("bin/neo4j-admin"), root)?;
        checked_private_file(&root.join("conf/neo4j.conf"), root)?;
        checked_private_file(&root.join(format!("lib/neo4j-{version}.jar")), root)?;
        ctx.ensure_active()
    }
}
