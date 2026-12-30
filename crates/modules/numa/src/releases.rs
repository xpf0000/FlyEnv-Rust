//! Official Numa Unix releases and their exact packaged contents.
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

const FILES: [&str; 1] = ["numa"];
const MAX_EXPANDED_ARCHIVE: u64 = 192 * 1024 * 1024;
const SOURCE: Source = Source {
    app: "numa",
    repository: "razvandimescu/numa",
    tag_prefix: "v",
    filename: |_| {
        format!(
            "numa-{}-{}.tar.gz",
            std::env::consts::OS,
            std::env::consts::ARCH
        )
    },
};

#[derive(Default)]
pub(super) struct NumaRelease;

impl Publisher for NumaRelease {
    const BIN: &'static str = "numa";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tgz");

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
        check_entries(root, true)
    }
}

fn check_entries(root: &Path, installed: bool) -> Result<()> {
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name();
        let allowed = name
            .to_str()
            .is_some_and(|name| FILES.contains(&name) || (installed && name == RECEIPT));
        if !allowed || !entry.file_type()?.is_file() {
            return Err(Error::new(
                if installed { "ownership" } else { "archive" },
                format!("Unexpected Numa package entry: {}", entry.path().display()),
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
    fn release_pins_exact_native_asset_and_rejects_extra_files() -> Result<()> {
        let arch = std::env::consts::ARCH;
        let os = if cfg!(target_os = "linux") {
            "linux"
        } else {
            "macos"
        };
        assert_eq!(
            NumaRelease::url("0.25.4"),
            format!(
                "https://github.com/razvandimescu/numa/releases/download/v0.25.4/numa-{os}-{arch}.tar.gz"
            )
        );
        assert!(!NumaRelease::valid("../0.25.4"));
        let root = tempfile::tempdir()?;
        let root = root.path().canonicalize()?;
        let bin = root.join("numa");
        fs::write(&bin, [0u8; 16])?;
        check_entries(root.as_path(), false)?;
        fs::write(root.as_path().join("custom"), "user data")?;
        assert!(NumaRelease::check_removal(root.as_path()).is_err());
        Ok(())
    }
}
