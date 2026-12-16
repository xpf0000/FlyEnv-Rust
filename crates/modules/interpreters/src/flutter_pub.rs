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
        let names: Vec<_> = data["packages"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| field(&p["package"]))
            .filter(|n| !n.is_empty())
            .collect();
        let total = names.len();
        // Preserve search ranking and keep entries whose detail request failed.
        let results = stream::iter(names.into_iter().take(25))
            .map(|name| async move {
                let result: Result<_> = async { fetch(client, package_url(&name)?).await }.await;
                let data = result.unwrap_or_default();
                let spec = &data["latest"]["pubspec"];
                Entry {
                    name,
                    latest: field(&data["latest"]["version"]),
                    description: field(&spec["description"]),
                    homepage: field(&spec["homepage"]),
                    repository: field(&spec["repository"]),
                }
            })
            .buffered(6)
            .collect()
            .await;
        Ok(Results { total, results })
    })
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
