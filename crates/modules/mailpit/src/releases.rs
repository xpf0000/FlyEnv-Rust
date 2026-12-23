//! Official Mailpit macOS releases and their exact packaged contents.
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

const FILES: [&str; 3] = ["mailpit", "LICENSE", "README.md"];
const MAX_EXPANDED_ARCHIVE: u64 = 192 * 1024 * 1024;
const SOURCE: Source = Source {
    app: "mailpit",
    repository: "axllent/mailpit",
    tag_prefix: "v",
    filename: |_| {
        if cfg!(target_arch = "aarch64") {
            "mailpit-darwin-arm64.tar.gz".into()
        } else {
            "mailpit-darwin-amd64.tar.gz".into()
        }
    },
};

#[derive(Default)]
pub(super) struct MailpitRelease;

impl Publisher for MailpitRelease {
    const BIN: &'static str = "mailpit";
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
                format!(
                    "Unexpected Mailpit package entry: {}",
                    entry.path().display()
                ),
            ));
        }
        checked_private_file(&entry.path(), root)?;
    }
    Ok(())
}
