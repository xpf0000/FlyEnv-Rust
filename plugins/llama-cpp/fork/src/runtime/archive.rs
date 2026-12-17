//! Authenticated runtime archives. Only publisher-hashed downloads can be
//! reused across runs. A missing digest preserves the original HTTPS path.
mod tree;
pub(super) use tree::extract;

use super::{LIMIT, Variant};
use flyenv_core::{
    download::{InstallContext, network, write_verified},
    files::checked_private_file,
};
use flyenv_shared::{Error, Result};
use reqwest::{Client, redirect::Policy};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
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

// Read through a new private file so replacement of a cache entry during
// unpacking cannot redirect extraction or change the verified byte stream.
fn copy_verified(
    from: &Path,
    to: &Path,
    pin: &Variant,
    check: impl Fn() -> Result<()>,
) -> Result<bool> {
    let Some(hash) = pin.sha256.as_deref() else {
        return Ok(false);
    };
    let Some(src) = from.parent() else {
        return Ok(false);
    };
    let Some(dest) = to.parent() else {
        return Ok(false);
    };
    if checked_private_file(from, src).is_err() {
        return Ok(false);
    }
    let mut input = File::open(from)?;
    if !size_matches(input.metadata()?.len(), pin.size) {
        return Ok(false);
    }
    let mut output = tempfile::NamedTempFile::new_in(dest)?;
    let mut sha = Sha256::new();
    let mut buf = [0u8; 65536];
    let mut bytes = 0;
    loop {
        check()?;
        let count = input.read(&mut buf)?;
        if count == 0 {
            break;
        }
        bytes += count as u64;
        if bytes > LIMIT {
            return Ok(false);
        }
        sha.update(&buf[..count]);
        output.write_all(&buf[..count])?;
    }
    if !size_matches(bytes, pin.size) || format!("{:x}", sha.finalize()) != hash {
        return Ok(false);
    }
    output.as_file().sync_all()?;
    check()?;
    if to.try_exists()? || to.is_symlink() {
        checked_private_file(to, dest)?;
    }
    output.persist(to).map_err(|e| e.error)?;
    Ok(true)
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
    // Tagless asset names recur across many releases, which may download
    // concurrently. Bind each cache file to the publisher digest.
    let saved = pin
        .sha256
        .as_ref()
        .map(|digest| cache.join(format!("{digest}.archive")));
    if let Some(saved) = &saved {
        if copy_verified(saved, package, pin, check)? {
            return ctx.metadata_source("Cached GitHub release asset SHA-256");
        }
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
    if let Some(saved) = &saved
        && let Err(error) = copy_verified(package, saved, pin, check)
    {
        check()?;
        eprintln!("Could not cache llama.cpp archive: {error}");
    }
    Ok(())
}

#[test]
fn cached_archives_require_both_digest_and_size() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path().canonicalize()?;
    let source = root.join("asset");
    let output = root.join("staged");
    fs::write(&source, b"asset")?;
    let mut pin = Variant {
        release: "b1".into(),
        promoted_as: None,
        asset_url: String::new(),
        asset_name: String::new(),
        size: 4,
        sha256: Some(format!("{:x}", Sha256::digest(b"asset"))),
    };
    let copy = |p: &Variant| copy_verified(&source, &output, p, || Ok(()));
    assert!(!copy(&pin)?);
    pin.size = 5;
    assert!(
        copy_verified(&source, &output, &pin, || Err(Error::new(
            "cancelled",
            "test"
        )))
        .is_err()
    );
    assert!(!output.exists());
    assert!(copy(&pin)?);
    assert_eq!(fs::read(&output)?, b"asset");
    fs::write(&source, b"other")?;
    assert!(!copy(&pin)?);
    pin.sha256 = None;
    assert!(!copy(&pin)?);
    Ok(())
}
