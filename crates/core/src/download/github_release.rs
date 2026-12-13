//! The module supplies a FlyEnv app name and the exact upstream macOS
//! artifact. Only a matching tagged GitHub asset with a digest can be used.
use super::{client, network, parse_sha256, read_bounded, request_io};
use crate::files::{checked_private_file, import_config};
use flyenv_platform::discovery::version_components;
use flyenv_shared::{Error, Result, lock};
use reqwest::{Client, RequestBuilder, Response};
use serde::Deserialize;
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
        format!(
            "https://github.com/{}/releases/download/{}{version}/{}",
            self.repository,
            self.tag_prefix,
            (self.filename)(version)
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
    pub fn resolve(&self, version: &str, bytes: &[u8]) -> Result<(u64, String)> {
        let release: Release =
            serde_json::from_slice(bytes).map_err(|e| Error::new("metadata", e))?;
        let name = (self.filename)(version);
        let mut matches = release.assets.into_iter().filter(|a| a.name == name);
        let asset = matches
            .next()
            .ok_or_else(|| Error::new("metadata", format!("Missing {name} in GitHub release")))?;
        if release.tag_name != format!("{}{version}", self.tag_prefix)
            || asset.id == 0
            || asset.browser_download_url != self.url(version)
            || matches.next().is_some()
        {
            return Err(Error::new(
                "source",
                "Mismatched or duplicate GitHub release asset",
            ));
        }
        let digest = asset.digest.ok_or_else(|| {
            Error::new("checksum", format!("GitHub provides no SHA-256 for {name}"))
        })?;
        Ok((asset.id, parse_sha256(&digest)?))
    }
    pub async fn verified_asset(
        &self,
        pins: &Pins,
        client: &Client,
        version: &str,
    ) -> Result<(u64, String)> {
        // A disk cache hit must not supply its own digest.
        let key = self.url(version);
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
        let (id, hash) = self.resolve(version, &metadata(client.get(&url), &url).await?)?;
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
