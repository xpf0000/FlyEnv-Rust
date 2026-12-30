use super::{BIN, HOUR, Release, network, parse_sha256, release};
use flyenv_core::download::read_bounded;
use flyenv_shared::{Error, Result, lock};
use reqwest::redirect::Policy;
use serde_json::Value;
use std::{
    sync::{Arc, LazyLock, Mutex},
    time::{Duration, Instant},
};
use tokio::sync::OnceCell;

const API: &str = "https://api.github.com/repos/xpf0000/ntp-server/releases?page=1&per_page=1000";

#[derive(Debug)]
pub(super) struct Pin {
    pub row: Release,
    pub tag: String,
    pub digest: String,
}

fn select(item: &Value) -> Option<Pin> {
    for key in ["draft", "prerelease"] {
        if item.get(key).is_some_and(|flag| flag != false) {
            return None;
        }
    }
    let tag = item.get("tag_name")?.as_str()?;
    let row = release(tag)?;
    let name = format!("{BIN}.zip");
    let asset = item.get("assets")?.as_array()?.iter().find(|a| {
        a["name"] == name && a["state"] == "uploaded" && a["browser_download_url"] == row.url
    })?;
    let digest = parse_sha256(&asset.get("digest")?.as_str()?.to_ascii_lowercase()).ok()?;
    Some(Pin {
        row,
        tag: tag.into(),
        digest,
    })
}

async fn load() -> Result<Vec<Pin>> {
    let client = flyenv_core::download::client_builder()
        .https_only(true)
        .user_agent("FlyEnv")
        .redirect(Policy::none())
        .connect_timeout(Duration::from_secs(12))
        .build()
        .map_err(network)?;
    let response = client
        .get(API)
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(network)?
        .error_for_status()
        .map_err(network)?;
    if !response.status().is_success() {
        return Err(Error::new(
            "source",
            "NTP Server release metadata redirected",
        ));
    }
    let bytes = read_bounded(
        response,
        4 * 1024 * 1024,
        Error::new("size", "NTP Server catalog too large"),
    )
    .await?;
    let entries: Vec<Value> =
        serde_json::from_slice(&bytes).map_err(|e| Error::new("metadata", e))?;
    let mut rows: Vec<_> = entries.iter().filter_map(select).collect();
    rows.sort_by(|a, b| super::descending(&a.row.version, &b.row.version));
    let mut found: Vec<Pin> = Vec::new();
    for pin in rows {
        if found
            .last()
            .is_some_and(|p| p.row.version == pin.row.version)
        {
            continue;
        }
        // OnlineVersionFetchBase accepts the CDN redirect itself as proof
        // that the release exists. Do not follow it or download the ZIP here.
        if client
            .head(&pin.row.url)
            .timeout(Duration::from_secs(10))
            .send()
            .await
            .is_ok_and(|r| r.status().is_success() || r.status().is_redirection())
        {
            found.push(pin);
        }
    }
    Ok(found)
}

type Flight = Arc<OnceCell<Result<(Instant, Arc<Vec<Pin>>)>>>;
static CURRENT: LazyLock<Mutex<Flight>> = LazyLock::new(Mutex::default);

// One fill for concurrent list and install requests across transfer runtimes.
// A dropped initializer lets another waiter take over. Errors are shared by
// current waiters only, never by a later retry.
pub(super) async fn pins() -> Result<Arc<Vec<Pin>>> {
    shared(&CURRENT, load()).await
}

async fn shared(
    slot: &Mutex<Flight>,
    fetch: impl Future<Output = Result<Vec<Pin>>>,
) -> Result<Arc<Vec<Pin>>> {
    let flight = {
        let mut current = lock(slot)?;
        if let Some(result) = current.get()
            && !matches!(result, Ok((at, rows)) if at.elapsed() < HOUR && !rows.is_empty())
        {
            *current = Flight::default();
        }
        current.clone()
    };
    flight
        .get_or_init(|| async {
            let entries = tokio::time::timeout(Duration::from_secs(120), fetch)
                .await
                .map_err(|_| Error::new("timeout", "NTP Server catalog timed out"))??;
            Ok((Instant::now(), Arc::new(entries)))
        })
        .await
        .clone()
        .map(|(_, rows)| rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn one_request_for_concurrent_callers_and_fresh_retry_after_failure_or_drop() {
        use std::cell::Cell;
        let slot = Mutex::<Flight>::default();
        let calls = Cell::new(0);
        let fail = || async {
            calls.set(calls.get() + 1);
            tokio::task::yield_now().await;
            Err(Error::new("network", "fixture"))
        };
        flyenv_core::download::runtime().unwrap().block_on(async {
            let (first, second) = tokio::join!(shared(&slot, fail()), shared(&slot, fail()));
            assert_eq!(first.unwrap_err().code, "network");
            assert_eq!(second.unwrap_err().code, "network");
            assert_eq!(calls.get(), 1);
            let pending = shared(&slot, std::future::pending());
            assert!(
                tokio::time::timeout(Duration::from_millis(5), pending)
                    .await
                    .is_err()
            );
            let retry = shared(&slot, async {
                Ok(vec![select(&fixture("1.2.3")).unwrap()])
            })
            .await
            .unwrap();
            let reused = shared(&slot, fail()).await.unwrap();
            assert!(Arc::ptr_eq(&retry, &reused));
            assert_eq!(calls.get(), 1);
        });
    }

    fn fixture(tag: &str) -> Value {
        let name = format!("{BIN}.zip");
        let url = format!("https://github.com/xpf0000/ntp-server/releases/download/{tag}/{name}");
        json!({"tag_name": tag, "assets":[{"name":name, "state":"uploaded",
            "browser_download_url":url, "digest":format!("SHA256:{}", "AB".repeat(32))}]})
    }

    #[test]
    fn matches_exact_asset_and_original_tag_without_losing_adjacent_rows() {
        let mut entries = vec![fixture("v0.0.3"), fixture("0.0.10"), fixture("v0.0.01")];
        for (path, value) in [
            ("/draft", json!(true)),
            ("/prerelease", json!(true)),
            ("/assets/0/name", json!("wrong.zip")),
            ("/assets/0/state", json!("new")),
            ("/assets/0/digest", json!(null)),
            ("/assets/0/digest", json!("sha256:ff")),
            (
                "/assets/0/browser_download_url",
                fixture("v0.0.4")["assets"][0]["browser_download_url"].clone(),
            ),
            (
                "/assets/0/browser_download_url",
                json!("https://example.org/file.zip"),
            ),
        ] {
            let mut row = fixture("0.0.4");
            if path.starts_with("/assets") {
                *row.pointer_mut(path).unwrap() = value;
            } else {
                row[&path[1..]] = value;
            }
            entries.push(row);
        }
        let mut pins: Vec<_> = entries.iter().filter_map(select).collect();
        pins.sort_by(|a, b| super::super::descending(&a.row.version, &b.row.version));
        assert_eq!(pins.len(), 2);
        assert_eq!(pins[0].row.version, "0.0.10");
        assert!(pins[0].row.url.contains("/0.0.10/"));
        assert_eq!(pins[1].row.version, "0.0.3");
        assert!(pins[1].row.url.contains("/v0.0.3/"));
        assert_eq!(pins[1].digest, "ab".repeat(32));
    }
}

// Only the isolated UI fixture uses a previously observed GitHub pin. The
// normal catalog and release installer are exercised separately against GitHub.
#[cfg(all(test, target_arch = "aarch64"))]
#[test]
#[ignore = "arm64 window test with the verified official release, no GitHub API quota required"]
fn prepare_window_installation() -> Result<()> {
    use crate::{NtpModule, packages::install_and_wait};
    use flyenv_module_api::module::VersionProvider;
    use std::{env, path::PathBuf};
    let root = PathBuf::from(env::var_os("FLYENV_TEST_NTP_BASE").expect("private profile"));
    assert_eq!(root.canonicalize()?, root);
    assert_eq!(
        root.parent(),
        Some(env::temp_dir().canonicalize()?.as_path())
    );
    assert!(
        root.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("flyenv-ntp-live-")
    );
    let home = root.join("data");
    assert_eq!(home.canonicalize()?, home);
    std::fs::create_dir(home.join("ntp-server"))?;
    let pin = Pin {
        row: release("v0.0.3").unwrap(),
        tag: "v0.0.3".into(),
        digest: "17a8e14797b84a0592b65145619cb7b74a7af0829d157d21560e63ada0b44f78".into(),
    };
    lock(&CURRENT)?
        .set(Ok((Instant::now(), Arc::new(vec![pin]))))
        .unwrap();
    let module = NtpModule::new(&home)?;
    assert_eq!(module.catalog()?[0].version, "0.0.3");
    install_and_wait(&module, "0.0.3")?;
    Ok(())
}
