//! Official ZincSearch macOS releases and their exact packaged contents.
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
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_cancellable},
};
use reqwest::{Client, Response};
use std::{
    fs,
    io::{self, Read},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::Duration,
};

const ARCH: &str = if cfg!(target_arch = "aarch64") {
    "arm64"
} else {
    "x86_64"
};
const FILES: [&str; 3] = ["zincsearch", "LICENSE", "README.md"];
const MAX_EXPANDED_ARCHIVE: u64 = 192 * 1024 * 1024;
const SOURCE: Source = Source {
    app: "zincsearch",
    repository: "zincsearch/zincsearch",
    tag_prefix: "v",
    filename: |version| asset_filename(version, ARCH),
};

fn asset_filename(version: &str, architecture: &str) -> String {
    let system = if version
        .strip_prefix("0.4.")
        .and_then(|patch| patch.parse::<u32>().ok())
        .is_some_and(|patch| patch < 9)
    {
        "Darwin"
    } else {
        "darwin"
    };
    format!("zincsearch_{version}_{system}_{architecture}.tar.gz")
}

#[derive(Default)]
pub(super) struct ZincRelease(Pins);

impl Publisher for ZincRelease {
    const BIN: &'static str = "zincsearch";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");
    const METADATA_SOURCE: &'static str =
        "ZincSearch GitHub asset digest or official checksums.txt";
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
            return Err(Error::new("version", "Invalid ZincSearch release version"));
        }
        if version.starts_with("0.4.") {
            SOURCE
                .verified_asset_with_checksums(&self.0, client, version, "checksums.txt")
                .await
        } else {
            SOURCE.verified_asset(&self.0, client, version).await
        }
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
        unpack_cancellable(
            archive,
            staging,
            Format::TarGz,
            MAX_EXPANDED_ARCHIVE,
            || ctx.ensure_active(),
        )
    }

    fn root(tree: &Path, _version: &str) -> PathBuf {
        package_root(tree).unwrap_or_else(|_| tree.to_owned())
    }

    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        check_entries(root, false)?;
        for file in FILES {
            checked_private_file(&root.join(file), root)?;
        }
        let bin = root.join(Self::BIN);
        require_macos_executable(&bin)?;
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
        let (_work, mut command) = probe_in(&bin, root)?;
        let output = isolated_output(&mut command, Duration::from_secs(12), || {
            ctx.ensure_active().map_err(io::Error::other)
        });
        ctx.ensure_active()?;
        if parse_version(output?)? != version {
            return Err(Error::new(
                "version",
                "Executable does not report the selected ZincSearch release",
            ));
        }
        Ok(())
    }

    fn check_removal(root: &Path) -> Result<()> {
        check_entries(root, true)
    }
}

fn package_root(tree: &Path) -> Result<PathBuf> {
    let mut entries = fs::read_dir(tree)?;
    if let Some(entry) = entries.next().transpose()?
        && entry.file_type()?.is_dir()
        && entries.next().is_none()
    {
        return Ok(entry.path());
    }
    Ok(tree.to_owned())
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
                    "Unexpected ZincSearch package entry: {}",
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
    fs::File::open(bin)?.read_exact(&mut header)?;
    let cpu = if cfg!(target_arch = "aarch64") {
        [0x0c, 0, 0, 1]
    } else {
        [0x07, 0, 0, 1]
    };
    if header[..4] != [0xcf, 0xfa, 0xed, 0xfe]
        || header[4..8] != cpu
        || header[12..16] != [2, 0, 0, 0]
    {
        return Err(Error::new(
            "architecture",
            "ZincSearch archive contains an executable for another format or architecture",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn preserves_official_asset_case_architecture_and_beta_tag() {
        assert_eq!(
            asset_filename("0.4.8", "arm64"),
            "zincsearch_0.4.8_Darwin_arm64.tar.gz"
        );
        assert_eq!(
            asset_filename("0.4.9", "x86_64"),
            "zincsearch_0.4.9_darwin_x86_64.tar.gz"
        );
        assert_eq!(
            asset_filename("1.0.0-beta3", "x86_64"),
            "zincsearch_1.0.0-beta3_darwin_x86_64.tar.gz"
        );
        assert_eq!(
            ZincRelease::url("1.0.0-beta3"),
            format!(
                "https://github.com/zincsearch/zincsearch/releases/download/v1.0.0-beta3/zincsearch_1.0.0-beta3_darwin_{ARCH}.tar.gz",
            )
        );
    }

    #[test]
    fn accepts_flat_or_one_wrapping_directory_and_keeps_unowned_files() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let wrapper = root.join("zincsearch-release");
        fs::create_dir(&wrapper)?;
        for file in FILES {
            fs::write(wrapper.join(file), "official content")?;
        }
        assert_eq!(package_root(&root)?, wrapper);
        assert_eq!(package_root(&wrapper)?, wrapper);
        check_entries(&wrapper, false)?;
        fs::write(wrapper.join(RECEIPT), "receipt")?;
        check_entries(&wrapper, true)?;
        assert!(check_entries(&wrapper, false).is_err());
        fs::create_dir(wrapper.join("data"))?;
        assert!(check_entries(&wrapper, true).is_err());
        fs::create_dir(root.join("another-level"))?;
        assert_eq!(package_root(&root)?, root);
        assert!(check_entries(&root, false).is_err());
        fs::remove_dir(wrapper.join("data"))?;
        fs::remove_file(wrapper.join("README.md"))?;
        symlink(wrapper.join("LICENSE"), wrapper.join("README.md"))?;
        assert!(check_entries(&wrapper, true).is_err());
        Ok(())
    }
}
