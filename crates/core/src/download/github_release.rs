//! Release catalog entries and their direct GitHub download URLs.
use super::{client, network, read_bounded, request_io};
use crate::{files::import_config, service_files::checked_private_file};
use flyenv_platform::discovery::version_components;
use flyenv_shared::{Error, Result};
use reqwest::RequestBuilder;
use serde::Deserialize;
use std::{
    path::Path,
    time::{Duration, SystemTime},
};

const CATALOG: &str = "https://api.one-env.com/api/version/fetch";
const HOUR: Duration = Duration::from_secs(3600);
#[cfg(target_os = "linux")]
pub const CACHE: &str = if cfg!(target_arch = "aarch64") {
    "versions-linux-arm64.json"
} else {
    "versions-linux-amd64.json"
};
#[cfg(windows)]
pub const CACHE: &str = "versions-win-amd64.json";
#[cfg(not(any(windows, target_os = "linux")))]
pub const CACHE: &str = if cfg!(target_arch = "aarch64") {
    "versions-mac-arm64.json"
} else {
    "versions-mac-amd64.json"
};

/// The Go release assets use different platform names from the FlyEnv API.
pub const GOOS: &str = if cfg!(windows) {
    "windows"
} else if cfg!(target_os = "linux") {
    "linux"
} else {
    "darwin"
};
pub const GOARCH: &str = if cfg!(all(not(windows), target_arch = "aarch64")) {
    "arm64"
} else {
    "amd64"
};

pub struct Source {
    pub app: &'static str,
    pub repository: &'static str,
    pub tag_prefix: &'static str,
    pub filename: fn(&str) -> String,
}

#[derive(Deserialize)]
struct Catalog<T = Entry> {
    code: u32,
    data: Vec<T>,
}
#[derive(Deserialize)]
struct Entry {
    version: String,
    url: String,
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

async fn metadata(request: RequestBuilder) -> Result<Vec<u8>> {
    let response = request
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(network)?
        .error_for_status()
        .map_err(network)?;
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
                format!(
                    "Unexpected {app} {} release URL or architecture",
                    if cfg!(windows) {
                        "Windows"
                    } else if cfg!(target_os = "linux") {
                        "Linux"
                    } else {
                        "macOS"
                    }
                ),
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
    let list = parse_versions(app, &fetch(app)?, url_matches, key)?;
    cache_list(root, app, &list);
    Ok(list)
}

pub fn catalog_parameters(app: &str) -> serde_json::Value {
    let arch = if cfg!(all(not(windows), target_arch = "aarch64")) {
        "arm"
    } else {
        "x86"
    };
    // Base._fetchOnlineVersion sends the platform and architecture separately.
    let os = if cfg!(windows) {
        "win"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        "mac"
    };
    serde_json::json!({"app":app,"os":os,"arch":arch})
}

fn fetch(app: &str) -> Result<Vec<u8>> {
    let body = catalog_parameters(app);
    let request = client()?
        .post(CATALOG)
        .header("Content-Type", "application/json")
        .body(body.to_string());
    request_io(metadata(request))
}

fn cache_list<T: serde::Serialize>(root: &Path, app: &str, list: &[T]) {
    if !list.is_empty()
        && !root.join(CACHE).is_symlink()
        && let Err(e) = flyenv_shared::preferences::write(root, CACHE, &list)
    {
        eprintln!("Could not cache {app} releases: {e}");
    }
}

#[derive(Deserialize, serde::Serialize)]
struct SourcedEntry {
    version: String,
    url: String,
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    vendor: Option<String>,
}

/// Some feeds identify a release by vendor or have multiple distribution hosts.
/// Preserve the actual URL, including in the cache. The module admits only
/// matching publisher, architecture and release paths on both read paths.
pub fn sourced_catalog(
    root: &Path,
    app: &str,
    identify: fn(&str, Option<&str>, &str) -> Option<String>,
    legacy_url: Option<fn(&str) -> String>,
) -> Result<Vec<(String, String)>> {
    let cached = checked_private_file(&root.join(CACHE), root)
        .ok()
        .and_then(|file| {
            let modified = file.metadata().ok()?.modified().ok()?;
            if SystemTime::now().duration_since(modified).ok()? >= HOUR {
                return None;
            }
            let text = import_config(&file).ok()?;
            if let Ok(rows) = serde_json::from_str::<Vec<SourcedEntry>>(&text) {
                return Some(rows);
            }
            let url = legacy_url?;
            let versions = serde_json::from_str::<Vec<String>>(&text).ok()?;
            Some(
                versions
                    .into_iter()
                    .map(|version| SourcedEntry {
                        url: url(&version),
                        version,
                        vendor: None,
                    })
                    .collect(),
            )
        })
        .filter(|rows| !rows.is_empty());
    let fresh = cached.is_none();
    let entries = match cached {
        Some(rows) => rows,
        None => {
            let response: Catalog<SourcedEntry> =
                serde_json::from_slice(&fetch(app)?).map_err(|e| Error::new("metadata", e))?;
            if response.code != 200 {
                return Err(Error::new("catalog", format!("{app} catalog unavailable")));
            }
            response.data
        }
    };
    let mut seen = std::collections::BTreeMap::new();
    let mut sources = Vec::new();
    for row in &entries {
        let key = identify(&row.version, row.vendor.as_deref(), &row.url)
            .ok_or_else(|| Error::new("source", format!("Unexpected {app} release source")))?;
        if let Some(previous) = seen.insert(key.clone(), &row.url) {
            if previous != &row.url {
                return Err(Error::new("source", "Ambiguous release source"));
            }
            continue;
        }
        sources.push((key, row.url.clone()));
    }
    if fresh {
        cache_list(root, app, &entries);
    }
    Ok(sources)
}

impl Source {
    pub fn url(&self, version: &str) -> String {
        let name = (self.filename)(version);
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
}
