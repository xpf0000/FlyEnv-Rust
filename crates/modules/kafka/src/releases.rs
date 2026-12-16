//! Verified Apache Kafka binary releases. Neither the web catalog nor a
//! client-supplied version can choose a download host or filesystem path.
mod catalog;
mod tree;

use flyenv_core::download::{
    InstallContext,
    managed_zip::{self, ArchiveDigest},
    network, read_bounded,
};
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_cancellable},
};
use reqwest::{Client, Response};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

const CDN: &str = "https://downloads.apache.org/kafka";
const ARCHIVE: &str = "https://archive.apache.org/dist/kafka";
pub(crate) const BIN: &str = "bin/kafka-server-start.sh";
const SCALA: &str = "kafka_2.13";

fn parts(version: &str) -> Option<[u32; 3]> {
    let mut iter = version.split('.');
    let mut value = [0; 3];
    for part in &mut value {
        let digits = iter.next()?;
        if digits.is_empty()
            || digits.len() > 1 && digits.starts_with('0')
            || !digits.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        *part = digits.parse().ok()?;
    }
    (iter.next().is_none() && value >= [3, 5, 0]).then_some(value)
}

pub(crate) fn valid(version: &str) -> bool {
    parts(version).is_some()
}
fn archive_name(version: &str) -> String {
    format!("{SCALA}-{version}.tgz")
}

pub(super) fn catalog_checked(
    root: &Path,
    verify: impl FnOnce() -> Result<()>,
) -> Result<Vec<catalog::Release>> {
    catalog::catalog(root, verify)
}

fn checksum(text: &str, version: &str) -> Result<String> {
    let invalid = || Error::new("checksum", "Unexpected Kafka SHA-512 file");
    let (name, raw) = text.trim().split_once(':').ok_or_else(invalid)?;
    let hash: String = raw.split_ascii_whitespace().collect();
    if name != archive_name(version)
        || hash.len() != 128
        || !hash.bytes().all(|c| c.is_ascii_hexdigit())
    {
        return Err(invalid());
    }
    Ok(hash.to_ascii_lowercase())
}

async fn response(client: &Client, url: &str, seconds: u64) -> Result<Response> {
    let reply = client
        .get(url)
        .timeout(Duration::from_secs(seconds))
        .send()
        .await
        .map_err(network)?
        .error_for_status()
        .map_err(network)?;
    if reply.url().as_str() != url || !reply.status().is_success() {
        return Err(Error::new("source", "Unexpected Apache Kafka source"));
    }
    Ok(reply)
}

#[derive(Default)]
pub(super) struct Publisher;
impl managed_zip::Publisher for Publisher {
    const BIN: &'static str = SCALA;
    const EXECUTABLE: &'static str = BIN;
    const INSTALL_MARKER: Option<&'static str> = Some("bin/kafka-topics.sh");
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tgz");
    const ARCHIVE_DIGEST: ArchiveDigest = ArchiveDigest::Sha512;
    const MAX_PACKAGE: u64 = 384 * 1024 * 1024;
    const METADATA_SOURCE: &'static str = "Apache Kafka .tgz.sha512";
    type Asset = catalog::Release;

    fn dirname(version: &str) -> String {
        version.to_owned()
    }
    fn url(version: &str) -> String {
        // The durable receipt identifies the Apache archive, even after a
        // version leaves the CDN. The displayed URL is the live HEAD result.
        format!("{ARCHIVE}/{version}/{}", archive_name(version))
    }
    fn valid(version: &str) -> bool {
        valid(version)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        Ok(catalog_checked(cache, || Ok(()))?
            .into_iter()
            .map(|r| r.version)
            .collect())
    }
    async fn verified_asset(
        &self,
        client: &Client,
        version: &str,
    ) -> Result<(Self::Asset, String)> {
        if !valid(version) {
            return Err(Error::new("version", "Invalid Kafka release"));
        }
        let mut row = catalog::Release {
            version: version.to_string(),
            cdn: true,
        };
        let file = match response(client, &format!("{}.sha512", row.url()), 15).await {
            Ok(reply) => reply,
            Err(e) if e.code == "network" => {
                row.cdn = false;
                response(client, &format!("{}.sha512", row.url()), 15).await?
            }
            Err(e) => return Err(e),
        };
        let bytes = read_bounded(file, 8192, Error::new("size", "Kafka digest too large")).await?;
        let text = std::str::from_utf8(&bytes).map_err(|e| Error::new("checksum", e))?;
        Ok((row, checksum(text, version)?))
    }
    async fn asset(client: &Client, mut row: Self::Asset) -> Result<Response> {
        if !valid(&row.version) {
            return Err(Error::new("version", "Invalid Kafka release"));
        }
        match response(client, &row.url(), 600).await {
            Err(e) if row.cdn && e.code == "network" => {
                row.cdn = false;
                response(client, &row.url(), 600).await
            }
            other => other,
        }
    }
    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        _version: &str,
    ) -> Result<tempfile::TempDir> {
        unpack_cancellable(archive, staging, Format::TarGz, 768 * 1024 * 1024, || {
            ctx.ensure_active()
        })
    }
    fn root(tree: &Path, version: &str) -> PathBuf {
        tree.join(format!("{SCALA}-{version}"))
    }
    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        tree::verify(root, version)
    }
    fn prepare(ctx: &InstallContext, bin: &Path, _: &Path) -> Result<Option<String>> {
        let root = bin
            .ancestors()
            .nth(2)
            .ok_or_else(|| Error::new("path", bin.display()))?;
        tree::identity(root, || ctx.ensure_active()).map(Some)
    }
    fn check_resources(root: &Path, expected: Option<&str>) -> Result<()> {
        if Some(
            tree::identity(root, || {
                flyenv_platform::command::check_active().map_err(Error::from)
            })?
            .as_str(),
        ) != expected
        {
            return Err(Error::new(
                "ownership",
                "The Kafka distribution changed. Preserve its configuration and data.",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use managed_zip::Publisher as _;
    #[test]
    fn exact_apache_version_path_and_named_digest() {
        for bad in [
            "3.4.99",
            "3.05.1",
            "4.0",
            "4.0.0.1",
            "4.0.0-rc",
            "1/../4.0.0",
            "4.0.+1",
        ] {
            assert!(!valid(bad));
        }
        assert!(valid("3.5.0"));
        assert_eq!(Publisher::EXECUTABLE, "bin/kafka-server-start.sh");
        assert_eq!(
            Publisher::root(Path::new("stage"), "4.4.0"),
            Path::new("stage/kafka_2.13-4.4.0")
        );
        let sample = "kafka_2.13-4.4.0.tgz: F5CEBA8A 265AB6BB 2D68362B 1F6859A9 5E15D60E F92BA83B
                      43FDF065 B557DC18 E98D6383 C15B9977 320E25B3 A2C8B6F1
                      1DECB17B 0FA6C0F1 63423793 A0EB95CB";
        let hash = checksum(sample, "4.4.0").unwrap();
        assert!(hash.starts_with("f5ceba8a") && hash.ends_with("a0eb95cb"));
        assert!(checksum(sample, "4.3.1").is_err());
        assert!(checksum(&sample.replace('F', "Z"), "4.4.0").is_err());
        assert!(checksum(&format!("{sample}\n{sample}"), "4.4.0").is_err());
    }
}
