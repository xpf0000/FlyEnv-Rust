//! Apache publishes the current and historical versions in separate indexes.
//! Keep only one patch per minor, and never accept a download host from HTML.
use super::{ARCHIVE, CDN, archive_name, parts};
use flyenv_core::{
    download::{network, read_bounded, request_io},
    files::{checked_private_file, import_config},
};
use flyenv_shared::{Error, Result, preferences};
use reqwest::{Client, redirect::Policy};
use std::{
    collections::{BTreeMap, BTreeSet},
    os::unix::fs::MetadataExt,
    path::Path,
    time::{Duration, SystemTime},
};
use tokio::task::JoinSet;

const CACHE: &str = "apache-kafka-2.13.json";
const TTL: Duration = Duration::from_secs(3600);

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Release {
    pub version: String,
    pub cdn: bool,
}

impl Release {
    pub fn url(&self) -> String {
        let base = if self.cdn { CDN } else { ARCHIVE };
        format!("{base}/{}/{}", self.version, archive_name(&self.version))
    }
}

fn versions(html: &str) -> BTreeSet<[u32; 3]> {
    html.split("href=\"")
        .skip(1)
        .filter_map(|s| parts(s.split_once('/')?.0))
        .collect()
}

fn candidates(cdn: &str, archive: &str) -> Vec<Release> {
    let cdn = versions(cdn);
    let archive = versions(archive);
    let mut groups = BTreeMap::new();
    for &[major, minor, patch] in cdn.union(&archive) {
        groups.insert((major, minor), patch);
    }
    groups
        .into_iter()
        .rev()
        .map(|((major, minor), patch)| Release {
            version: format!("{major}.{minor}.{patch}"),
            cdn: cdn.contains(&[major, minor, patch]),
        })
        .collect()
}

async fn listing(client: &Client, base: &str) -> Result<String> {
    let response = client
        .get(format!("{base}/"))
        .timeout(Duration::from_secs(15))
        .send()
        .await
        .map_err(network)?;
    if !response.status().is_success() {
        return Err(Error::new("network", response.status()));
    }
    let data = read_bounded(
        response,
        1024 * 1024,
        Error::new("size", "Kafka index too large"),
    )
    .await?;
    String::from_utf8(data).map_err(|e| Error::new("metadata", e))
}

async fn available(client: Client, mut row: Release) -> Option<Release> {
    loop {
        if client
            .head(row.url())
            .timeout(Duration::from_secs(10))
            .send()
            .await
            .is_ok_and(|res| res.status().is_success() || res.status().is_redirection())
        {
            return Some(row);
        }
        if !row.cdn {
            return None;
        }
        row.cdn = false;
    }
}

async fn list(client: &Client) -> Vec<Release> {
    let (cdn, archive) = tokio::join!(listing(client, CDN), listing(client, ARCHIVE));
    let mut pending = JoinSet::new();
    let mut found = Vec::new();
    let rows = candidates(&cdn.unwrap_or_default(), &archive.unwrap_or_default());
    for row in rows {
        pending.spawn(available(client.clone(), row));
        if pending.len() >= 6
            && let Some(Ok(Some(row))) = pending.join_next().await
        {
            found.push(row);
        }
    }
    while let Some(result) = pending.join_next().await {
        if let Ok(Some(row)) = result {
            found.push(row);
        }
    }
    found.sort_by_cached_key(|r| std::cmp::Reverse(parts(&r.version)));
    found
}

async fn fetch() -> Result<Vec<Release>> {
    let client = flyenv_core::download::client_builder()
        .https_only(true)
        .user_agent("FlyEnv")
        .redirect(Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .build()
        .map_err(network)?;
    let rows = list(&client).await;
    if !rows.is_empty() {
        return Ok(rows);
    }
    tokio::time::sleep(Duration::from_millis(1500)).await;
    Ok(list(&client).await)
}

fn cached(root: &Path) -> Option<Vec<Release>> {
    let file = checked_private_file(&root.join(CACHE), root).ok()?;
    if SystemTime::now()
        .duration_since(file.metadata().ok()?.modified().ok()?)
        .ok()?
        >= TTL
    {
        return None;
    }
    let records: Vec<(String, bool)> = serde_json::from_str(&import_config(&file).ok()?).ok()?;
    let mut previous = None;
    if records.is_empty() {
        return None;
    }
    records
        .into_iter()
        .map(|(version, cdn)| {
            let [major, minor, _] = parts(&version)?;
            if previous
                .replace((major, minor))
                .is_some_and(|last| last <= (major, minor))
            {
                return None;
            }
            Some(Release { version, cdn })
        })
        .collect()
}

pub(super) fn catalog(root: &Path, verify: impl FnOnce() -> Result<()>) -> Result<Vec<Release>> {
    static FILL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let identity = || -> Result<_> {
        let metadata = root.symlink_metadata()?;
        if !metadata.is_dir() || root.canonicalize()? != root {
            return Err(Error::new("ownership", root.display()));
        }
        Ok((metadata.dev(), metadata.ino()))
    };
    let before = identity()?;
    if let Some(rows) = cached(root) {
        return Ok(rows);
    }
    request_io(async {
        let _guard = FILL.lock().await;
        if let Some(rows) = cached(root) {
            return Ok(rows);
        }
        let rows = tokio::time::timeout(Duration::from_secs(90), fetch())
            .await
            .unwrap_or_else(|_| Ok(Vec::new()))?;
        verify()?;
        if before != identity()? {
            return Err(Error::new("ownership", "Kafka catalog directory changed"));
        }
        if !rows.is_empty() {
            let records: Vec<_> = rows.iter().map(|r| (&r.version, r.cdn)).collect();
            if let Err(error) = preferences::write(root, CACHE, records) {
                eprintln!("Could not retain Kafka catalog: {error}");
            }
        }
        Ok(rows)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn latest_patch_per_minor_even_when_archive_is_newer() {
        let cdn = r#"href="4.2.1/" href="3.5.1/" href="3.4.8/" href="4.1.3/" href="4.1.3/""#;
        let archive =
            r#"href="3.5.2/" href="4.1.2/" href="4.2.1/" href="4.1.4-alpha/" href="bad/""#;
        let rows = candidates(cdn, archive);
        assert_eq!(
            rows.iter().map(Release::url).collect::<Vec<_>>(),
            [
                format!("{CDN}/4.2.1/kafka_2.13-4.2.1.tgz"),
                format!("{CDN}/4.1.3/kafka_2.13-4.1.3.tgz"),
                format!("{ARCHIVE}/3.5.2/kafka_2.13-3.5.2.tgz"),
            ]
        );
        assert_eq!(candidates("", archive).len(), 3);
        assert!(candidates("", "").is_empty());
    }

    #[test]
    fn cache_has_no_writable_url_or_permanent_empty_result() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        preferences::write(&root, CACHE, [("4.3.1", true), ("4.2.1", false)]).unwrap();
        let rows = catalog(&root, || panic!("cache miss")).unwrap();
        assert_eq!(rows[0].url(), format!("{CDN}/4.3.1/kafka_2.13-4.3.1.tgz"));
        preferences::write(&root, CACHE, [("4.3.1", true), ("4.3.0", false)]).unwrap();
        assert!(cached(&root).is_none());
        preferences::write(&root, CACHE, [("../4.3.1", false)]).unwrap();
        assert!(cached(&root).is_none());
    }

    #[test]
    #[ignore = "reads the live Apache Kafka indexes and checks release URLs with HEAD"]
    fn official_macos_index() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let rows = catalog(&root, || Ok(()))?;
        assert!(rows.iter().any(|r| r.version.starts_with("4.")));
        assert_eq!(rows, cached(&root).unwrap());
        for row in rows {
            let [major, minor, _] = parts(&row.version).unwrap();
            assert!(
                row.url()
                    .ends_with(&format!("/kafka_2.13-{}.tgz", row.version))
            );
            println!("Kafka {} ({major}.{minor}) {}", row.version, row.url());
        }
        Ok(())
    }
}
