//! PGSTY MinIO macOS releases and their exact packaged contents.
use super::discovery::{parse_version, probe_in};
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
pub(super) struct MinioRelease(Pins);

impl Publisher for MinioRelease {
    const BIN: &'static str = "minio";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");
    const METADATA_SOURCE: &'static str = "PGSTY GitHub asset digest";
    type Asset = Asset;

    fn url(version: &str) -> String {
        SOURCE.url(&tag(version).unwrap_or_default())
    }

    fn catalog(root: &Path) -> Result<Vec<String>> {
        github_release::catalog_with_key(root, "minio", Self::url, sort_key)
    }

    fn valid(version: &str) -> bool {
        tag(version).is_some()
    }

    async fn verified_asset(&self, client: &Client, version: &str) -> Result<(Asset, String)> {
        let release =
            tag(version).ok_or_else(|| Error::new("version", "Invalid MinIO release version"))?;
        if let Some(hash) = digest(version) {
            return Ok((Asset::Direct(SOURCE.url(&release)), hash.into()));
        }
        let (id, hash) = SOURCE.verified_asset(&self.0, client, &release).await?;
        Ok((Asset::Api(id), hash))
    }
    async fn asset(client: &Client, asset: Asset) -> Result<Response> {
        let url = match asset {
            Asset::Direct(url) => url,
            Asset::Api(id) => return SOURCE.asset(client, id).await,
        };
        let response = client
            .get(&url)
            .send()
            .await
            .and_then(Response::error_for_status)
            .map_err(|e| flyenv_core::download::network(e.without_url()))?;
        if response.url().scheme() != "https"
            || (response.url().as_str() != url
                && response.url().host_str() != Some("release-assets.githubusercontent.com"))
        {
            return Err(Error::new("source", "Unexpected MinIO redirect"));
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
            MAX_EXPANDED_ARCHIVE,
            || ctx.ensure_active(),
        )
    }

    fn root(tree: &Path, _version: &str) -> PathBuf {
        tree.to_owned()
    }

    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        check_entries(root, false, version >= "20260804000000.0.0")?;
        for file in FILES {
            checked_private_file(&root.join(file), root)?;
        }
        let bin = root.join(Self::BIN);
        require_macos_executable(&bin)?;
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
        let home = tempfile::tempdir_in(root)?;
        let reported = {
            ctx.ensure_active()?;
            let mut command = probe_in(&bin, home.path());

            let output = isolated_output(&mut command, Duration::from_secs(12), || {
                ctx.ensure_active().map_err(io::Error::other)
            });
            ctx.ensure_active()?;
            parse_version(output?)?
        };
        if tag(version).as_ref() != Some(&reported) {
            return Err(Error::new(
                "version",
                "Executable does not report the selected MinIO release",
            ));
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
            "MinIO archive contains an executable for another format or architecture",
        ));
    }
    Ok(())
}

pub(super) enum Asset {
    Direct(String),
    Api(u64),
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
// SHA-256 values published on github.com/pgsty/silo/releases/expanded_assets/<tag>.
// Existing releases remain verifiable even when the metadata API is rate limited.
fn digest(version: &str) -> Option<&'static str> {
    if !cfg!(target_arch = "aarch64") {
        return None;
    }
    Some(match version {
        "20260804000000.0.0" => "a1965c422ec9ca80068bcd2c2c115655748283916256cebd75c171cc629ade6e",
        "20260618000000.0.0" => "58c0464c4c2b91a2840f6abe1a7a5154dac658825b4d6fa0811d8c816e830a92",
        "20260417000000.0.0" => "6d1cb7fe844fcc0a99b14a10fa7ab05c72deac792944185ac57d99600d256eb5",
        "20260325000000.0.0" => "f4310baec7d3c41c635bd0742e7238a4dafc1f8690a276121d07117ba7740ec7",
        "20260321000000.0.0" => "70c8baea2d221298cdbad664383ac15dbcacdf8d5b479fce5811013872a71ba9",
        "20260314120000.0.0" => "22001260c0ceac56102110a68227d8cdd7255128d77bc2f03a2a34b45bb39db2",
        "20260214120000.0.0" => "c2f1cad69c2e6cfa5c8e5b757ac0995f8b611c3b29f5893ebf00bb619ad95872",
        _ => return None,
    })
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
