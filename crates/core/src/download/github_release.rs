//! The module supplies a FlyEnv app name and the exact upstream macOS
//! artifact. Only a matching tagged GitHub asset with a digest can be used.
use super::managed_zip::ArchiveDigest;
use super::{client, network, parse_sha256, read_bounded, request_io};
use crate::files::{checked_private_file, import_config};
use flyenv_platform::discovery::version_components;
use flyenv_shared::{Error, Result, lock};
use reqwest::{Client, RequestBuilder, Response};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    path::Path,
    sync::Mutex,
    time::{Duration, Instant, SystemTime},
};

const CATALOG: &str = "https://api.one-env.com/api/version/fetch";
const HOUR: Duration = Duration::from_secs(3600);
pub const CACHE: &str = if cfg!(target_arch = "aarch64") {
    "versions-mac-arm64.json"
} else {
    "versions-mac-amd64.json"
};

pub struct Source {
    pub app: &'static str,
    pub repository: &'static str,
    pub tag_prefix: &'static str,
    pub filename: fn(&str) -> String,
}

#[derive(Deserialize)]
struct Catalog {
    code: u32,
    data: Vec<Entry>,
}
#[derive(Deserialize)]
struct Entry {
    version: String,
    url: String,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    id: u64,
    browser_download_url: String,
    digest: Option<String>,
}

#[derive(Default)]
pub struct Pins(Mutex<BTreeMap<String, Pin>>);
struct Pin {
    at: Instant,
    id: u64,
    hash: String,
}

pub fn valid(version: &str) -> bool {
    release_key(version).is_some()
}

pub fn cached_versions(root: &Path) -> Option<Vec<String>> {
    cached_with(root, valid)
}

fn cached_with(root: &Path, accepts: impl Fn(&str) -> bool) -> Option<Vec<String>> {
    let path = checked_private_file(&root.join(CACHE), root).ok()?;
    let modified = path.metadata().ok()?.modified().ok()?;
    if SystemTime::now().duration_since(modified).ok()? >= HOUR {
        return None;
    }
    let list: Vec<String> = serde_json::from_str(&import_config(&path).ok()?).ok()?;
    (!list.is_empty() && list.iter().all(|v| accepts(v))).then_some(list)
}

async fn metadata(request: RequestBuilder, expected: &str) -> Result<Vec<u8>> {
    let response = request
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(network)?
        .error_for_status()
        .map_err(network)?;
    if response.url().as_str() != expected {
        return Err(Error::new("source", "Release metadata redirected"));
    }
    read_bounded(
        response,
        1024 * 1024,
        Error::new("size", "Release metadata too large"),
    )
    .await
}

fn parse_versions(
    app: &str,
    bytes: &[u8],
    url_matches: impl Fn(&str, &str) -> bool,
    key: fn(&str) -> Option<Vec<u32>>,
) -> Result<Vec<String>> {
    let response: Catalog = serde_json::from_slice(bytes).map_err(|e| Error::new("metadata", e))?;
    if response.code != 200 {
        return Err(Error::new("catalog", format!("{app} catalog unavailable")));
    }
    let mut list = Vec::new();
    for entry in response.data {
        if key(&entry.version).is_none() || !url_matches(&entry.version, &entry.url) {
            return Err(Error::new(
                "source",
                format!("Unexpected {app} macOS release URL or architecture"),
            ));
        }
        list.push(entry.version);
    }
    list.sort_by_cached_key(|v| std::cmp::Reverse(key(v)));
    list.dedup();
    Ok(list)
}

/// Original macOS catalog with a pinned upstream URL for each version.
pub fn catalog_for(root: &Path, app: &str, url: impl Fn(&str) -> String) -> Result<Vec<String>> {
    catalog_with_key(root, app, url, release_key)
}

fn release_key(version: &str) -> Option<Vec<u32>> {
    version_components(version).filter(|v| v.len() == 3)
}

/// The version key validates both the on-disk list and the remote feed.
/// A publisher may preserve a development suffix while sorting numerically.
pub fn catalog_with_key(
    root: &Path,
    app: &str,
    url: impl Fn(&str) -> String,
    key: fn(&str) -> Option<Vec<u32>>,
) -> Result<Vec<String>> {
    catalog_matching(root, app, key, |version, received| received == url(version))
}

/// Validate URLs supplied by the original feed before retaining release identifiers.
pub fn catalog_matching(
    root: &Path,
    app: &str,
    key: fn(&str) -> Option<Vec<u32>>,
    url_matches: impl Fn(&str, &str) -> bool,
) -> Result<Vec<String>> {
    if let Some(list) = cached_with(root, |v| key(v).is_some()) {
        return Ok(list);
    }
    let arch = if cfg!(target_arch = "aarch64") {
        "arm"
    } else {
        "x86"
    };
    let body = serde_json::json!({"app":app,"os":"mac","arch":arch});
    let request = client()?
        .post(CATALOG)
        .header("Content-Type", "application/json")
        .body(body.to_string());
    let list = parse_versions(
        app,
        &request_io(metadata(request, CATALOG))?,
        url_matches,
        key,
    )?;
    if !list.is_empty()
        && !root.join(CACHE).is_symlink()
        && let Err(e) = flyenv_shared::preferences::write(root, CACHE, &list)
    {
        eprintln!("Could not cache {app} releases: {e}");
    }
    Ok(list)
}

impl Source {
    pub fn url(&self, version: &str) -> String {
        self.asset_url(version, &(self.filename)(version))
    }
    fn asset_url(&self, version: &str, name: &str) -> String {
        format!(
            "https://github.com/{}/releases/download/{}{version}/{name}",
            self.repository, self.tag_prefix,
        )
    }
    pub fn versions(&self, bytes: &[u8]) -> Result<Vec<String>> {
        parse_versions(
            self.app,
            bytes,
            |version, received| received == self.url(version),
            release_key,
        )
    }
    pub fn catalog(&self, root: &Path) -> Result<Vec<String>> {
        catalog_for(root, self.app, |v| self.url(v))
    }
    fn matched_asset<'a>(
        &self,
        release: &'a Release,
        version: &str,
        name: &str,
    ) -> Result<&'a Asset> {
        let mut matches = release.assets.iter().filter(|asset| asset.name == name);
        let asset = matches
            .next()
            .ok_or_else(|| Error::new("metadata", format!("Missing {name} in GitHub release")))?;
        if release.tag_name != format!("{}{version}", self.tag_prefix)
            || asset.id == 0
            || asset.browser_download_url != self.asset_url(version, name)
            || matches.next().is_some()
        {
            return Err(Error::new(
                "source",
                "Mismatched or duplicate GitHub release asset",
            ));
        }
        Ok(asset)
    }
    pub fn resolve(&self, version: &str, bytes: &[u8]) -> Result<(u64, String)> {
        let release: Release =
            serde_json::from_slice(bytes).map_err(|e| Error::new("metadata", e))?;
        let asset = self.matched_asset(&release, version, &(self.filename)(version))?;
        Ok((asset.id, required_digest(asset)?))
    }
    pub async fn verified_asset(
        &self,
        pins: &Pins,
        client: &Client,
        version: &str,
    ) -> Result<(u64, String)> {
        self.verified_asset_from(pins, client, version, None).await
    }

    /// Opt in to the exact checksum asset attached to releases that predate asset digests.
    pub async fn verified_asset_with_checksums(
        &self,
        pins: &Pins,
        client: &Client,
        version: &str,
        checksums: &str,
    ) -> Result<(u64, String)> {
        self.verified_asset_from(
            pins,
            client,
            version,
            Some((checksums, ArchiveDigest::Sha256)),
        )
        .await
    }

    /// The publisher lists SHA-512 values, independently of GitHub's SHA-256 metadata.
    pub async fn verified_asset_with_sha512(
        &self,
        pins: &Pins,
        client: &Client,
        version: &str,
        checksums: &str,
    ) -> Result<(u64, String)> {
        self.verified_asset_from(
            pins,
            client,
            version,
            Some((checksums, ArchiveDigest::Sha512)),
        )
        .await
    }

    async fn verified_asset_from(
        &self,
        pins: &Pins,
        client: &Client,
        version: &str,
        checksums: Option<(&str, ArchiveDigest)>,
    ) -> Result<(u64, String)> {
        // A disk cache hit must not supply its own digest.
        let mut key = self.url(version);
        if let Some((name, algorithm)) = checksums {
            key.push_str(if algorithm == ArchiveDigest::Sha512 {
                "#512:"
            } else {
                "#256:"
            });
            key.push_str(name);
        }
        {
            let mut entries = lock(&pins.0)?;
            entries.retain(|_, pin| pin.at.elapsed() < HOUR);
            if let Some(pin) = entries.get(&key) {
                return Ok((pin.id, pin.hash.clone()));
            }
        }
        let url = format!(
            "https://api.github.com/repos/{}/releases/tags/{}{version}",
            self.repository, self.tag_prefix
        );
        let bytes = metadata(client.get(&url), &url).await?;
        let (id, hash) = match checksums {
            None => self.resolve(version, &bytes)?,
            Some(checksums) => {
                self.resolve_with_checksums(client, version, &bytes, checksums)
                    .await?
            }
        };
        lock(&pins.0)?.insert(
            key,
            Pin {
                at: Instant::now(),
                id,
                hash: hash.clone(),
            },
        );
        Ok((id, hash))
    }

    async fn resolve_with_checksums(
        &self,
        client: &Client,
        version: &str,
        bytes: &[u8],
        (checksums, algorithm): (&str, ArchiveDigest),
    ) -> Result<(u64, String)> {
        let release: Release =
            serde_json::from_slice(bytes).map_err(|e| Error::new("metadata", e))?;
        let archive = self.matched_asset(&release, version, &(self.filename)(version))?;
        let checksum_asset = self.matched_asset(&release, version, checksums)?;
        if archive.id == checksum_asset.id {
            return Err(Error::new(
                "source",
                "Archive and checksum asset share an ID",
            ));
        }
        let response = self.asset(client, checksum_asset.id).await?;
        let body = read_bounded(
            response,
            128 * 1024,
            Error::new("size", "Release checksums are too large"),
        )
        .await?;
        if let Some(digest) = checksum_asset.digest.as_deref()
            && parse_sha256(digest)? != format!("{:x}", Sha256::digest(&body))
        {
            return Err(Error::new(
                "checksum",
                "Release checksums do not match their asset digest",
            ));
        }
        if algorithm == ArchiveDigest::Sha512 {
            let digest = listed_checksum(&body, &archive.name)?;
            if digest.len() != 128 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(Error::new("checksum", "Expected SHA-512 archive checksum"));
            }
            return Ok((archive.id, digest.to_ascii_lowercase()));
        }
        let digest = checksum_entry(&body, &archive.name)?;
        if let Some(declared) = archive.digest.as_deref()
            && parse_sha256(declared)? != digest
        {
            return Err(Error::new(
                "checksum",
                "GitHub digest differs from the release checksum",
            ));
        }
        Ok((archive.id, digest))
    }

    pub async fn asset(&self, client: &Client, id: u64) -> Result<Response> {
        let url = format!(
            "https://api.github.com/repos/{}/releases/assets/{id}",
            self.repository
        );
        let response = client
            .get(&url)
            .header("Accept", "application/octet-stream")
            .send()
            .await
            .and_then(Response::error_for_status)
            .map_err(|e| network(e.without_url()))?;
        if response.url().as_str() != url
            && response.url().host_str() != Some("release-assets.githubusercontent.com")
        {
            return Err(Error::new("source", "GitHub release asset source changed"));
        }
        Ok(response)
    }
}

fn required_digest(asset: &Asset) -> Result<String> {
    let digest = asset.digest.as_deref().ok_or_else(|| {
        Error::new(
            "checksum",
            format!("GitHub provides no SHA-256 for {}", asset.name),
        )
    })?;
    parse_sha256(digest)
}

fn checksum_entry(body: &[u8], filename: &str) -> Result<String> {
    let digest = listed_checksum(body, filename)?;
    parse_sha256(&format!("sha256:{digest}"))
}

fn listed_checksum<'a>(body: &'a [u8], filename: &str) -> Result<&'a str> {
    let text = std::str::from_utf8(body).map_err(|e| Error::new("checksum", e))?;
    let mut matched = None;
    for line in text.lines().map(str::trim_start) {
        let Some((digest, name)) = line.split_once(|ch: char| ch.is_ascii_whitespace()) else {
            continue;
        };
        let name = name.trim_start();
        if name.strip_prefix('*').unwrap_or(name) != filename {
            continue;
        }
        if matched.is_some() {
            return Err(Error::new(
                "checksum",
                format!("Duplicate checksum for {filename}"),
            ));
        }
        matched = Some(digest);
    }
    matched.ok_or_else(|| Error::new("checksum", format!("Missing checksum for {filename}")))
}

#[cfg(test)]
mod checksum_tests {
    use super::*;
    const HASH: &str = "4458201fc76b01647d04efb948ab6012e60a8687fda79263cb3c594ff9c1b01d";

    #[test]
    fn selects_the_exact_checksum_name_and_rejects_duplicates() -> Result<()> {
        let filename = "zincsearch_0.4.10_darwin_arm64.tar.gz";
        let good =
            format!("{HASH}  {filename}\r\n{HASH} *zincsearch_0.4.10_darwin_x86_64.tar.gz\r\n");
        assert_eq!(checksum_entry(good.as_bytes(), filename)?, HASH);
        assert!(checksum_entry(good.as_bytes(), &filename.replace("darwin", "Darwin")).is_err());
        assert!(checksum_entry(good.as_bytes(), &format!("./{filename}")).is_err());
        assert!(checksum_entry(format!("{HASH}  {filename} ").as_bytes(), filename).is_err());
        let duplicate = format!("{good}{HASH} *{filename}");
        assert!(checksum_entry(duplicate.as_bytes(), filename).is_err());
        assert!(checksum_entry(format!("bad-hash  {filename}").as_bytes(), filename).is_err());
        assert!(checksum_entry(b"\xff", filename).is_err());
        Ok(())
    }

    #[test]
    fn validates_both_the_archive_and_checksum_assets_against_the_requested_tag() -> Result<()> {
        let source = Source {
            app: "zincsearch",
            repository: "zincsearch/zincsearch",
            tag_prefix: "v",
            filename: |_| "zincsearch_0.4.10_darwin_arm64.tar.gz".into(),
        };
        let version = "0.4.10";
        let name = (source.filename)(version);
        let mut release = Release {
            tag_name: "v0.4.10".into(),
            assets: vec![
                Asset {
                    name: name.clone(),
                    id: 1,
                    browser_download_url: source.url(version),
                    digest: None,
                },
                Asset {
                    name: "checksums.txt".into(),
                    id: 2,
                    browser_download_url: source.asset_url(version, "checksums.txt"),
                    digest: None,
                },
            ],
        };
        assert_eq!(
            source.matched_asset(&release, version, "checksums.txt")?.id,
            2
        );
        assert!(required_digest(source.matched_asset(&release, version, &name)?).is_err());
        release.assets[1].browser_download_url = source.asset_url("0.4.9", "checksums.txt");
        assert!(
            source
                .matched_asset(&release, version, "checksums.txt")
                .is_err()
        );
        release.tag_name = "v0.4.9".into();
        assert!(source.matched_asset(&release, version, &name).is_err());
        Ok(())
    }
}
