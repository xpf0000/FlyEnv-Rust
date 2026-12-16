//! Official fatedier/frp Darwin archives contain both launchers and samples.
//! Each installation publishes just the executable selected by its plugin.
mod archive;
mod github;
#[cfg(test)]
mod tests;

use flyenv_core::{
    download::{InstallContext, managed_zip, request_io},
    files::{checked_private_file, import_config},
};
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_cancellable},
    preferences,
};
use reqwest::{Client, Response};
use std::{
    cmp::Ordering,
    fs,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

const ARCH: &str = if cfg!(target_arch = "aarch64") {
    "arm64"
} else {
    "amd64"
};
const LIMIT: u64 = 64 * 1024 * 1024;
const SITE: &str = "https://github.com/fatedier/frp/releases";
const HOUR: Duration = Duration::from_secs(3600);

pub(super) fn version(value: &str) -> bool {
    let mut parts = value.split('.');
    (0..3).all(|_| {
        parts
            .next()
            .is_some_and(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
    }) && parts.next().is_none()
}

pub(super) fn descending(a: &str, b: &str) -> Ordering {
    fn number(part: &str) -> (usize, &str) {
        let digits = part.trim_start_matches('0');
        (digits.len(), digits)
    }
    b.split('.').map(number).cmp(a.split('.').map(number))
}

pub(super) fn stable(value: &str) -> bool {
    version(value) && !descending(value, "0.52.0").is_gt()
}

fn directory(value: &str) -> String {
    format!("frp_{value}_darwin_{ARCH}")
}

fn filename(value: &str) -> String {
    format!("{}.tar.gz", directory(value))
}

fn url(value: &str) -> String {
    format!("{SITE}/download/v{value}/{}", filename(value))
}

// A disk list can populate the table but cannot supply acquisition URLs
// or publisher digests. Installs always use metadata from the HTTPS client.
pub(super) fn catalog_checked(
    cache: &Path,
    refresh: bool,
    verify: impl FnOnce() -> Result<()>,
) -> Result<Vec<String>> {
    load_catalog(cache, refresh, verify, || {
        let query = if refresh {
            github::Query::Refresh
        } else {
            github::Query::Catalog
        };
        request_io(github::pins(query))
    })
}

fn load_catalog(
    cache: &Path,
    refresh: bool,
    verify: impl FnOnce() -> Result<()>,
    fetch: impl FnOnce() -> Result<std::sync::Arc<Vec<github::Pin>>>,
) -> Result<Vec<String>> {
    let name = format!("frp-darwin-{ARCH}.json");
    if !refresh
        && let Ok(file) = checked_private_file(&cache.join(&name), cache)
        && let Ok(age) = SystemTime::now().duration_since(file.metadata()?.modified()?)
        && age < HOUR
        && let Ok(text) = import_config(&file)
        && let Ok(items) = serde_json::from_str::<Vec<String>>(&text)
        && !items.is_empty()
        && items.iter().all(|v| stable(v))
        && items
            .windows(2)
            .all(|pair| descending(&pair[0], &pair[1]).is_lt())
    {
        return Ok(items);
    }
    let before = cache.symlink_metadata()?;
    let pins = fetch()?;
    let after = cache.symlink_metadata()?;
    verify()?;
    if cache.canonicalize()? != cache || (before.dev(), before.ino()) != (after.dev(), after.ino())
    {
        return Err(Error::new(
            "ownership",
            "FRP cache changed during catalog refresh",
        ));
    }
    let versions: Vec<_> = pins.iter().map(|pin| pin.version.clone()).collect();
    if !cache.join(&name).is_symlink()
        && let Err(error) = preferences::write(cache, &name, &versions)
    {
        eprintln!("Could not retain FRP catalog: {error}");
    }
    Ok(versions)
}

#[derive(Default)]
pub(super) struct Publisher<const CLIENT: bool>;

impl<const CLIENT: bool> managed_zip::Publisher for Publisher<CLIENT> {
    const BIN: &'static str = if CLIENT { "frpc" } else { "frps" };
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");
    const MAX_PACKAGE: u64 = LIMIT;
    type Asset = ();

    fn dirname(value: &str) -> String {
        value.to_owned()
    }
    fn valid(value: &str) -> bool {
        stable(value)
    }
    fn url(value: &str) -> String {
        url(value)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        catalog_checked(cache, false, || Ok(()))
    }

    fn download_archive(
        ctx: &InstallContext,
        value: &str,
        cache: &Path,
        target: &Path,
    ) -> Option<Result<String>> {
        Some(archive::download::<CLIENT>(ctx, value, cache, target))
    }

    // Only the paired-archive path handles optional GitHub digest metadata.
    async fn verified_asset(&self, _: &Client, _: &str) -> Result<((), String)> {
        Err(Error::new("source", "Use the shared FRP download"))
    }
    async fn asset(_: &Client, _: ()) -> Result<Response> {
        Err(Error::new("source", "Use the shared FRP download"))
    }

    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        value: &str,
    ) -> Result<tempfile::TempDir> {
        let tree = unpack_cancellable(archive, staging, Format::TarGz, 256 * 1024 * 1024, || {
            ctx.ensure_active()
        })?;
        let package = tree.path().join(directory(value));
        let bin = checked_private_file(&package.join(Self::BIN), &package)?;
        let selected = tempfile::tempdir_in(staging.path())?;
        fs::rename(bin, selected.path().join(Self::BIN))?;
        Ok(selected)
    }
    fn root(tree: &Path, _: &str) -> PathBuf {
        tree.to_owned()
    }
    fn verify(ctx: &InstallContext, root: &Path, _: &str) -> Result<()> {
        ctx.ensure_active()?;
        let bin = checked_private_file(&root.join(Self::BIN), root)?;
        if bin.metadata()?.len() == 0 {
            return Err(Error::new("archive", "Empty FRP executable"));
        }
        fs::set_permissions(bin, fs::Permissions::from_mode(0o755))?;
        Ok(())
    }
    fn check_removal(root: &Path) -> Result<()> {
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            if !entry.file_type()?.is_file()
                || !(entry.file_name() == Self::BIN || entry.file_name() == managed_zip::RECEIPT)
            {
                return Err(Error::new("ownership", entry.path().display()));
            }
        }
        Ok(())
    }
}
