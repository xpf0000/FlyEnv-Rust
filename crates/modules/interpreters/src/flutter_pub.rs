//! pub.dev lookup used by both Flutter project drawers.
use flyenv_core::download::{client, network, read_bounded, request_io};
use flyenv_shared::{Error, Result};
use futures_util::{StreamExt, stream};
use reqwest::{Client, Url};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;

#[derive(Deserialize)]
pub(super) struct Search {
    query: String,
}
#[derive(Deserialize)]
pub(super) struct Package {
    package: String,
}
#[derive(Serialize)]
pub(super) struct Results {
    total: usize,
    results: Vec<Entry>,
}
#[derive(Serialize)]
struct Entry {
    name: String,
    latest: String,
    description: String,
    homepage: String,
    repository: String,
}
#[derive(Serialize)]
pub(super) struct Versions {
    latest: String,
    versions: Vec<String>,
}

fn package_url(name: &str) -> Result<Url> {
    if name.is_empty() || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
        return Err(Error::new("package", "Invalid Dart package name"));
    }
    Url::parse(&format!("https://pub.dev/api/packages/{name}"))
        .map_err(|e| Error::new("package", e))
}
async fn fetch(client: &Client, url: Url) -> Result<Value> {
    let response = client
        .get(url.clone())
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|e| network(e.without_url()))?;
    if response.url() != &url {
        return Err(Error::new("source", "Unexpected pub.dev redirect"));
    }
    let bytes = read_bounded(
        response,
        16 * 1024 * 1024,
        Error::new("size", "pub.dev response too large"),
    )
    .await?;
    serde_json::from_slice(&bytes).map_err(|e| Error::new("pub", e))
}
fn field(v: &Value) -> String {
    v.as_str().unwrap_or_default().trim().to_owned()
}

pub(super) fn search(req: Search) -> Result<Results> {
    let q = req.query.trim();
    if q.is_empty() {
        return Ok(Results {
            total: 0,
            results: vec![],
        });
    }
    let url = Url::parse_with_params("https://pub.dev/api/search", [("q", q)])
        .map_err(|e| Error::new("query", e))?;
    request_io(async {
        let client = &client()?;
        let data = fetch(client, url).await?;
        Ok(details(&data, |url| fetch(client, url)).await)
    })
}

const DETAIL_LIMIT: usize = 25;
const PARALLEL: usize = if cfg!(windows) { 6 } else { DETAIL_LIMIT };

async fn details<F: Future<Output = Result<Value>>>(
    data: &Value,
    request: impl Fn(Url) -> F,
) -> Results {
    let names: Vec<_> = data["packages"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| field(&p["package"]))
        .filter(|n| !n.is_empty())
        .collect();
    let total = names.len();
    // Preserve search ranking and keep entries whose detail request failed.
    let results = stream::iter(names.into_iter().take(DETAIL_LIMIT))
        .map(|name| {
            let request = &request;
            async move {
                let data = match package_url(&name) {
                    Ok(url) => request(url).await.unwrap_or_default(),
                    Err(_) => Value::Null,
                };
                let spec = &data["latest"]["pubspec"];
                Entry {
                    name,
                    latest: field(&data["latest"]["version"]),
                    description: field(&spec["description"]),
                    homepage: field(&spec["homepage"]),
                    repository: field(&spec["repository"]),
                }
            }
        })
        .buffered(PARALLEL)
        .collect()
        .await;
    Results { total, results }
}
fn parse_versions(data: &Value) -> Versions {
    Versions {
        latest: field(&data["latest"]["version"]),
        versions: data["versions"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| field(&p["version"]))
            .filter(|n| !n.is_empty())
            .take(80)
            .collect(),
    }
}
pub(super) fn versions(req: Package) -> Result<Versions> {
    let name = req.package.trim();
    if name.is_empty() {
        return Ok(parse_versions(&Value::Null));
    }
    let url = package_url(name)?;
    request_io(async { Ok(parse_versions(&fetch(&client()?, url).await?)) })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(target_os = "macos")]
    #[test]
    fn first_25_start_together_keep_search_order_and_failed_rows() -> Result<()> {
        use std::{cell::Cell, task::Poll};
        assert!(search(Search { query: "  ".into() })?.results.is_empty());
        let data = serde_json::json!({"packages":(0..27)
            .map(|n|serde_json::json!({"package":format!("pkg{n}")})).collect::<Vec<_>>()});
        request_io(async {
            let started = Cell::new(0);
            let ready = Cell::new(false);
            let waiters = std::cell::RefCell::new(Vec::new());
            let mut pending = std::pin::pin!(details(&data, |url| {
                let number = started.get();
                started.set(number + 1);
                assert_eq!(
                    url.as_str(),
                    format!("https://pub.dev/api/packages/pkg{number}")
                );
                let gate = &ready;
                let waiting = &waiters;
                std::future::poll_fn(move |cx| {
                    if !gate.get() {
                        waiting.borrow_mut().push(cx.waker().clone());
                        return Poll::Pending;
                    }
                    if number == 5 {
                        return Poll::Ready(Err(Error::new("network", "fixture")));
                    }
                    Poll::Ready(Ok(serde_json::json!({"latest":{
                        "version":format!("{number}.0.0"),"pubspec":{"description":" package "}
                    }})))
                })
            }));
            assert!(futures_util::poll!(pending.as_mut()).is_pending());
            assert_eq!(started.get(), 25);
            ready.set(true);
            for waker in waiters.borrow_mut().drain(..) {
                waker.wake();
            }
            let result = pending.await;
            assert_eq!(result.total, 27);
            assert_eq!(result.results.len(), 25);
            for (i, entry) in result.results.iter().enumerate() {
                assert_eq!(entry.name, format!("pkg{i}"));
                if i == 5 {
                    assert!(entry.latest.is_empty() && entry.description.is_empty());
                } else {
                    assert_eq!(entry.latest, format!("{i}.0.0"));
                    assert_eq!(entry.description, "package");
                }
            }
            Ok(())
        })
    }
    #[test]
    fn rejects_paths_and_keeps_first_eighty() {
        assert!(package_url("../search").is_err());
        let data = serde_json::json!({"latest":{"version":"99"},"versions":(0..100).map(|n|serde_json::json!({"version":n.to_string()})).collect::<Vec<_>>()});
        let result = parse_versions(&data);
        assert_eq!(result.latest, "99");
        assert_eq!(result.versions.len(), 80);
        assert_eq!(result.versions[79], "79");
    }
    #[test]
    #[ignore = "queries public pub.dev API"]
    fn live_catalog() {
        let results = search(Search {
            query: "http".into(),
        })
        .unwrap();
        let row = results
            .results
            .iter()
            .find(|row| row.name == "http")
            .unwrap();
        let versions = versions(Package {
            package: row.name.clone(),
        })
        .unwrap();
        assert!(!versions.versions.is_empty() && !row.latest.is_empty());
        assert_eq!(row.latest, versions.latest);
    }
}
