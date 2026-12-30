//! One per-version gate for the two independently owned installations.
use super::{
    LIMIT, filename,
    github::{self, Pin},
    url,
};
use flyenv_core::{
    download::{InstallContext, network, runtime, write_verified},
    files::checked_private_file,
};
use flyenv_shared::{Error, Result, lock};
use reqwest::{Client, redirect::Policy};
use std::{
    collections::BTreeMap,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, Mutex, Weak},
    time::Duration,
};
use tokio::sync::Mutex as Gate;

type Slots = BTreeMap<PathBuf, Weak<Gate<()>>>;
static SLOTS: LazyLock<Mutex<Slots>> = LazyLock::new(Mutex::default);

fn gate(key: PathBuf) -> Result<Arc<Gate<()>>> {
    let mut slots = lock(&SLOTS)?;
    slots.retain(|_, weak| weak.strong_count() > 0);
    if let Some(existing) = slots.get(&key).and_then(Weak::upgrade) {
        return Ok(existing);
    }
    let slot = Arc::new(Gate::new(()));
    slots.insert(key, Arc::downgrade(&slot));
    Ok(slot)
}

fn identity(path: &Path) -> Result<(u64, u64)> {
    let meta = path.symlink_metadata()?;
    if !meta.is_dir() || path.canonicalize()? != path {
        return Err(Error::new("ownership", path.display()));
    }
    Ok((meta.dev(), meta.ino()))
}

fn size_matches(size: u64, pin: &Pin) -> bool {
    (1..=LIMIT).contains(&size) && pin.size.is_none_or(|expected| size == expected)
}

fn client() -> Result<Client> {
    flyenv_core::download::client_builder()
        .https_only(true)
        .user_agent("flyenv-frp-plugin")
        .redirect(Policy::custom(|attempt| {
            let host = attempt.url().host_str();
            if attempt.previous().len() < 5
                && attempt.url().scheme() == "https"
                && matches!(
                    host,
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
                attempt.error("Unexpected FRP archive redirect")
            }
        }))
        .connect_timeout(Duration::from_secs(12))
        .build()
        .map_err(network)
}

pub(super) fn download<const CLIENT: bool>(
    ctx: &InstallContext,
    version: &str,
    cache: &Path,
    archive: &Path,
) -> Result<String> {
    if !super::stable(version) {
        return Err(Error::new("version", "Invalid FRP release"));
    }
    let owner = cache
        .parent()
        .ok_or_else(|| Error::new("ownership", cache.display()))?;
    let profile = owner
        .parent()
        .ok_or_else(|| Error::new("ownership", owner.display()))?;
    let stage = archive
        .parent()
        .ok_or_else(|| Error::new("ownership", archive.display()))?;
    if stage.parent() != ctx.destination().parent()
        || ctx.destination().parent() != Some(owner.join("packages").as_path())
    {
        return Err(Error::new("ownership", "Unexpected FRP staging location"));
    }
    let initial = (identity(cache)?, identity(stage)?);
    let check = || -> Result<()> {
        ctx.ensure_active()?;
        if (identity(cache)?, identity(stage)?) != initial {
            return Err(Error::new(
                "ownership",
                "FRP installation directory changed",
            ));
        }
        Ok(())
    };
    let slot = gate(profile.join(filename(version)))?;
    runtime()?.block_on(ctx.cancellable(async {
        let pins = github::pins(github::Query::Install(version)).await?;
        let pin = pins
            .iter()
            .find(|item| item.version == version)
            .ok_or_else(|| Error::new("source", "Official FRP release not found"))?;
        ctx.metadata_source(if pin.digest.is_some() {
            "GitHub release asset SHA-256"
        } else {
            "GitHub release over HTTPS (no publisher digest)"
        })?;
        let _turn = slot.lock().await;
        check()?;
        let response = client()?
            .get(url(version))
            .timeout(Duration::from_secs(120))
            .send()
            .await
            .map_err(network)?;
        if !response.status().is_success() {
            return Err(Error::new(
                "network",
                format!("FRP archive HTTP {}", response.status()),
            ));
        }
        if response
            .content_length()
            .is_some_and(|len| !size_matches(len, pin))
        {
            return Err(Error::new("length", "FRP archive size mismatch"));
        }
        check()?;
        let expected: Vec<_> = pin.digest.as_deref().into_iter().collect();
        let hash = write_verified(response, archive, LIMIT, &expected, ctx).await?;
        check()?;
        if !size_matches(checked_private_file(archive, stage)?.metadata()?.len(), pin) {
            return Err(Error::new("length", "FRP archive size mismatch"));
        }
        check()?;
        Ok(hash)
    }))
}

#[cfg(test)]
mod tests;
