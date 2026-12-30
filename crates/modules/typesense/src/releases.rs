//! The server's upstream release identifier has two numeric components.
use flyenv_core::download::{
    github_release,
    managed_zip::{Publisher, RECEIPT},
};
use flyenv_platform::discovery::version_components;
use flyenv_shared::{Error, Result, archive::Format};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub(super) struct Release;

const ARCH: &str = if cfg!(target_arch = "aarch64") {
    "arm64"
} else {
    "amd64"
};
const OS: &str = if cfg!(target_os = "macos") {
    "darwin"
} else {
    "linux"
};

fn version_key(version: &str) -> Option<Vec<u32>> {
    version_components(version)
        .filter(|nums| nums.len() == 2 && format!("{}.{}", nums[0], nums[1]) == version)
}

impl Publisher for Release {
    const BIN: &'static str = "typesense";
    const EXECUTABLE: &'static str = "typesense-server";
    const CACHED_ARCHIVE_PROGRESS: bool = true;
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");
    const EXPANDED_LIMIT: Option<u64> = Some(512 * 1024 * 1024);

    fn url(version: &str) -> String {
        format!(
            "https://dl.typesense.org/releases/{version}/typesense-server-{version}-{OS}-{ARCH}.tar.gz"
        )
    }
    fn catalog(root: &Path) -> Result<Vec<String>> {
        github_release::catalog_with_key(root, Self::BIN, Self::url, version_key)
    }
    fn valid(version: &str) -> bool {
        version_key(version).is_some()
    }
    fn desktop_layout(version: &str) -> Option<(PathBuf, String)> {
        Some((
            Path::new(Self::BIN).join(version),
            format!("typesense-{version}.tar.gz"),
        ))
    }
    fn root(tree: &Path, _version: &str) -> PathBuf {
        let mut entries = fs::read_dir(tree).into_iter().flatten();
        if let Some(Ok(first)) = entries.next()
            && first.path().is_dir()
            && entries.next().is_none()
        {
            return first.path();
        }
        tree.to_owned()
    }

    fn check_removal(dir: &Path) -> Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            if !entry.file_type()?.is_file()
                || !matches!(
                    entry.file_name().to_str(),
                    Some(Self::EXECUTABLE | "typesense-server.md5.txt" | RECEIPT)
                )
            {
                return Err(Error::new("ownership", entry.path().display()));
            }
        }
        Ok(())
    }
}

#[test]
fn two_component_versions_only() {
    assert!(Release::valid("29.1") && Release::valid("30.2"));
    for v in ["0", "01.01", "30.", "30.2.0", "../../30.2", "30.2-rc"] {
        assert!(!Release::valid(v));
    }
}
