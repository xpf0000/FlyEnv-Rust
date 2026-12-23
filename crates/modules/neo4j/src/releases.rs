//! Only the official Neo4j Community macOS/Unix archive in the original feed.
use flyenv_core::download::{InstallContext, github_release, managed_zip::Publisher};
use flyenv_shared::{
    Result,
    archive::{Format, unpack_cancellable},
};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct Community;

const ORIGIN: &str = "https://dist.neo4j.org";
const MAX_EXPANDED_RELEASE: u64 = 768 * 1024 * 1024;

impl Publisher for Community {
    const BIN: &'static str = "neo4j";
    const EXECUTABLE: &'static str = "bin/neo4j";
    const MAX_PACKAGE: u64 = 384 * 1024 * 1024;
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");

    fn url(version: &str) -> String {
        format!("{ORIGIN}/neo4j-community-{version}-unix.tar.gz")
    }

    fn valid(version: &str) -> bool {
        github_release::valid(version) && !super::policy::java_majors(version).is_empty()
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
}
