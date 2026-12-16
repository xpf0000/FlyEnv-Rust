//! One per-version gate for the two independently owned installations. Reuse
//! verified bytes directly from the sibling's cache, never mutate that cache.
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
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{Read, Write},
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

fn read_cached(
    ctx: &InstallContext,
    path: &Path,
    dest: &Path,
    pin: &Pin,
    digest: &str,
) -> Result<bool> {
    let Some(parent) = path.parent() else {
        return Ok(false);
    };
    if checked_private_file(path, parent).is_err() {
        return Ok(false);
    }
    let Ok(mut file) = File::open(path) else {
        return Ok(false);
    };
    if !size_matches(file.metadata()?.len(), pin) {
        return Ok(false);
    }
    let mut bytes = 0;
    let mut sha = Sha256::new();
    let mut buffer = [0u8; 32768];
    let stage = dest
        .parent()
        .ok_or_else(|| Error::new("ownership", dest.display()))?;
    let mut temp = tempfile::NamedTempFile::new_in(stage)?;
    loop {
        ctx.ensure_active()?;
        let len = file.read(&mut buffer)?;
        if len == 0 {
            break;
        }
        bytes += len as u64;
        if bytes > LIMIT {
            return Ok(false);
        }
        sha.update(&buffer[..len]);
        temp.write_all(&buffer[..len])?;
    }
    if !size_matches(bytes, pin) || format!("{:x}", sha.finalize()) != digest {
        return Ok(false);
    }
    temp.persist_noclobber(dest).map_err(|e| e.error)?;
    Ok(true)
}

fn save_cache(ctx: &InstallContext, cache: &Path, path: &Path, archive: &Path) -> Result<()> {
    if path.is_symlink() || path.try_exists()? {
        checked_private_file(path, cache)?;
    }
    let mut source = File::open(archive)?;
    let mut temp = tempfile::NamedTempFile::new_in(cache)?;
    let mut buffer = [0u8; 32768];
    loop {
        ctx.ensure_active()?;
        let n = source.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        temp.write_all(&buffer[..n])?;
    }
    temp.as_file().sync_all()?;
    ctx.ensure_active()?;
    temp.persist(path).map_err(|e| e.error)?;
    Ok(())
}

fn client() -> Result<Client> {
    Client::builder()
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
    let name = filename(version);
    let local = cache.join(&name);
    let peer = profile
        .join(if CLIENT { "frps" } else { "frpc" })
        .join("cache")
        .join(&name);
    let slot = gate(profile.join(name))?;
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
        let digest = pin.digest.as_ref().or_else(|| pin.observed.get());
        if let Some(hash) = digest {
            for path in [&local, &peer] {
                if read_cached(ctx, path, archive, pin, hash)? {
                    check()?;
                    return Ok(hash.clone());
                }
            }
        }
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
        let expected: Vec<_> = digest.map(String::as_str).into_iter().collect();
        let hash = write_verified(response, archive, LIMIT, &expected, ctx).await?;
        check()?;
        if !size_matches(checked_private_file(archive, stage)?.metadata()?.len(), pin) {
            return Err(Error::new("length", "FRP archive size mismatch"));
        }
        if pin.digest.is_none() && pin.observed.get_or_init(|| hash.clone()) != &hash {
            return Err(Error::new(
                "checksum",
                "FRP release changed during download",
            ));
        }
        if let Err(error) = save_cache(ctx, cache, &local, archive) {
            eprintln!("FRP cache unavailable: {error}");
        }
        check()?;
        Ok(hash)
    }))
}

#[cfg(test)]
mod tests;
