use super::{HOUR, LIMIT, SITE, descending, filename, stable, url};
use flyenv_core::download::{network, parse_sha256, read_bounded};
use flyenv_shared::{Error, Result, lock};
use regex::Regex;
use reqwest::{Client, Response, StatusCode, redirect::Policy};
use serde_json::Value;
use std::{
    sync::{Arc, LazyLock, Mutex, OnceLock},
    time::{Duration, Instant},
};
use tokio::{sync::OnceCell, task::JoinSet};

const API: &str = "https://api.github.com/repos/fatedier/frp/releases?per_page=100";

#[derive(Debug)]
pub(super) struct Pin {
    pub version: String,
    pub size: Option<u64>,
    pub digest: Option<String>,
    // Without a publisher digest a disk cache alone is not trusted. Only
    // reuse the hash of a successful download during this metadata lifetime.
    pub observed: OnceLock<String>,
}

pub(super) fn select(item: &Value) -> Option<Pin> {
    if ["draft", "prerelease"]
        .iter()
        .any(|key| item.get(key).is_some_and(|flag| flag != false))
    {
        return None;
    }
    let value = item["tag_name"]
        .as_str()?
        .strip_prefix('v')
        .filter(|v| stable(v))?;
    let name = filename(value);
    let expected = url(value);
    let asset = item["assets"]
        .as_array()?
        .iter()
        .find(|a| a["name"] == name && a["browser_download_url"] == expected)?;
    let size = asset["size"].as_u64().filter(|n| (1..=LIMIT).contains(n))?;
    let digest = match &asset["digest"] {
        Value::Null => None,
        raw => Some(parse_sha256(raw.as_str()?).ok()?),
    };
    Some(Pin {
        version: value.into(),
        size: Some(size),
        digest,
        observed: OnceLock::new(),
    })
}

pub(super) fn feed(text: &str) -> Result<Vec<String>> {
    static TAG: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"/fatedier/frp/releases/tag/v([0-9]+\.[0-9]+\.[0-9]+)""#).unwrap()
    });
    let mut versions = Vec::new();
    for tag in TAG.captures_iter(text) {
        let v = &tag[1];
        if stable(v) && !versions.iter().any(|item| item == v) {
            versions.push(v.to_owned());
            if versions.len() == 10 {
                break;
            }
        }
    }
    if versions.is_empty() {
        return Err(Error::new(
            "catalog",
            "No stable FRP releases in the official feed",
        ));
    }
    Ok(versions)
}

pub(super) fn expanded(version: &str, html: &str) -> Option<Pin> {
    static HASH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"sha256:[0-9a-f]{64}\b").unwrap());
    let link = format!(
        "href=\"/fatedier/frp/releases/download/v{version}/{}\"",
        filename(version)
    );
    let row = html.split("</li>").find(|row| row.contains(&link))?;
    let digest = if row.contains("sha256:") {
        Some(parse_sha256(HASH.find(row)?.as_str()).ok()?)
    } else {
        None
    };
    Some(Pin {
        version: version.into(),
        size: None,
        digest,
        observed: OnceLock::new(),
    })
}

async fn read(response: Response) -> Result<Vec<u8>> {
    let reply = response.error_for_status().map_err(network)?;
    if !reply.status().is_success() {
        return Err(Error::new("source", "Unexpected FRP release redirect"));
    }
    read_bounded(
        reply,
        8 * 1024 * 1024,
        Error::new("size", "FRP metadata too large"),
    )
    .await
}

async fn page(client: &Client, url: String) -> Result<String> {
    let reply = client
        .get(url)
        .timeout(Duration::from_secs(15))
        .send()
        .await
        .map_err(network)?;
    String::from_utf8(read(reply).await?).map_err(|e| Error::new("metadata", e))
}

async fn fallback(client: &Client) -> Result<Vec<Pin>> {
    let tags = feed(&page(client, format!("{SITE}.atom")).await?)?;
    let mut jobs = JoinSet::new();
    for (index, value) in tags.into_iter().enumerate() {
        let client = client.clone();
        jobs.spawn(async move {
            let result = page(&client, format!("{SITE}/expanded_assets/v{value}")).await;
            (index, result.map(|html| expanded(&value, &html)))
        });
    }
    let mut results = Vec::new();
    while let Some(reply) = jobs.join_next().await {
        results.push(reply.map_err(|e| Error::new("network", e))?);
    }
    results.sort_by_key(|(index, _)| *index);
    partial(results.into_iter().map(|(_, item)| item))
}

pub(super) fn partial(responses: impl Iterator<Item = Result<Option<Pin>>>) -> Result<Vec<Pin>> {
    let mut pins = Vec::new();
    let mut failure = None;
    for item in responses {
        match item {
            Ok(Some(pin)) => pins.push(pin),
            Err(err) if failure.is_none() => failure = Some(err),
            _ => {}
        }
    }
    if pins.is_empty()
        && let Some(error) = failure
    {
        return Err(error);
    }
    Ok(pins)
}

async fn load() -> Result<Vec<Pin>> {
    let client = Client::builder()
        .https_only(true)
        .redirect(Policy::none())
        .user_agent("flyenv-frp-plugin")
        .connect_timeout(Duration::from_secs(12))
        .build()
        .map_err(network)?;
    let response = client
        .get(API)
        .header("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(network)?;
    let mut rows = match response.status() {
        StatusCode::FORBIDDEN | StatusCode::TOO_MANY_REQUESTS => fallback(&client).await?,
        _ => {
            let items: Vec<Value> = serde_json::from_slice(&read(response).await?)
                .map_err(|e| Error::new("metadata", e))?;
            items.iter().filter_map(select).collect()
        }
    };
    rows.sort_by(|a, b| descending(&a.version, &b.version));
    rows.dedup_by(|a, b| a.version == b.version);
    Ok(rows)
}

type Rows = Arc<Vec<Pin>>;

#[derive(Default)]
struct Catalog {
    flight: Arc<OnceCell<Result<Rows>>>,
    cached: Option<(Instant, Rows)>,
}

static CURRENT: LazyLock<Mutex<Catalog>> = LazyLock::new(Mutex::default);

pub(super) enum Query<'a> {
    Catalog,
    Refresh,
    Install(&'a str),
}

impl Query<'_> {
    fn accepts(&self, rows: &[Pin]) -> bool {
        match self {
            Self::Catalog => !rows.is_empty(),
            Self::Refresh => false,
            Self::Install(version) => rows.iter().any(|row| row.version == *version),
        }
    }
}

pub(super) async fn pins(query: Query<'_>) -> Result<Arc<Vec<Pin>>> {
    shared(&CURRENT, query, load()).await
}

async fn shared(
    slot: &Mutex<Catalog>,
    query: Query<'_>,
    fetch: impl Future<Output = Result<Vec<Pin>>>,
) -> Result<Arc<Vec<Pin>>> {
    let flight = {
        let current = lock(slot)?;
        if let Some((at, rows)) = &current.cached
            && at.elapsed() < HOUR
            && query.accepts(rows)
        {
            return Ok(rows.clone());
        }
        current.flight.clone()
    };
    let result = flight
        .get_or_init(|| async { fetch.await.map(Arc::new) })
        .await;
    // A late waiter cannot release a newer request. Keep the previous
    // trusted metadata available for installation if a refresh failed.
    let mut current = lock(slot)?;
    if Arc::ptr_eq(&current.flight, &flight) {
        current.flight = Arc::default();
        if let Ok(rows) = result {
            current.cached = Some((Instant::now(), rows.clone()));
        }
    }
    result.clone()
}

#[test]
fn both_plugins_join_one_catalog_and_failed_requests_release_it() {
    use std::cell::Cell;
    flyenv_core::download::runtime().unwrap().block_on(async {
        let slot = Mutex::<Catalog>::default();
        let calls = Cell::new(0);
        let fail = || async {
            calls.set(calls.get() + 1);
            tokio::task::yield_now().await;
            Err(Error::new("network", "fixture"))
        };
        let (a, b) = tokio::join!(
            shared(&slot, Query::Catalog, fail()),
            shared(&slot, Query::Catalog, fail())
        );
        assert!(a.is_err() && b.is_err());
        assert_eq!(calls.get(), 1);
        assert!(shared(&slot, Query::Catalog, fail()).await.is_err());
        assert_eq!(calls.get(), 2);
    });
}

#[test]
fn explicit_refresh_and_install_miss_requery_but_share_inflight_metadata() -> Result<()> {
    use std::cell::Cell;
    flyenv_core::download::runtime()?.block_on(async {
        let slot = Mutex::<Catalog>::default();
        let calls = Cell::new(0);
        let fetch = || async {
            calls.set(calls.get() + 1);
            tokio::task::yield_now().await;
            Ok(vec![Pin {
                version: format!("0.60.{}", calls.get()),
                size: None,
                digest: None,
                observed: OnceLock::new(),
            }])
        };
        let first = shared(&slot, Query::Catalog, fetch()).await?;
        let cached = shared(&slot, Query::Catalog, fetch()).await?;
        let hit = shared(&slot, Query::Install("0.60.1"), fetch()).await?;
        assert!(Arc::ptr_eq(&first, &cached) && Arc::ptr_eq(&cached, &hit));
        let (a, b) = tokio::join!(
            shared(&slot, Query::Refresh, fetch()),
            shared(&slot, Query::Refresh, fetch())
        );
        let a = a?;
        assert!(Arc::ptr_eq(&a, &b?));
        assert_eq!(a[0].version, "0.60.2");
        let offline = async { Err(Error::new("network", "fixture")) };
        assert!(shared(&slot, Query::Refresh, offline).await.is_err());
        let previous = shared(&slot, Query::Install("0.60.2"), fetch()).await?;
        assert!(Arc::ptr_eq(&a, &previous));
        let miss = shared(&slot, Query::Install("0.60.3"), fetch()).await?;
        assert_eq!(miss[0].version, "0.60.3");
        assert_eq!(calls.get(), 3);
        Ok(())
    })
}
