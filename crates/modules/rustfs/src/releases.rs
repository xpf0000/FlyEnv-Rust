//! Official RustFS macOS packages and their full executable versions.
use flyenv_core::{
    download::{
        InstallContext,
        github_release::{self, Pins, Source},
        managed_zip::{Publisher, RECEIPT},
    },
    files::checked_private_file,
};
use flyenv_platform::command::isolated_output;
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_cancellable},
};
use reqwest::{Client, Response};
use std::{
    fs::{self, File},
    io::{self, Read},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
    time::Duration,
};

const SOURCE: Source = Source {
    app: "rustfs",
    repository: "rustfs/rustfs",
    tag_prefix: "",
    filename: |_| asset_filename(std::env::consts::ARCH),
};
// The 1.1.0-preview.1 archive expands to 889,691,208 bytes.
const MAX_EXPANDED_ARCHIVE: u64 = 1024 * 1024 * 1024;

fn asset_filename(arch: &str) -> String {
    format!("rustfs-macos-{arch}-latest.zip")
}

#[derive(Default)]
pub(super) struct RustFsRelease(Pins);

impl Publisher for RustFsRelease {
    const BIN: &'static str = "rustfs";
    const MAX_PACKAGE: u64 = 384 * 1024 * 1024;
    const METADATA_SOURCE: &'static str = "RustFS GitHub release asset digest";
    type Asset = u64;

    fn url(version: &str) -> String {
        SOURCE.url(version)
    }

    fn catalog(root: &Path) -> Result<Vec<String>> {
        github_release::catalog_with_key(root, SOURCE.app, Self::url, version_key)
    }

    fn valid(version: &str) -> bool {
        version_key(version).is_some()
    }

    async fn verified_asset(&self, client: &Client, version: &str) -> Result<(u64, String)> {
        if !Self::valid(version) {
            return Err(Error::new("version", "Invalid RustFS release version"));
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
        unpack_cancellable(archive, staging, Format::Zip, MAX_EXPANDED_ARCHIVE, || {
            ctx.ensure_active()
        })
    }

    fn root(tree: &Path, _version: &str) -> PathBuf {
        tree.to_path_buf()
    }

    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        check_entries(root, false)?;
        let bin = checked_private_file(&root.join(Self::BIN), root)?;
        require_macos_executable(&bin)?;
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
        let work = tempfile::tempdir_in(root)?;
        let output = isolated_output(
            &mut probe(&bin, work.path()),
            Duration::from_secs(12),
            || ctx.ensure_active().map_err(io::Error::other),
        );
        ctx.ensure_active()?;
        if parse_version(output?)? != version {
            return Err(Error::new(
                "version",
                "Executable does not report the selected RustFS release",
            ));
        }
        work.close()?;
        check_entries(root, false)
    }

    fn check_removal(root: &Path) -> Result<()> {
        check_entries(root, true)
    }
}

fn check_entries(root: &Path, installed: bool) -> Result<()> {
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name();
        if !entry.file_type()?.is_file()
            || !(name == RustFsRelease::BIN || installed && name == RECEIPT)
        {
            return Err(Error::new(
                if installed { "ownership" } else { "archive" },
                format!(
                    "Unexpected RustFS package entry: {}",
                    entry.path().display()
                ),
            ));
        }
        checked_private_file(&entry.path(), root)?;
    }
    Ok(())
}

fn require_macos_executable(bin: &Path) -> Result<()> {
    let mut header = [0; 16];
    let cpu = match std::env::consts::ARCH {
        "aarch64" => [0x0c, 0, 0, 1],
        "x86_64" => [0x07, 0, 0, 1],
        _ => return Err(Error::new("version", "Unsupported RustFS architecture")),
    };
    if File::open(bin)?.read_exact(&mut header).is_err()
        || header[..4] != [0xcf, 0xfa, 0xed, 0xfe]
        || header[4..8] != cpu
        || header[12..16] != [2, 0, 0, 0]
    {
        return Err(Error::new(
            "version",
            "RustFS package must contain a macOS executable for this architecture",
        ));
    }
    Ok(())
}

/// The caller owns and retains the private working directory for the probe.
pub(super) fn probe(bin: &Path, work: &Path) -> Command {
    let mut command = Command::new(bin);
    command
        .arg("--version")
        .current_dir(work)
        .env_clear()
        .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
        .env("HOME", work)
        .env("TMPDIR", work);
    command
}

pub(super) fn parse_version(output: Output) -> Result<String> {
    if output.status.success()
        && let Some(version) = output.stdout.split(|&byte| byte == b'\n').next()
        && let Ok(line) = std::str::from_utf8(version)
        && let Some(version) = line.trim_end_matches('\r').strip_prefix("rustfs ")
        && version_key(version).is_some()
    {
        return Ok(version.to_owned());
    }
    Err(Error::new(
        "version",
        "Expected a valid RustFS version banner",
    ))
}

fn number(value: &str) -> Option<u32> {
    if value.starts_with('0') && value.len() != 1
        || !value.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    value.parse().ok()
}

/// Retain the full version while sorting a preview before the release it previews.
pub(super) fn version_key(version: &str) -> Option<Vec<u32>> {
    let (base, suffix) = version.split_once('-').unwrap_or((version, ""));
    let mut pieces = base.split('.');
    let mut key = vec![
        number(pieces.next()?)?,
        number(pieces.next()?)?,
        number(pieces.next()?)?,
    ];
    if pieces.next().is_some() {
        return None;
    }
    if base == version {
        key.push(4);
        return Some(key);
    }
    let (stage, iteration) = suffix.split_once('.')?;
    let stage = match stage {
        "alpha" => 0,
        "beta" => 1,
        "rc" => 2,
        "preview" => 3,
        _ => return None,
    };
    key.push(stage);
    match iteration.split_once("-preview.") {
        Some((series, preview)) if stage < 3 => {
            key.extend([number(series)?, 0, number(preview)?]);
        }
        _ => key.extend([number(iteration)?, 1]),
    }
    Some(key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::{fs::symlink, process::ExitStatusExt};

    #[test]
    fn release_order_and_labels_preserve_compound_prereleases() {
        let sorted = [
            "1.0.0-alpha.99",
            "1.0.0-beta.9",
            "1.0.0-beta.10-preview.1",
            "1.0.0-beta.10-preview.2",
            "1.0.0-beta.10",
            "1.0.0-rc.2-preview.1",
            "1.0.0-rc.2",
            "1.0.0-preview.1",
            "1.0.0",
            "1.0.7",
            "1.1.0-preview.1",
        ];
        for pair in sorted.windows(2) {
            assert!(version_key(pair[0]).unwrap() < version_key(pair[1]).unwrap());
        }
        for other in [
            "v1.0.7",
            "1.0",
            "1.0.00",
            "1.0.+7",
            "1.0.7-",
            "1.0.7/other",
            "1.0.0-beta.010",
            "1.0.0-preview.1-preview.2",
            "1.0.0-rc.2-preview.x",
        ] {
            assert!(version_key(other).is_none(), "{other}");
        }
        assert_eq!(asset_filename("aarch64"), "rustfs-macos-aarch64-latest.zip");
        assert_eq!(asset_filename("x86_64"), "rustfs-macos-x86_64-latest.zip");
        assert_eq!(
            SOURCE.url("1.0.0-beta.10-preview.1"),
            format!(
                "https://github.com/rustfs/rustfs/releases/download/1.0.0-beta.10-preview.1/{}",
                asset_filename(std::env::consts::ARCH)
            )
        );
    }

    #[test]
    fn banner_uses_first_stdout_line_and_successful_exit() {
        let output = |status, text: &str| Output {
            status: std::process::ExitStatus::from_raw(status),
            stdout: text.as_bytes().to_vec(),
            stderr: b"rustfs 1.0.7\n".to_vec(),
        };
        for version in ["1.0.7", "1.1.0-preview.1", "1.0.0-beta.10-preview.1"] {
            let banner = format!("rustfs {version}\nbuild os     : macos\n");
            assert_eq!(parse_version(output(0, &banner)).unwrap(), version);
        }
        for other in [
            "",
            "fake rustfs 1.0.7\n",
            "\nrustfs 1.0.7\n",
            "rustfs 1.0.7 extra\n",
        ] {
            assert!(parse_version(output(0, other)).is_err());
        }
        assert!(parse_version(output(1 << 8, "rustfs 1.0.7\n")).is_err());
    }

    #[test]
    fn package_check_protects_extra_resources_and_links() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let bin = root.join(RustFsRelease::BIN);
        fs::write(&bin, b"rustfs executable fixture").unwrap();
        let receipt = root.join(RECEIPT);
        fs::write(&receipt, b"receipt fixture").unwrap();
        assert!(check_entries(&root, false).is_err());
        assert!(check_entries(&root, true).is_ok());
        let volume = root.join("data");
        fs::create_dir(&volume).unwrap();
        assert_eq!(check_entries(&root, true).unwrap_err().code, "ownership");
        fs::remove_dir(&volume).unwrap();
        fs::remove_file(&receipt).unwrap();
        symlink(&bin, &receipt).unwrap();
        assert_eq!(check_entries(&root, true).unwrap_err().code, "ownership");
    }
}
