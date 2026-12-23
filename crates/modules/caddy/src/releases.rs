//! Official Caddy macOS releases and their exact packaged contents.
use flyenv_core::{
    download::{
        InstallContext,
        github_release::{self, Source},
        managed_zip::{Publisher, RECEIPT},
    },
    files::checked_private_file,
};
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_cancellable},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

const FILES: [&str; 3] = ["caddy", "LICENSE", "README.md"];
const MAX_EXPANDED_ARCHIVE: u64 = 192 * 1024 * 1024;
const SOURCE: Source = Source {
    app: "caddy",
    repository: "caddyserver/caddy",
    tag_prefix: "v",
    filename: |version| {
        let arch = if cfg!(target_arch = "aarch64") {
            "arm64"
        } else {
            "amd64"
        };
        format!("caddy_{version}_mac_{arch}.tar.gz")
    },
};

#[derive(Default)]
pub(super) struct CaddyRelease;

impl Publisher for CaddyRelease {
    const BIN: &'static str = "caddy";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");

    fn url(version: &str) -> String {
        SOURCE.url(version)
    }

    fn catalog(root: &Path) -> Result<Vec<String>> {
        SOURCE.catalog(root)
    }

    fn valid(version: &str) -> bool {
        github_release::valid(version)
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
            MAX_EXPANDED_ARCHIVE,
            || ctx.ensure_active(),
        )
    }

    fn root(tree: &Path, _version: &str) -> PathBuf {
        tree.to_owned()
    }

    fn check_removal(root: &Path) -> Result<()> {
        check_entries(root)
    }
}

fn check_entries(root: &Path) -> Result<()> {
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name();
        let allowed = name
            .to_str()
            .is_some_and(|name| FILES.contains(&name) || name == RECEIPT);
        if !allowed || !entry.file_type()?.is_file() {
            return Err(Error::new(
                "ownership",
                format!("Unexpected Caddy package entry: {}", entry.path().display()),
            ));
        }
        checked_private_file(&entry.path(), root)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feed_is_architecture_bound_and_removal_refuses_foreign_files() -> Result<()> {
        let data = |url: String| {
            serde_json::json!({"code":200,"data":[
                {"version":"2.9.1","url":SOURCE.url("2.9.1")},
                {"version":"2.11.9","url":url}
            ]})
            .to_string()
        };
        let url = SOURCE.url("2.11.9");
        assert_eq!(
            SOURCE.versions(data(url.clone()).as_bytes())?,
            ["2.11.9", "2.9.1"]
        );
        assert!(
            SOURCE
                .versions(data(url.replace("_mac_", "_linux_")).as_bytes())
                .is_err()
        );
        assert!(
            SOURCE
                .versions(data(url.replace("github.com", "example.org")).as_bytes())
                .is_err()
        );
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().canonicalize()?;
        fs::write(root.join("caddy"), b"not an executable")?;
        fs::write(root.join("Caddyfile"), b"user document")?;
        assert_eq!(
            CaddyRelease::check_removal(&root).unwrap_err().code,
            "ownership"
        );
        assert_eq!(fs::read(root.join("Caddyfile"))?, b"user document");
        Ok(())
    }
}
