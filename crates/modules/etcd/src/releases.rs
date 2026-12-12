//! The FlyEnv list selects versions. Only the corresponding upstream macOS
//! ZIP and publisher checksums are allowed to reach the install worker.
use super::*;
use flyenv_core::download::{client, network, parse_sha256, read_bounded, request_io};
use flyenv_platform::discovery::version_components;
use reqwest::{Client, Response};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::time::{Duration, Instant, SystemTime};

const CATALOG: &str = "https://api.one-env.com/api/version/fetch";
const METADATA: &str = "https://api.github.com/repos/etcd-io/etcd/releases";
pub(super) const CACHE: &str = if cfg!(target_arch = "aarch64") {
    "versions-mac-arm64.json"
} else {
    "versions-mac-amd64.json"
};
const LIMIT: usize = 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(30);
const CACHE_AGE: Duration = Duration::from_secs(3600);
const ARCH: &str = if cfg!(target_arch = "aarch64") {
    "arm64"
} else {
    "amd64"
};

pub(super) fn valid(version: &str) -> bool {
    version_components(version).is_some_and(|v| v.len() == 3)
}
pub(super) fn folder(version: &str) -> String {
    format!("etcd-v{version}-darwin-{ARCH}")
}
fn upstream(version: &str, name: &str) -> String {
    format!("https://github.com/etcd-io/etcd/releases/download/v{version}/{name}")
}
pub(super) fn url(version: &str) -> String {
    upstream(version, &format!("{}.zip", folder(version)))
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

fn versions(entries: Vec<Entry>) -> Result<Vec<String>> {
    let mut versions = Vec::new();
    for item in entries {
        if !valid(&item.version) || item.url != url(&item.version) {
            return Err(Error::new(
                "source",
                "Unexpected Etcd release URL or architecture",
            ));
        }
        versions.push(item.version);
    }
    versions.sort_by_cached_key(|v| std::cmp::Reverse(version_components(v)));
    versions.dedup();
    Ok(versions)
}

async fn bounded(response: Response) -> Result<Vec<u8>> {
    read_bounded(
        response.error_for_status().map_err(network)?,
        LIMIT,
        Error::new("size", "Etcd release metadata too large"),
    )
    .await
}

pub(super) fn catalog(root: &Path) -> Result<Vec<String>> {
    let path = root.join(CACHE);
    if let Ok(file) = flyenv_core::files::checked_private_file(&path, root)
        && let Ok(modified) = file.metadata().and_then(|meta| meta.modified())
        && SystemTime::now()
            .duration_since(modified)
            .is_ok_and(|age| age < CACHE_AGE)
        && let Ok(json) = flyenv_core::files::import_config(&file)
        && let Ok(versions) = serde_json::from_str::<Vec<String>>(&json)
        && !versions.is_empty()
        && versions.iter().all(|v| valid(v))
    {
        return Ok(versions);
    }
    let bytes = request_io(async {
        let arch = if ARCH == "arm64" { "arm" } else { "x86" };
        let body = serde_json::json!({"app":"etcd","os":"mac","arch":arch});
        let response = client()?
            .post(CATALOG)
            .json(&body)
            .timeout(TIMEOUT)
            .send()
            .await
            .map_err(network)?;
        if response.url().as_str() != CATALOG {
            return Err(Error::new("source", "Etcd catalog redirected"));
        }
        bounded(response).await
    })?;
    let catalog: Catalog = serde_json::from_slice(&bytes).map_err(|e| Error::new("catalog", e))?;
    if catalog.code != 200 {
        return Err(Error::new("catalog", "Etcd catalog unavailable"));
    }
    let items = versions(catalog.data)?;
    if !items.is_empty()
        && !path.is_symlink()
        && let Err(e) = flyenv_shared::preferences::write(root, CACHE, &items)
    {
        eprintln!("Could not cache Etcd releases: {e}");
    }
    Ok(items)
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    id: u64,
    name: String,
    browser_download_url: String,
    digest: Option<String>,
}

impl Release {
    fn find(&self, version: &str, name: &str) -> Result<&Asset> {
        let mut matches = self.assets.iter().filter(|a| a.name == name);
        let asset = matches
            .next()
            .ok_or_else(|| Error::new("metadata", format!("Missing Etcd {name}")))?;
        if self.tag_name != format!("v{version}")
            || asset.browser_download_url != upstream(version, name)
            || matches.next().is_some()
        {
            return Err(Error::new(
                "source",
                "Mismatched or duplicate Etcd release asset",
            ));
        }
        Ok(asset)
    }
}
impl Asset {
    fn check(&self, hash: &str) -> Result<()> {
        if let Some(digest) = &self.digest
            && hash != parse_sha256(digest)?
        {
            return Err(Error::new(
                "checksum",
                "Etcd release digest conflicts with SHA256SUMS",
            ));
        }
        Ok(())
    }
}

pub(super) async fn asset(client: &Client, id: u64) -> Result<Response> {
    let url = format!("{METADATA}/assets/{id}");
    let response = client
        .get(&url)
        .header("Accept", "application/octet-stream")
        .send()
        .await
        .map_err(|e| network(e.without_url()))?
        .error_for_status()
        .map_err(|e| network(e.without_url()))?;
    if response.url().as_str() != url
        && response.url().host_str() != Some("release-assets.githubusercontent.com")
    {
        return Err(Error::new("source", "Etcd release asset source changed"));
    }
    Ok(response)
}

fn checksum(bytes: &[u8], filename: &str) -> Result<String> {
    let content = std::str::from_utf8(bytes).map_err(|e| Error::new("checksum", e))?;
    let mut lines = content
        .lines()
        .filter_map(|line| line.split_once("  "))
        .filter(|(_, n)| *n == filename);
    let (digest, _) = lines
        .next()
        .ok_or_else(|| Error::new("checksum", "Etcd ZIP missing from SHA256SUMS"))?;
    if lines.next().is_some() {
        return Err(Error::new("checksum", "Duplicate Etcd ZIP checksums"));
    }
    parse_sha256(&format!("sha256:{digest}"))
}

// The complete URL includes the release version and architecture. Only pins
// obtained from the publisher in this process are trusted. A disk cache hit
// across a restart still requires an independent check of the published hash.
#[derive(Default)]
pub(super) struct Publisher(Mutex<BTreeMap<String, Pin>>);
struct Pin {
    verified: Instant,
    asset: u64,
    hash: String,
}

impl Publisher {
    pub async fn verified_asset(&self, client: &Client, version: &str) -> Result<(u64, String)> {
        let key = url(version);
        {
            let mut entries = lock(&self.0)?;
            entries.retain(|_, p| p.verified.elapsed() < CACHE_AGE);
            if let Some(pin) = entries.get(&key) {
                return Ok((pin.asset, pin.hash.clone()));
            }
        }
        let (asset, hash) = fetch_verified_asset(client, version).await?;
        lock(&self.0)?.insert(
            key,
            Pin {
                asset,
                hash: hash.clone(),
                verified: Instant::now(),
            },
        );
        Ok((asset, hash))
    }
}

async fn fetch_verified_asset(client: &Client, version: &str) -> Result<(u64, String)> {
    let url = format!("{METADATA}/tags/v{version}");
    let response = client
        .get(&url)
        .timeout(TIMEOUT)
        .send()
        .await
        .map_err(network)?;
    if response.url().as_str() != url {
        return Err(Error::new("source", "Etcd metadata redirected"));
    }
    let release: Release =
        serde_json::from_slice(&bounded(response).await?).map_err(|e| Error::new("metadata", e))?;
    let name = format!("{}.zip", folder(version));
    let archive = release.find(version, &name)?;
    let sums = release.find(version, "SHA256SUMS")?;
    let bytes = bounded(asset(client, sums.id).await?).await?;
    sums.check(&format!("{:x}", Sha256::digest(&bytes)))?;
    let hash = checksum(&bytes, &name)?;
    archive.check(&hash)?;
    Ok((archive.id, hash))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_memory_pin_is_url_scoped_and_expires_without_trusting_disk_metadata() {
        let publisher = Publisher::default();
        let hash = "ab".repeat(32);
        let key = url("3.6.8");
        let mut pins = publisher.0.lock().unwrap();
        pins.insert(
            key.clone(),
            Pin {
                asset: 15,
                hash: hash.clone(),
                verified: Instant::now(),
            },
        );
        drop(pins);
        let rt = flyenv_core::download::runtime().unwrap();
        let blocked = reqwest::Client::builder()
            .proxy(reqwest::Proxy::all("http://127.0.0.1:0").unwrap())
            .build()
            .unwrap();
        assert_eq!(
            rt.block_on(publisher.verified_asset(&blocked, "3.6.8"))
                .unwrap(),
            (15, hash)
        );
        assert!(
            rt.block_on(publisher.verified_asset(&blocked, "3.6.9"))
                .is_err()
        );
        publisher.0.lock().unwrap().get_mut(&key).unwrap().verified -= CACHE_AGE;
        assert!(
            rt.block_on(publisher.verified_asset(&blocked, "3.6.8"))
                .is_err()
        );
        assert!(publisher.0.lock().unwrap().is_empty());
    }

    #[test]
    fn numeric_order_and_exact_upstream_only() {
        let rows = ["3.6.8", "3.7.1", "3.6.16", "3.6.8"]
            .into_iter()
            .map(|v| Entry {
                version: v.into(),
                url: url(v),
            })
            .collect();
        assert_eq!(versions(rows).unwrap(), ["3.7.1", "3.6.16", "3.6.8"]);
        for bad in ["../3.6.8", "3.6", "3.7.1-beta", "3.6.8/", "3.6.8.1"] {
            assert!(!valid(bad));
        }
        for other in [
            url("3.6.9"),
            url("3.6.8").replace(ARCH, "other"),
            url("3.6.8").replace("https:", "http:"),
            format!("{}?other", url("3.6.8")),
        ] {
            assert!(
                versions(vec![Entry {
                    version: "3.6.8".into(),
                    url: other
                }])
                .is_err()
            );
        }
    }

    #[test]
    fn exact_sha256sums_line_and_matching_asset_digests_required() {
        let hash = "ab".repeat(32);
        let name = format!("{}.zip", folder("3.6.8"));
        let text = format!("{hash}  {name}\n");
        assert_eq!(checksum(text.as_bytes(), &name).unwrap(), hash);
        assert!(checksum(text.repeat(2).as_bytes(), &name).is_err());
        assert!(checksum(text.as_bytes(), "other.zip").is_err());
        let mut asset = Asset {
            id: 1,
            name: name.clone(),
            browser_download_url: url("3.6.8"),
            digest: Some(format!("sha256:{hash}")),
        };
        assert!(asset.check(&"aa".repeat(32)).is_err());
        asset.browser_download_url.push('/');
        let release = Release {
            tag_name: "v3.6.8".into(),
            assets: vec![asset],
        };
        assert!(release.find("3.6.8", &name).is_err());
    }
}
