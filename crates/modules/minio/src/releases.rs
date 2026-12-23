//! PGSTY MinIO macOS releases and their exact packaged contents.
use super::discovery::probe_in;
use flyenv_core::{
    download::{
        InstallContext,
        github_release::{self, Source},
        managed_zip::{Publisher, RECEIPT},
    },
    files::checked_private_file,
};
use flyenv_platform::command::isolated_output;
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_cancellable},
};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

const FILES: [&str; 3] = ["minio", "LICENSE", "README.md"];
const MAX_EXPANDED_ARCHIVE: u64 = 192 * 1024 * 1024;
const SOURCE: Source = Source {
    app: "minio",
    repository: "pgsty/silo",
    tag_prefix: "",
    filename: |tag| {
        if cfg!(target_arch = "aarch64") {
            format!("minio_{}_darwin_arm64.tar.gz", version(tag))
        } else {
            format!("minio_{}_darwin_amd64.tar.gz", version(tag))
        }
    },
};

#[derive(Default)]
pub(super) struct MinioRelease;

impl Publisher for MinioRelease {
    const BIN: &'static str = "minio";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");

    fn url(version: &str) -> String {
        SOURCE.url(&tag(version).unwrap_or_default())
    }

    fn catalog(root: &Path) -> Result<Vec<String>> {
        github_release::catalog_with_key(root, "minio", Self::url, sort_key)
    }

    fn valid(version: &str) -> bool {
        tag(version).is_some()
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

    fn verify(ctx: &InstallContext, root: &Path, _version: &str) -> Result<()> {
        let bin = checked_private_file(&root.join(Self::BIN), root)?;
        let home = tempfile::tempdir_in(root)?;
        let output = isolated_output(
            &mut probe_in(&bin, home.path()),
            Duration::from_secs(12),
            || ctx.ensure_active().map_err(io::Error::other),
        );
        ctx.ensure_active()?;
        if !output?.status.success() {
            return Err(Error::new("version", "MinIO version probe failed"));
        }
        Ok(())
    }

    fn check_removal(root: &Path) -> Result<()> {
        // managed_zip checks the original directory again after an atomic
        // move into private trash, where its basename is always "package".
        let name = root.file_name().and_then(|s| s.to_str()).unwrap_or("");
        let localized = name == "package"
            || name
                .strip_prefix("minio-")
                .is_some_and(|v| v >= "20260804000000.0.0");
        check_entries(root, true, localized)
    }
}

fn check_entries(root: &Path, installed: bool, localized: bool) -> Result<()> {
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name();
        let allowed = name.to_str().is_some_and(|name| {
            FILES.contains(&name)
                || (name == "README_ZH.md" && localized)
                || (installed && name == RECEIPT)
        });
        if !allowed || !entry.file_type()?.is_file() {
            return Err(Error::new(
                if installed { "ownership" } else { "archive" },
                format!("Unexpected MinIO package entry: {}", entry.path().display()),
            ));
        }
        checked_private_file(&entry.path(), root)?;
    }
    Ok(())
}

// The feed uses a fourteen-digit timestamp (larger than u32), while both
// the GitHub tag and the executable carry an ISO UTC timestamp.
fn tag(version: &str) -> Option<String> {
    let digits = version.strip_suffix(".0.0")?;
    if digits.len() != 14 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let date = chrono::NaiveDateTime::parse_from_str(digits, "%Y%m%d%H%M%S").ok()?;
    Some(date.format("RELEASE.%Y-%m-%dT%H-%M-%SZ").to_string())
}
fn version(tag: &str) -> String {
    let digits: String = tag.chars().filter(char::is_ascii_digit).collect();
    format!("{digits}.0.0")
}
fn sort_key(version: &str) -> Option<Vec<u32>> {
    tag(version)?;
    Some(vec![
        version[..8].parse().ok()?,
        version[8..14].parse().ok()?,
    ])
}

#[test]
fn timestamp_identifies_both_release_and_asset() {
    assert_eq!(
        tag("20260314120000.0.0").as_deref(),
        Some("RELEASE.2026-03-14T12-00-00Z")
    );
    assert!(sort_key("20260314120000.0.0") > sort_key("20260314095959.0.0"));
    assert!(
        MinioRelease::url("20260314120000.0.0")
            .contains("/RELEASE.2026-03-14T12-00-00Z/minio_20260314120000.0.0_darwin_")
    );
    for invalid in [
        "20260314120000.1.0",
        "20260314120000.0.0/..",
        "20260231120000.0.0",
        "20260618990000.0.0",
        "２０２６",
    ] {
        assert!(!MinioRelease::valid(invalid));
    }
}

#[cfg(test)]
mod probe_tests {
    use super::*;
    use flyenv_core::download::Transfer;
    use std::{
        os::unix::fs::PermissionsExt,
        sync::{Arc, mpsc},
        time::Duration,
    };

    #[test]
    fn failed_version_probe_is_rejected_without_matching_banner() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let bin = root.join(MinioRelease::BIN);
        fs::write(&bin, b"#!/bin/sh\nexit 1\n")?;
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
        let transfer = Arc::new(Transfer::default());
        let (sender, receiver) = mpsc::channel();
        let worker = root.clone();
        transfer.start("probe", &root.join("installed"), move |ctx| {
            sender
                .send(MinioRelease::verify(ctx, &worker, "20260314120000.0.0").map_err(|e| e.code))
                .unwrap();
            Ok(())
        })?;
        assert_eq!(receiver.recv().unwrap(), Err("version"));
        transfer.shutdown(Duration::from_secs(2))?;
        fs::write(&bin, b"#!/bin/sh\necho arbitrary\n")?;
        let transfer = Arc::new(Transfer::default());
        let (sender, receiver) = mpsc::channel();
        transfer.start("probe", &root.join("installed"), move |ctx| {
            sender
                .send(MinioRelease::verify(ctx, &root, "20260314120000.0.0").map_err(|e| e.code))
                .unwrap();
            Ok(())
        })?;
        assert_eq!(receiver.recv().unwrap(), Ok(()));
        transfer.shutdown(Duration::from_secs(2))?;
        Ok(())
    }
}
