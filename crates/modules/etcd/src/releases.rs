//! The FlyEnv list selects versions and their upstream macOS ZIPs.
use super::*;
use flyenv_core::download::{client, network, read_bounded, request_io};
use flyenv_platform::discovery::version_components;
use reqwest::Response;
use serde::Deserialize;
use std::time::{Duration, SystemTime};

const CATALOG: &str = "https://api.one-env.com/api/version/fetch";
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

#[derive(Default)]
pub(super) struct Publisher;

pub(super) fn valid(version: &str) -> bool {
    version_components(version).is_some_and(|v| v.len() == 3)
}
pub(super) fn folder(version: &str) -> String {
    format!("etcd-v{version}-darwin-{ARCH}")
}
pub(super) fn url(version: &str) -> String {
    format!(
        "https://github.com/etcd-io/etcd/releases/download/v{version}/{}.zip",
        folder(version)
    )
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
