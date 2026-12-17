//! Original plugins/llamacpp/fork/release.ts and render/controller.ts.
//! Keep immutable, trusted pins in memory only. Never accept an asset URL
//! or checksum from the renderer or a previous installation manifest.
mod promotion;

use super::{Channel, LIMIT, Variant, valid};
use flyenv_core::download::{network, parse_sha256, read_bounded};
use flyenv_shared::{Error, Result, lock};
use reqwest::{Client, redirect::Policy};
use serde::{Deserialize, de::DeserializeOwned};
use std::{
    collections::BTreeSet,
    sync::{Arc, LazyLock, Mutex},
    time::{Duration, Instant},
};
use tokio::sync::OnceCell;

const PAGE_LIMIT: u8 = 10;
const FEED: &str = "https://api.github.com/repos/ggml-org/llama.cpp/releases";
const SITE: &str = "https://github.com/ggml-org/llama.cpp/releases/download";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    prerelease: bool,
    #[serde(default)]
    draft: bool,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    size: u64,
    digest: Option<String>,
}

fn variant(tag: &str, asset: &Asset) -> Option<Variant> {
    if !valid(tag) || asset.size > LIMIT {
        return None;
    }
    let name = &asset.name;
    let stem = [".tar.gz", ".tgz", ".zip"]
        .iter()
        .find_map(|&suffix| name.strip_suffix(suffix))?;
    if stem != "llama-bin-macos-arm64" && stem != format!("llama-{tag}-bin-macos-arm64") {
        return None;
    }
    let url = format!("{SITE}/{tag}/{name}");
    if asset.browser_download_url != url {
        return None;
    }
    let sha256 = match asset.digest.as_deref() {
        Some(digest) => Some(parse_sha256(&digest.trim().to_ascii_lowercase()).ok()?),
        None => None,
    };
    Some(Variant {
        release: tag.into(),
        promoted_as: None,
        asset_name: name.clone(),
        asset_url: url,
        size: asset.size,
        sha256,
    })
}

// Stop only after matching a release with an actual arm64 Metal asset.
// Nightly releases may occupy several full pages before the first stable tag.
async fn pages<F, P>(
    channel: Channel,
    mut get: impl FnMut(u8) -> F,
    mut promoted: impl FnMut(Release) -> P,
) -> Result<Vec<Variant>>
where
    F: Future<Output = Result<Vec<Release>>>,
    P: Future<Output = Result<Option<Variant>>>,
{
    let mut promotion_error = None;
    for page in 1..=PAGE_LIMIT {
        let items = get(page).await?;
        if items.is_empty() {
            return promotion_error.map_or_else(|| Ok(Vec::new()), Err);
        }
        let mut seen = BTreeSet::new();
        let mut rows = Vec::new();
        for release in items {
            if release.draft || release.prerelease != (channel == Channel::Prerelease) {
                continue;
            }
            let direct = release
                .assets
                .iter()
                .find_map(|asset| variant(&release.tag_name, asset));
            let row = match direct {
                None if channel == Channel::Stable => match promoted(release).await {
                    Ok(row) => row,
                    Err(error) => {
                        promotion_error.get_or_insert(error);
                        None
                    }
                },
                _ => direct,
            };
            if let Some(row) = row
                && seen.insert(row.release.clone())
            {
                rows.push(row);
            }
        }
        if !rows.is_empty() || channel == Channel::Prerelease {
            return Ok(rows);
        }
    }
    Err(Error::new(
        "catalogWindow",
        promotion_error.map_or_else(
            || "GitHub's release window contains no stable llama.cpp Metal build".into(),
            |error| error.message,
        ),
    ))
}

async fn api<T: DeserializeOwned>(client: &Client, path: String) -> Result<T> {
    let response = client
        .get(path)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .await
        .map_err(network)?
        .error_for_status()
        .map_err(network)?;
    if !response.status().is_success() {
        return Err(Error::new(
            "catalog",
            "Unexpected llama.cpp release redirect",
        ));
    }
    let bytes = read_bounded(
        response,
        64 * 1024 * 1024,
        Error::new("catalog", "llama.cpp metadata too large"),
    )
    .await?;
    serde_json::from_slice(&bytes).map_err(|e| Error::new("catalog", e))
}

async fn load(channel: Channel) -> Result<Vec<Variant>> {
    if !cfg!(target_arch = "aarch64") {
        return Ok(Vec::new());
    }
    let client = Client::builder()
        .https_only(true)
        .redirect(Policy::none())
        .user_agent("flyenv-llama-cpp-plugin")
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(network)?;
    let result = pages(
        channel,
        |page| api(&client, format!("{FEED}?per_page=100&page={page}")),
        |release| promotion::resolve(&client, release),
    )
    .await;
    let Err(window) = &result else {
        return result;
    };
    if window.code != "catalogWindow" {
        return result;
    }
    let release: Release = api(&client, format!("{FEED}/latest")).await?;
    if release.prerelease || release.draft {
        return result;
    }
    let selected = release
        .assets
        .iter()
        .find_map(|asset| variant(&release.tag_name, asset));
    let build = match selected {
        Some(row) => Some(row),
        None => promotion::resolve(&client, release).await?,
    };
    build.map(|row| vec![row]).ok_or_else(|| window.clone())
}

pub(super) type Rows = Arc<Vec<Variant>>;
#[derive(Default)]
struct Slot {
    cached: Option<(Instant, Rows)>,
    flight: Arc<OnceCell<Result<Rows>>>,
}
static STABLE: LazyLock<Mutex<Slot>> = LazyLock::new(Mutex::default);
static NIGHTLY: LazyLock<Mutex<Slot>> = LazyLock::new(Mutex::default);

pub(super) async fn releases(channel: Channel, refresh: bool) -> Result<Rows> {
    let slot = match channel {
        Channel::Stable => &STABLE,
        Channel::Prerelease => &NIGHTLY,
    };
    fetch(slot, refresh, load(channel)).await
}

async fn fetch(
    slot: &Mutex<Slot>,
    refresh: bool,
    query: impl Future<Output = Result<Vec<Variant>>>,
) -> Result<Rows> {
    let flight = {
        let state = lock(slot)?;
        if !refresh
            && let Some((at, rows)) = &state.cached
            && at.elapsed() < Duration::from_secs(3600)
        {
            return Ok(rows.clone());
        }
        state.flight.clone()
    };
    let result = flight
        .get_or_init(|| async { query.await.map(Arc::new) })
        .await;
    let mut state = lock(slot)?;
    if Arc::ptr_eq(&state.flight, &flight) {
        state.flight = Arc::default();
        if let Ok(rows) = result {
            state.cached = Some((Instant::now(), rows.clone()))
        }
    }
    result.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    fn asset(tag: &str, name: &str) -> Asset {
        Asset {
            name: name.into(),
            browser_download_url: format!("{SITE}/{tag}/{name}"),
            size: 128,
            digest: None,
        }
    }
    fn release(pre: bool) -> Release {
        Release {
            tag_name: "b4000".into(),
            prerelease: pre,
            draft: false,
            assets: vec![asset("b4000", "llama-b4000-bin-macos-arm64.tar.gz")],
        }
    }
    #[test]
    fn exact_origin_arch_tag_and_digest() {
        let name = "llama-bin-macos-arm64.zip";
        let mut valid = asset("b4000", name);
        valid.digest = Some(format!("sha256:{}", "A".repeat(64)));
        assert_eq!(
            variant("b4000", &valid).unwrap().sha256.unwrap(),
            "a".repeat(64)
        );
        for name in [
            "llama-b4001-bin-macos-arm64.tgz",
            "llama-bin-macos-x64.zip",
            "llama-bin-macos-arm64.zip/other",
            "../llama-bin-macos-arm64.zip",
        ] {
            assert!(variant("b4000", &asset("b4000", name)).is_none());
        }
        for tag in ["", "..", "../b4000", "b4000?x", "/tmp"] {
            assert!(variant(tag, &asset(tag, name)).is_none());
        }
        let mut bad = asset("b4000", name);
        bad.digest = Some("sha256:no".into());
        assert!(variant("b4000", &bad).is_none());
        let mut foreign = asset("b4000", name);
        foreign.browser_download_url = foreign
            .browser_download_url
            .replace("github.com", "user@github.com");
        assert!(variant("b4000", &foreign).is_none());
        assert!(variant("b4000", &asset("b4001", name)).is_none());
    }
    #[test]
    fn stable_skips_nightly_pages_and_empty_metal_rows() -> Result<()> {
        flyenv_core::download::runtime()?.block_on(async {
            let get = |page| async move {
                match page {
                    1 => Ok((0..100).map(|_| release(true)).collect()),
                    2 => Ok(vec![Release {
                        assets: vec![],
                        ..release(false)
                    }]),
                    3 => Ok(vec![release(false)]),
                    _ => panic!("extra page"),
                }
            };
            assert_eq!(
                pages(Channel::Stable, get, |_| async { Ok(None) }).await?[0].release,
                "b4000"
            );
            assert!(
                pages(
                    Channel::Prerelease,
                    |page| async move {
                        assert_eq!(page, 1);
                        Ok(vec![release(false)])
                    },
                    |_| async { Ok(None) }
                )
                .await?
                .is_empty()
            );
            let n = Cell::new(0);
            let exhausted = pages(
                Channel::Stable,
                |i| {
                    n.set(i);
                    async { Ok(vec![release(true)]) }
                },
                |_| async { Ok(None) },
            )
            .await;
            assert_eq!(exhausted.unwrap_err().code, "catalogWindow");
            assert_eq!(n.get(), PAGE_LIMIT);
            Ok(())
        })
    }
    #[test]
    fn bad_promotion_does_not_hide_a_direct_official_release() -> Result<()> {
        flyenv_core::download::runtime()?.block_on(async {
            let get = |_| async {
                let broken = Release {
                    tag_name: "v1.2.0".into(),
                    assets: Vec::new(),
                    ..release(false)
                };
                Ok(vec![broken, release(false)])
            };
            let rows = pages(Channel::Stable, get, |_| async {
                Err(Error::new("checksum", "bad pointer"))
            })
            .await?;
            assert_eq!(rows[0].release, "b4000");
            Ok(())
        })
    }
    #[test]
    fn invalid_pointer_does_not_suppress_latest_fallback_at_the_window_limit() -> Result<()> {
        flyenv_core::download::runtime()?.block_on(async {
            let get = |page| async move {
                let row = if page == 1 {
                    Release {
                        tag_name: "v1.2.0".into(),
                        assets: Vec::new(),
                        ..release(false)
                    }
                } else {
                    release(true)
                };
                Ok(vec![row])
            };
            let error = pages(Channel::Stable, get, |_| async {
                Err(Error::new("checksum", "bad pointer"))
            })
            .await
            .unwrap_err();
            assert_eq!(error.code, "catalogWindow");
            assert_eq!(error.message, "bad pointer");
            Ok(())
        })
    }
    #[test]
    fn concurrent_refresh_and_failed_retry_keep_the_prior_snapshot() -> Result<()> {
        flyenv_core::download::runtime()?.block_on(async {
            let slot = Mutex::<Slot>::default();
            let calls = Cell::new(0);
            let load = || async {
                calls.set(calls.get() + 1);
                tokio::task::yield_now().await;
                Ok(Vec::new())
            };
            let (a, b) = tokio::join!(fetch(&slot, true, load()), fetch(&slot, true, load()));
            let a = a?;
            assert!(Arc::ptr_eq(&a, &b?));
            assert_eq!(calls.get(), 1);
            assert!(
                fetch(&slot, true, async { Err(Error::new("network", "offline")) })
                    .await
                    .is_err()
            );
            assert!(Arc::ptr_eq(&a, &fetch(&slot, false, load()).await?));
            assert_eq!(calls.get(), 1);
            Ok(())
        })
    }
}
