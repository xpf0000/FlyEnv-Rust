use super::{
    PAGE_SIZE, client, invalid, proxy_key, resolver, same_hub, send, sha256, split_url,
    valid_component, valid_model_path, valid_repo,
};
use flyenv_core::download::{read_bounded, request_io};
use flyenv_shared::{Error, Result, lock};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    future::Future,
    sync::{Arc, Mutex},
    time::Instant,
};
use tokio::sync::OnceCell;

const MAX_PAGES: usize = 100;
const MAX_FILES: usize = 50_000;
const MAX_JSON: usize = 8 * 1024 * 1024;
const MAX_CACHE: usize = 128;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    pub repo_id: String,
    pub revision: String,
    pub path: String,
}

impl Selection {
    pub(super) fn validate(&self) -> Result<()> {
        if !valid_repo(&self.repo_id)
            || !valid_component(&self.revision)
            || !valid_model_path(&self.path)
        {
            return Err(invalid("Only public GGUF model downloads are supported"));
        }
        Ok(())
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HubModel {
    pub id: String,
    pub downloads: u64,
    pub likes: u64,
    pub last_modified: Option<String>,
    pub license: Option<String>,
    pub pipeline_tag: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HubFile {
    #[serde(flatten)]
    pub selection: Selection,
    pub size: u64,
    pub sha256: Option<String>,
    pub download_url: String,
    pub license: Option<String>,
}

#[derive(Deserialize)]
struct Model {
    id: String,
    downloads: Option<u64>,
    likes: Option<u64>,
    #[serde(rename = "lastModified")]
    last_modified: Option<String>,
    #[serde(rename = "cardData")]
    card: Option<Card>,
    pipeline_tag: Option<String>,
}

#[derive(Deserialize)]
struct Card {
    license: Option<serde_json::Value>,
}

fn card_license(value: serde_json::Value) -> Option<String> {
    fn acceptable(value: &str) -> bool {
        !value.is_empty() && value.len() <= 200 && !value.chars().any(char::is_control)
    }
    match value {
        serde_json::Value::String(value) if acceptable(&value) => Some(value),
        serde_json::Value::Array(items) => {
            let license = items
                .iter()
                .filter_map(serde_json::Value::as_str)
                .filter(|value| acceptable(value))
                .take(8)
                .collect::<Vec<_>>()
                .join(", ");
            (!license.is_empty()).then_some(license)
        }
        _ => None,
    }
}

#[derive(Deserialize)]
pub(super) struct Item {
    #[serde(rename = "type")]
    kind: String,
    path: String,
    size: Option<u64>,
    lfs: Option<Lfs>,
}
#[derive(Deserialize)]
struct Lfs {
    oid: Option<String>,
    size: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Search(String, u32, String),
    Tree(String, String, String),
}

enum Rows {
    Search(Vec<HubModel>),
    Tree(Vec<HubFile>),
}

type Data = Arc<Rows>;
type Flight = Arc<OnceCell<Result<Data>>>;

#[derive(Default)]
struct Cache {
    generation: u64,
    ready: BTreeMap<Key, (Instant, Data)>,
    pending: BTreeMap<(Key, bool), Flight>,
}

#[derive(Default)]
pub struct Hub(Mutex<Cache>);

impl Hub {
    async fn cached(
        &self,
        key: Key,
        refresh: bool,
        load: impl Future<Output = Result<Rows>>,
    ) -> Result<Data> {
        let flight_key = (key.clone(), refresh);
        let (generation, flight) = {
            let mut cache = lock(&self.0)?;
            if !refresh && let Some((_, rows)) = cache.ready.get(&key) {
                return Ok(Arc::clone(rows));
            }
            cache
                .pending
                .retain(|_, flight| Arc::strong_count(flight) > 1);
            if cache.pending.len() >= MAX_CACHE && !cache.pending.contains_key(&flight_key) {
                return Err(Error::new("busy", "Too many Hugging Face requests"));
            }
            (
                cache.generation,
                Arc::clone(cache.pending.entry(flight_key.clone()).or_default()),
            )
        };
        flight
            .get_or_init(|| async {
                let result = load.await.map(Arc::new);
                let mut cache = lock(&self.0)?;
                // Only a successful current refresh invalidates the caches.
                // Old flights still complete for their callers but do not
                // repopulate invalidated pages.
                if cache.generation == generation
                    && cache
                        .pending
                        .get(&flight_key)
                        .is_some_and(|f| Arc::ptr_eq(f, &flight))
                {
                    cache.pending.remove(&flight_key);
                    if let Ok(rows) = &result {
                        if refresh {
                            cache.generation = cache.generation.wrapping_add(1);
                            cache.ready.clear();
                            cache.pending.clear();
                        }
                        if cache.ready.len() >= MAX_CACHE
                            && let Some(oldest) = cache
                                .ready
                                .iter()
                                .min_by_key(|(_, value)| value.0)
                                .map(|(key, _)| key.clone())
                        {
                            cache.ready.remove(&oldest);
                        }
                        cache.ready.insert(key, (Instant::now(), Arc::clone(rows)));
                    }
                }
                result
            })
            .await
            .clone()
    }

    pub fn search(
        &self,
        query: &str,
        page: u32,
        refresh: bool,
        proxy: Option<&str>,
    ) -> Result<Vec<HubModel>> {
        let query = query.trim();
        let url = search_url(query, page)?;
        let key = Key::Search(query.to_owned(), page, proxy_key(proxy));
        let result = request_io(self.cached(key, refresh, async {
            let client = client(proxy, true)?;
            let (bytes, _, _) = json(&client, url, proxy, false).await?;
            let raw: Vec<Model> = serde_json::from_slice(&bytes).map_err(invalid)?;
            if raw.len() > PAGE_SIZE as usize {
                return Err(invalid("Too many Hub search results"));
            }
            Ok(Rows::Search(
                raw.into_iter()
                    .filter(|m| valid_repo(&m.id))
                    .map(|model| HubModel {
                        id: model.id,
                        downloads: model.downloads.unwrap_or(0),
                        likes: model.likes.unwrap_or(0),
                        last_modified: model.last_modified,
                        license: model
                            .card
                            .and_then(|card| card.license)
                            .and_then(card_license),
                        pipeline_tag: model.pipeline_tag,
                    })
                    .collect(),
            ))
        }))?;
        match result.as_ref() {
            Rows::Search(rows) => Ok(rows.clone()),
            Rows::Tree(_) => Err(invalid("Unexpected cached search response")),
        }
    }

    pub fn files(
        &self,
        repo: &str,
        revision: &str,
        refresh: bool,
        proxy: Option<&str>,
    ) -> Result<Vec<HubFile>> {
        request_io(self.files_async(repo, revision, refresh, proxy))
    }

    fn license(&self, repo: &str, proxy: Option<&str>) -> Result<Option<String>> {
        let proxy_key = proxy_key(proxy);
        let cache = lock(&self.0)?;
        Ok(cache
            .ready
            .iter()
            .filter(|(key, _)| matches!(key, Key::Search(_, _, proxy) if proxy == &proxy_key))
            .filter_map(|(_, (_, value))| match value.as_ref() {
                Rows::Search(models) => models
                    .iter()
                    .find(|model| model.id == repo)
                    .and_then(|model| model.license.clone()),
                Rows::Tree(_) => None,
            })
            .next())
    }

    pub(super) async fn files_async(
        &self,
        repo: &str,
        revision: &str,
        refresh: bool,
        proxy: Option<&str>,
    ) -> Result<Vec<HubFile>> {
        let first = tree_url(repo, revision)?;
        let key = Key::Tree(repo.to_owned(), revision.to_owned(), proxy_key(proxy));
        let result = self
            .cached(key, refresh, async {
                let client = client(proxy, true)?;
                let rows = pages(first, |url, allow_alias| {
                    let client = &client;
                    async move {
                        let (bytes, next, effective) =
                            json(client, url, proxy, allow_alias).await?;
                        Ok((
                            serde_json::from_slice(&bytes).map_err(invalid)?,
                            next,
                            effective,
                        ))
                    }
                })
                .await?;
                Ok(Rows::Tree(
                    rows.into_iter()
                        .filter_map(|item| {
                            let selection = Selection {
                                repo_id: repo.to_owned(),
                                revision: revision.to_owned(),
                                path: item.path,
                            };
                            let url = resolver(&selection, revision).ok()?;
                            Some(HubFile {
                                download_url: url.to_string(),
                                size: item
                                    .lfs
                                    .as_ref()
                                    .and_then(|lfs| lfs.size)
                                    .or(item.size)
                                    .unwrap_or(0),
                                sha256: item
                                    .lfs
                                    .as_ref()
                                    .and_then(|lfs| lfs.oid.as_deref())
                                    .and_then(sha256),
                                selection,
                                license: None,
                            })
                        })
                        .collect(),
                ))
            })
            .await?;
        match result.as_ref() {
            Rows::Tree(rows) => {
                let license = self.license(repo, proxy)?;
                Ok(rows
                    .iter()
                    .cloned()
                    .map(|mut file| {
                        file.license.clone_from(&license);
                        file
                    })
                    .collect())
            }
            Rows::Search(_) => Err(invalid("Unexpected cached model tree")),
        }
    }
}

pub(super) fn search_url(trimmed: &str, page: u32) -> Result<Url> {
    let skip = page
        .checked_mul(PAGE_SIZE)
        .ok_or_else(|| invalid("Page number is too large"))?;
    if trimmed.len() > 4096 {
        return Err(invalid("Hub query is too large"));
    }
    let mut url = split_url(&["api"], "models")?;
    let mut query = url.query_pairs_mut();
    if !trimmed.is_empty() {
        query.append_pair("search", trimmed);
    }
    query
        .append_pair("filter", "gguf")
        .append_pair("limit", &PAGE_SIZE.to_string())
        .append_pair("sort", "downloads")
        .append_pair("direction", "-1")
        .append_pair("skip", &skip.to_string());
    // The default Hub list omits cardData and lastModified even for a model
    // with a published license. Request only the fields used by the UI.
    for field in [
        "cardData",
        "lastModified",
        "downloads",
        "likes",
        "pipeline_tag",
    ] {
        query.append_pair("expand[]", field);
    }
    drop(query);
    Ok(url)
}

pub(super) fn tree_url(repo: &str, revision: &str) -> Result<Url> {
    if !valid_repo(repo) || !valid_component(revision) {
        return Err(invalid("Invalid Hub repository or revision"));
    }
    let (owner, repo) = repo
        .split_once('/')
        .ok_or_else(|| invalid("Invalid Hub repository"))?;
    let mut url = split_url(&["api", "models", owner, repo, "tree"], revision)?;
    url.query_pairs_mut().append_pair("recursive", "true");
    Ok(url)
}

pub(super) fn next_from_link(link: &str) -> Option<&str> {
    let mut remaining = link;
    while let Some((_, target)) = remaining.split_once('<') {
        let (url, after) = target.split_once('>')?;
        let parameters = after.split('<').next()?.trim_end().trim_end_matches(',');
        if parameters
            .split(';')
            .filter_map(|p| p.trim().split_once('='))
            .any(|(k, v)| {
                k.trim().eq_ignore_ascii_case("rel")
                    && v.trim()
                        .trim_matches('"')
                        .split_ascii_whitespace()
                        .any(|token| token.eq_ignore_ascii_case("next"))
            })
        {
            return Some(url);
        }
        remaining = after;
    }
    None
}

async fn json(
    client: &reqwest::Client,
    mut url: Url,
    proxy: Option<&str>,
    allow_alias: bool,
) -> Result<(Vec<u8>, Option<String>, Url)> {
    let enabled = proxy.is_some_and(|value| !value.is_empty());
    if !same_hub(&url) {
        return Err(invalid("Invalid Hub origin"));
    }
    let mut response = send(client, &url, true, enabled).await?;
    // Hugging Face may redirect a renamed repository's first tree request
    // to its new identity. Pagination after that stays on the canonical tree.
    if allow_alias && response.status().as_u16() == 307 {
        let target = response
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|location| url.join(location).ok())
            .filter(|target| tree_alias(&url, target))
            .ok_or_else(|| invalid("Invalid Hugging Face repository redirect"))?;
        url = target;
        response = send(client, &url, true, enabled).await?;
    }
    if !response.status().is_success() {
        return Err(invalid("Unexpected Hugging Face catalog redirect"));
    }
    let next = response
        .headers()
        .get_all("link")
        .iter()
        .find_map(|link| next_from_link(link.to_str().ok()?).map(str::to_owned));
    let bytes = read_bounded(
        response,
        MAX_JSON,
        invalid("Hub response exceeds the metadata limit"),
    )
    .await
    .map_err(|error| {
        if error.code == "network" {
            super::net_error(enabled, "Could not read the response")
        } else {
            error
        }
    })?;
    Ok((bytes, next, url))
}

fn tree_alias(from: &Url, to: &Url) -> bool {
    fn parts(url: &Url) -> Option<(&str, &str, &str)> {
        let parts: Vec<_> = url.path_segments()?.collect();
        match parts.as_slice() {
            ["api", "models", owner, repo, "tree", revision]
                if valid_component(owner) && valid_component(repo) && valid_component(revision) =>
            {
                Some((owner, repo, revision))
            }
            _ => None,
        }
    }
    same_hub(to)
        && to.fragment().is_none()
        && to.query() == from.query()
        && parts(from)
            .zip(parts(to))
            .is_some_and(|(from, to)| from.2 == to.2)
}

pub(super) async fn pages<F: Future<Output = Result<(Vec<Item>, Option<String>, Url)>>>(
    first: Url,
    mut fetch: impl FnMut(Url, bool) -> F,
) -> Result<Vec<Item>> {
    let mut expected = first.path().to_owned();
    let mut seen = BTreeSet::new();
    let mut known = BTreeSet::new();
    let mut result = Vec::new();
    let mut current = first;
    for page in 0..MAX_PAGES {
        if !seen.insert(current.clone()) {
            return Err(invalid("Hugging Face file listing pagination loop"));
        }
        let (items, next, effective) = fetch(current.clone(), page == 0).await?;
        if effective != current {
            if page != 0 || !tree_alias(&current, &effective) {
                return Err(invalid("Invalid Hugging Face repository redirect"));
            }
            expected = effective.path().to_owned();
            seen.insert(effective.clone());
        }
        for file in items
            .into_iter()
            .filter(|file| file.kind == "file" && valid_model_path(&file.path))
        {
            if result.len() == MAX_FILES {
                return Err(invalid("Hugging Face model tree exceeds the file limit"));
            }
            if known.insert(file.path.clone()) {
                result.push(file);
            }
        }
        let Some(next) = next else { return Ok(result) };
        let next = effective
            .join(&next)
            .map_err(|_| invalid("Invalid Hugging Face file listing continuation"))?;
        if !same_hub(&next) || next.path() != expected || next.fragment().is_some() {
            return Err(invalid("Invalid Hugging Face file listing continuation"));
        }
        current = next;
    }
    Err(invalid("Hugging Face model tree exceeds the page limit"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, time::Duration};

    fn rows(id: &str) -> Rows {
        Rows::Search(vec![HubModel {
            id: id.into(),
            downloads: 0,
            likes: 0,
            last_modified: None,
            license: None,
            pipeline_tag: None,
        }])
    }

    fn ids(data: &Data) -> Vec<&str> {
        match data.as_ref() {
            Rows::Search(models) => models.iter().map(|item| item.id.as_str()).collect(),
            Rows::Tree(_) => panic!("unexpected rows"),
        }
    }

    #[test]
    fn requests_coalesce_and_failed_refresh_preserves_the_previous_page() {
        request_io(async {
            let hub = Hub::default();
            let key = Key::Search("model".into(), 1, "".into());
            let calls = Cell::new(0);
            let read = || async {
                calls.set(calls.get() + 1);
                tokio::time::sleep(Duration::from_millis(15)).await;
                Ok(rows("test/first"))
            };
            let (a, b) = tokio::join!(
                hub.cached(key.clone(), false, read()),
                hub.cached(key.clone(), false, read()),
            );
            assert_eq!(calls.get(), 1);
            assert!(Arc::ptr_eq(&a?, &b?));
            assert!(
                hub.cached(key.clone(), true, async { Err(invalid("offline")) })
                    .await
                    .is_err()
            );
            assert_eq!(
                ids(&hub
                    .cached(key, false, async { panic!("missing cached page") })
                    .await?),
                ["test/first"]
            );
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn a_pre_refresh_request_cannot_repopulate_stale_pages() {
        request_io(async {
            let hub = Hub::default();
            let stale = Key::Search("old".into(), 0, "".into());
            let refresh = Key::Search("fresh".into(), 0, "".into());
            let (release, start) = tokio::sync::oneshot::channel();
            let (a, b) = tokio::join!(
                hub.cached(stale.clone(), false, async {
                    start.await.map_err(invalid)?;
                    Ok(rows("prior/model"))
                }),
                async {
                    let fresh = hub
                        .cached(refresh, true, async { Ok(rows("fresh/model")) })
                        .await?;
                    release.send(()).ok();
                    Ok::<_, Error>(fresh)
                },
            );
            assert_eq!(ids(&a?), ["prior/model"]);
            assert_eq!(ids(&b?), ["fresh/model"]);
            assert_eq!(
                ids(&hub
                    .cached(stale, false, async { Ok(rows("current/model")) })
                    .await?),
                ["current/model"]
            );
            Ok(())
        })
        .unwrap();
    }
}
