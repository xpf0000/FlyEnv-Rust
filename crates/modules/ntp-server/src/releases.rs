//! macOS NTP Server releases. A disk cache can populate the table, but only
//! publisher metadata fetched by this process can authorize archive bytes.
use flyenv_core::{
    download::{
        InstallContext, managed_zip, network, parse_sha256, request_io, runtime, write_verified,
    },
    files::{checked_private_file, import_config},
};
use flyenv_shared::{Error, Result, preferences};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

mod github;

pub(super) const BIN: &str = if cfg!(target_arch = "aarch64") {
    "ntp-server-darwin-arm64"
} else {
    "ntp-server-darwin-amd64"
};
const DOWNLOAD: &str = "https://github.com/xpf0000/ntp-server/releases/download";
const HOUR: Duration = Duration::from_secs(3600);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Release {
    pub version: String,
    pub url: String,
}

pub(super) fn valid(version: &str) -> bool {
    let mut parts = version.split('.');
    (0..3).all(|_| {
        parts.next().is_some_and(|s| {
            !s.is_empty()
                && (s == "0" || !s.starts_with('0'))
                && s.bytes().all(|b| b.is_ascii_digit())
        })
    }) && parts.next().is_none()
}

pub(super) fn descending(a: &str, b: &str) -> std::cmp::Ordering {
    // Components have no leading zeroes. Compare numerically without imposing
    // a smaller integer range than the publisher's three-component syntax.
    fn key(s: &str) -> (usize, &str) {
        (s.len(), s)
    }
    b.split('.').map(key).cmp(a.split('.').map(key))
}

fn release(tag: &str) -> Option<Release> {
    let version = tag.strip_prefix('v').unwrap_or(tag);
    valid(version).then(|| Release {
        version: version.to_owned(),
        url: format!("{DOWNLOAD}/{tag}/{BIN}.zip"),
    })
}

fn cached(cache: &Path, name: &str) -> Option<Vec<Release>> {
    let file = checked_private_file(&cache.join(name), cache).ok()?;
    let age = SystemTime::now()
        .duration_since(file.metadata().ok()?.modified().ok()?)
        .ok()?;
    if age >= HOUR {
        return None;
    }
    let tags: Vec<String> = serde_json::from_str(&import_config(&file).ok()?).ok()?;
    if tags.is_empty() {
        return None;
    }
    tags.iter().map(|tag| release(tag)).collect()
}

pub(super) fn catalog(cache: &Path) -> Result<Vec<Release>> {
    catalog_checked(cache, || Ok(()))
}

pub(super) fn catalog_checked(
    cache: &Path,
    verify: impl FnOnce() -> Result<()>,
) -> Result<Vec<Release>> {
    let name = format!("{BIN}-github-tags.json");
    if let Some(rows) = cached(cache, &name) {
        return Ok(rows);
    }
    let before = super::identity(&cache.symlink_metadata()?);
    let releases = request_io(github::pins())?;
    if cache.canonicalize()? != cache || before != super::identity(&cache.symlink_metadata()?) {
        return Err(Error::new(
            "ownership",
            "NTP cache changed during catalog refresh",
        ));
    }
    verify()?;
    if !releases.is_empty() {
        let tags: Vec<_> = releases.iter().map(|p| &p.tag).collect();
        if let Err(error) = preferences::write(cache, &name, tags) {
            eprintln!("Could not retain NTP Server catalog: {error}");
        }
    }
    Ok(releases.iter().map(|pin| pin.row.clone()).collect())
}

const PACKAGE_LIMIT: u64 = 32 * 1024 * 1024;

fn cached_archive(
    ctx: &InstallContext,
    cached: &Path,
    archive: &Path,
    expected: &str,
) -> Result<bool> {
    if !cached.try_exists()? && !cached.is_symlink() {
        return Ok(false);
    }
    let root = cached
        .parent()
        .ok_or_else(|| Error::new("ownership", cached.display()))?;
    let mut input = fs::File::open(checked_private_file(cached, root)?)?;
    let mut output = fs::File::create_new(archive)?;
    let mut hash = Sha256::new();
    let mut bytes = 0u64;
    let mut buffer = [0u8; 65536];
    loop {
        ctx.ensure_active()?;
        let count = input.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        bytes += count as u64;
        if bytes > PACKAGE_LIMIT {
            break;
        }
        hash.update(&buffer[..count]);
        output.write_all(&buffer[..count])?;
    }
    let valid = bytes > 0
        && bytes <= PACKAGE_LIMIT
        && format!("{:x}", hash.finalize()).eq_ignore_ascii_case(expected);
    if !valid {
        drop(output);
        fs::remove_file(archive)?;
        let old = input.metadata()?;
        let current = cached.symlink_metadata()?;
        if old.dev() == current.dev() && old.ino() == current.ino() {
            fs::remove_file(cached)?;
        }
    }
    Ok(valid)
}

fn download(ctx: &InstallContext, version: &str, cache: &Path, archive: &Path) -> Result<String> {
    let cached = cache.join(format!("{BIN}-{version}.zip"));
    runtime()?.block_on(ctx.cancellable(async {
        if !valid(version) {
            return Err(Error::new("source", "Invalid NTP Server version"));
        }
        let pins = github::pins().await?;
        let pin = pins
            .iter()
            .find(|p| p.row.version == version)
            .ok_or_else(|| {
                Error::new("source", "No verified NTP Server release for this version")
            })?;
        let expected = parse_sha256(&format!("sha256:{}", pin.digest))?;
        if cached_archive(ctx, &cached, archive, &expected)? {
            return ctx
                .metadata_source("Cached GitHub release asset SHA-256")
                .map(|_| expected);
        }
        ctx.metadata_source("GitHub release asset SHA-256")?;
        let response = flyenv_core::download::client_builder()
            .https_only(true)
            .user_agent("FlyEnv-Native-PoC")
            .build()
            .map_err(network)?
            .get(&pin.row.url)
            .timeout(Duration::from_secs(120))
            .send()
            .await
            .map_err(network)?;
        let hash = write_verified(response, archive, PACKAGE_LIMIT, &[&expected], ctx).await?;
        if let Err(error) = fs::hard_link(archive, &cached) {
            eprintln!("Could not retain NTP Server archive cache: {error}");
        }
        Ok(hash)
    }))
}

#[derive(Default)]
pub(super) struct Publisher;

impl managed_zip::Publisher for Publisher {
    const BIN: &'static str = BIN;
    const MAX_PACKAGE: u64 = PACKAGE_LIMIT;

    fn dirname(version: &str) -> String {
        version.to_owned()
    }
    fn valid(version: &str) -> bool {
        valid(version)
    }
    fn url(version: &str) -> String {
        // Stable receipt key across tag aliases, also available offline.
        // Both the UI and the transfer use the exact published URL instead.
        format!("https://github.com/xpf0000/ntp-server/releases#{BIN}-{version}")
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        Ok(catalog(cache)?.into_iter().map(|row| row.version).collect())
    }
    fn download_archive(
        ctx: &InstallContext,
        version: &str,
        cache: &Path,
        archive: &Path,
    ) -> Option<Result<String>> {
        Some(download(ctx, version, cache, archive))
    }
    fn root(tree: &Path, _: &str) -> PathBuf {
        tree.to_owned()
    }
    fn verify(ctx: &InstallContext, root: &Path, _: &str) -> Result<()> {
        ctx.ensure_active()?;
        prepare_binary(root)
    }
    fn prepare(ctx: &InstallContext, bin: &Path, _: &Path) -> Result<Option<String>> {
        ctx.ensure_active()?;
        resource_identity(
            bin.parent()
                .ok_or_else(|| Error::new("path", bin.display()))?,
        )
    }
    fn check_resources(root: &Path, expected: Option<&str>) -> Result<()> {
        if resource_identity(root)?.as_deref() != expected {
            return Err(Error::new("ownership", "NTP Server bundled files changed"));
        }
        Ok(())
    }
    fn check_removal(root: &Path) -> Result<()> {
        for item in fs::read_dir(root)? {
            let entry = item?;
            if !entry.file_type()?.is_file()
                || !entry.file_name().to_str().is_some_and(|name| {
                    matches!(name, BIN | managed_zip::RECEIPT) || RESOURCES.contains(&name)
                })
            {
                return Err(Error::new("ownership", entry.path().display()));
            }
        }
        Ok(())
    }
}

// Preserve the publisher's license, documentation and samples. A filename
// alone never authorizes removal: bind exactly the files shipped in this ZIP.
const RESOURCES: &[&str] = &[
    "LICENSE",
    "README.md",
    "server.example.json",
    "flyenv.example.json",
];

fn resource_identity(root: &Path) -> Result<Option<String>> {
    use flyenv_platform::version_cache::Fingerprint;
    let mut files = Vec::new();
    for &name in RESOURCES {
        let path = root.join(name);
        if path.is_symlink() || path.try_exists()? {
            files.push((
                name,
                Fingerprint::read(&checked_private_file(&path, root)?)?,
            ));
        }
    }
    if files.is_empty() {
        return Ok(None);
    }
    serde_json::to_string(&files)
        .map(Some)
        .map_err(|e| Error::new("ownership", e))
}

fn prepare_binary(root: &Path) -> Result<()> {
    let bin = checked_private_file(&root.join(BIN), root)?;
    if bin.metadata()?.len() == 0 {
        return Err(Error::new("version", "NTP Server executable is empty"));
    }
    fs::set_permissions(bin, fs::Permissions::from_mode(0o755))?;
    Ok(())
}

#[cfg(test)]
mod tests;
