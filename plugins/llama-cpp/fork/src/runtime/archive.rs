//! Runtime archives retain the original size and optional SHA-256 checks.
mod tree;
pub(super) use tree::extract;

use super::{LIMIT, Variant};
use flyenv_core::download::{InstallContext, network, write_verified};
use flyenv_shared::{Error, Result};
use reqwest::{Client, redirect::Policy};
use std::{
    fs::{self},
    path::Path,
    time::Duration,
};

pub(super) fn client() -> Result<Client> {
    Client::builder()
        .https_only(true)
        .user_agent("flyenv-llama-cpp-plugin")
        .redirect(Policy::custom(|attempt| {
            let url = attempt.url();
            if attempt.previous().len() <= 5
                && url.scheme() == "https"
                && url.port().is_none()
                && url.username().is_empty()
                && url.password().is_none()
                && matches!(
                    url.host_str(),
                    Some(
                        "github.com"
                            | "release-assets.githubusercontent.com"
                            | "objects.githubusercontent.com"
                            | "github-releases.githubusercontent.com"
                    )
                )
            {
                attempt.follow()
            } else {
                attempt.error("Unexpected llama.cpp archive redirect")
            }
        }))
        .connect_timeout(Duration::from_secs(12))
        .read_timeout(Duration::from_secs(60))
        .build()
        .map_err(network)
}

fn size_matches(actual: u64, expected: u64) -> bool {
    (1..=LIMIT).contains(&actual) && (expected == 0 || expected == actual)
}

pub(super) async fn download(
    pin: &Variant,
    package: &Path,
    cache: &Path,
    ctx: &InstallContext,
) -> Result<()> {
    let initial = super::directory(cache)?;
    let check = || {
        ctx.ensure_active()?;
        if super::directory(cache)? != initial {
            return Err(super::invalid());
        }
        Ok(())
    };
    if pin.sha256.is_some() {
        ctx.metadata_source("GitHub release asset SHA-256")?;
    } else {
        ctx.metadata_source("GitHub release over HTTPS (no publisher digest)")?;
    }
    check()?;
    let response = client()?
        .get(&pin.asset_url)
        .send()
        .await
        .map_err(network)?;
    if !response.status().is_success() {
        return Err(Error::new(
            "network",
            format!("llama.cpp archive HTTP {}", response.status()),
        ));
    }
    let mismatch = || {
        Error::new(
            "length",
            format!("Size verification failed for {}", pin.asset_name),
        )
    };
    if response
        .content_length()
        .is_some_and(|n| !size_matches(n, pin.size))
    {
        return Err(mismatch());
    }
    let digests: Vec<_> = pin.sha256.as_deref().into_iter().collect();
    write_verified(response, package, LIMIT, &digests, ctx).await?;
    check()?;
    if !size_matches(fs::metadata(package)?.len(), pin.size) {
        return Err(mismatch());
    }
    Ok(())
}
