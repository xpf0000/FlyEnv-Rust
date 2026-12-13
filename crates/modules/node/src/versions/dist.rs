//! Node publishes its macOS binaries in versioned directories. Only follow
//! official HTTPS URLs and require the exact archive entry in SHASUMS256.txt.
use flyenv_core::{
    download::{
        InstallContext, client, managed_zip::Publisher, network, parse_sha256, read_bounded,
        request_io,
    },
    files::{checked_private_file, import_config},
};
use flyenv_shared::{Error, Result, archive::Format, lock, preferences};
use reqwest::{Client, Response};
use std::{
    cmp::Reverse,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, SystemTime},
};

const DIST: &str = "https://nodejs.org/dist/";
const CATALOG: &str = "allVersion.json";
const TTL: Duration = Duration::from_secs(3600);

pub(super) fn parts(v: &str) -> Option<[u32; 3]> {
    let mut components = v.split('.');
    let mut out = [0; 3];
    for n in &mut out {
        let part = components.next()?;
        *n = part.parse().ok()?;
        if n.to_string() != part {
            return None;
        }
    }
    components.next().is_none().then_some(out)
}

fn remote(v: &str) -> bool {
    parts(v).is_some_and(|n| n[0] > 7)
}

pub(super) fn supported(v: &str) -> bool {
    parts(v).is_some_and(|n| n[0] > if cfg!(target_arch = "aarch64") { 15 } else { 7 })
}

fn listing(text: &str) -> Result<Vec<String>> {
    let mut versions: Vec<_> = text
        .split("href=\"v")
        .skip(1)
        .filter_map(|s| s.split_once("/\"").map(|p| p.0))
        .filter(|v| remote(v))
        .map(str::to_owned)
        .collect();
    versions.sort_by_cached_key(|v| Reverse(parts(v)));
    versions.dedup();
    if versions.is_empty() {
        return Err(Error::new(
            "catalog",
            "No Node releases in the official index",
        ));
    }
    Ok(versions)
}

fn filename(version: &str) -> String {
    let arch = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x64"
    };
    format!("node-v{version}-darwin-{arch}")
}

fn checksum(text: &str, file: &str) -> Result<String> {
    let invalid = || Error::new("checksum", "Missing or ambiguous Node archive digest");
    let mut lines = text.lines().filter_map(|line| {
        let mut fields = line.split_whitespace();
        let hash = fields.next()?;
        (fields.next()? == file && fields.next().is_none()).then_some(hash)
    });
    let digest = lines.next().ok_or_else(invalid)?;
    if lines.next().is_some() {
        return Err(invalid());
    }
    parse_sha256(&format!("sha256:{digest}"))
}

async fn get(http: &Client, url: &str, seconds: u64) -> Result<Response> {
    let response = http
        .get(url)
        .timeout(Duration::from_secs(seconds))
        .send()
        .await
        .and_then(Response::error_for_status)
        .map_err(network)?;
    if response.url().as_str() != url {
        return Err(Error::new("source", "Unexpected Node download redirect"));
    }
    Ok(response)
}

async fn text(http: &Client, url: &str) -> Result<String> {
    let bytes = read_bounded(
        get(http, url, 30).await?,
        2 * 1024 * 1024,
        Error::new("size", "Node index too large"),
    )
    .await?;
    String::from_utf8(bytes).map_err(|e| Error::new("catalog", e))
}

// Each instance belongs to one version. Pin the digest from the publisher
// in memory, independently from the mutable archive cache on disk.
#[derive(Default)]
pub(super) struct Node(Mutex<Option<(String, String)>>);

impl Publisher for Node {
    const BIN: &'static str = "node";
    const EXECUTABLE: &'static str = "bin/node";
    const DIRECTORY: &'static str = "nodejs";
    const STAGING_MARKER: Option<&'static str> = Some(".flyenv-node-transfer");
    const ARCHIVE: (Format, &'static str) = (Format::TarXz, "tar.xz");
    const METADATA_SOURCE: &'static str = "nodejs.org/SHASUMS256.txt";
    type Asset = String;
    fn dirname(version: &str) -> String {
        format!("v{version}")
    }
    fn url(version: &str) -> String {
        format!("{DIST}v{version}/{}.tar.xz", filename(version))
    }
    fn valid(version: &str) -> bool {
        supported(version)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        if let Ok(path) = checked_private_file(&cache.join(CATALOG), cache)
            && path
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| SystemTime::now().duration_since(t).ok())
                .is_some_and(|d| d < TTL)
            && let Ok(raw) = import_config(&path)
            && let Ok(versions) = serde_json::from_str::<Vec<String>>(&raw)
            && !versions.is_empty()
            && versions.iter().all(|v| remote(v))
            && versions.windows(2).all(|v| parts(&v[0]) > parts(&v[1]))
        {
            return Ok(versions);
        }
        let rows = request_io(async { listing(&text(&client()?, DIST).await?) })?;
        if !cache.join(CATALOG).is_symlink()
            && let Err(error) = preferences::write(cache, CATALOG, &rows)
        {
            eprintln!("Could not cache Node index: {error}");
        }
        Ok(rows)
    }
    async fn verified_asset(&self, http: &Client, version: &str) -> Result<(Self::Asset, String)> {
        let url = Self::url(version);
        if let Some((key, hash)) = lock(&self.0)?.as_ref()
            && key == version
        {
            return Ok((url, hash.clone()));
        }
        let metadata = text(http, &format!("{DIST}v{version}/SHASUMS256.txt")).await?;
        let hash = checksum(&metadata, &format!("{}.tar.xz", filename(version)))?;
        *lock(&self.0)? = Some((version.into(), hash.clone()));
        Ok((url, hash))
    }
    async fn asset(http: &Client, url: String) -> Result<Response> {
        get(http, &url, 600).await
    }
    fn extract(
        _ctx: &InstallContext,
        input: &Path,
        staging: &tempfile::TempDir,
        version: &str,
    ) -> Result<tempfile::TempDir> {
        crate::unpack::unpack(input, staging, &filename(version))
    }
    fn root(tree: &Path, _version: &str) -> PathBuf {
        tree.to_owned()
    }
    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        let bin = checked_private_file(&root.join(Self::EXECUTABLE), root)?;
        let mut command = std::process::Command::new(bin);
        command.env_clear().arg("-v");
        let output =
            flyenv_platform::command::command_output(&mut command, Duration::from_secs(10))?;
        if !output.status.success()
            || String::from_utf8_lossy(&output.stdout).trim() != format!("v{version}")
        {
            return Err(Error::new("version", "Unexpected Node executable version"));
        }
        ctx.ensure_active()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn official_index_and_sha_are_exact() {
        let page = r#"<a href="v7.10.0/"> <a href="v9.2.1/"> <a href="v10.1.0/"> <a href="v10.1.0/"> <a href="v10.1.0-rc/"> <a href="v08.0.0/">"#;
        assert_eq!(listing(page).unwrap(), ["10.1.0", "9.2.1"]);
        assert!(listing("no releases").is_err());
        let good = format!("{}  exact.tar.xz\n", "a".repeat(64));
        assert!(checksum(&good, "exact.tar.xz").is_ok());
        assert!(checksum(&good.repeat(2), "exact.tar.xz").is_err());
        assert!(checksum(&good, "tar.xz").is_err());
        assert!(checksum(&good.replace('a', "g"), "exgct.tgr.xz").is_err());
        assert!(!supported("../1.2.3"));
    }
}
