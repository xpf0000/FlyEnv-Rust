//! FlyEnv selects R-Nacos builds. Only the matching macOS release asset and
//! its GitHub-published SHA-256 digest authorize an installation.
use super::discovery;
use flyenv_core::{
    download::{
        InstallContext, client, managed_zip, network, parse_sha256, read_bounded, request_io,
    },
    files::{checked_private_file, import_config},
};
use flyenv_platform::{command::isolated_output, discovery::version_components};
use flyenv_shared::{Error, Result, archive::Format, lock};
use managed_zip::Publisher as _;
use reqwest::{Client, RequestBuilder, Response};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, Instant, SystemTime},
};

const CATALOG: &str = "https://api.one-env.com/api/version/fetch";
const RELEASES: &str = "https://api.github.com/repos/nacos-group/r-nacos/releases";
const HOUR: Duration = Duration::from_secs(3600);
pub(super) const CACHE: &str = if cfg!(target_arch = "aarch64") {
    "versions-mac-arm64.json"
} else {
    "versions-mac-amd64.json"
};

fn filename(version: &str) -> String {
    format!(
        "rnacos-{}-apple-darwin-v{version}.tar.gz",
        std::env::consts::ARCH
    )
}

#[derive(Deserialize)]
struct Catalog {
    code: u32,
    data: Vec<Entry>,
}
#[derive(Deserialize)]
struct Entry {
    version: String,
    url: String,
}

fn versions(response: Catalog) -> Result<Vec<String>> {
    if response.code != 200 {
        return Err(Error::new("catalog", "R-Nacos catalog unavailable"));
    }
    let mut list = Vec::new();
    for entry in response.data {
        if !Publisher::valid(&entry.version) || entry.url != Publisher::url(&entry.version) {
            return Err(Error::new(
                "source",
                "Unexpected R-Nacos macOS release URL or architecture",
            ));
        }
        list.push(entry.version);
    }
    list.sort_by_cached_key(|v| std::cmp::Reverse(version_components(v)));
    list.dedup();
    Ok(list)
}

fn cached_versions(root: &Path) -> Option<Vec<String>> {
    let path = checked_private_file(&root.join(CACHE), root).ok()?;
    let modified = path.metadata().ok()?.modified().ok()?;
    if SystemTime::now().duration_since(modified).ok()? >= HOUR {
        return None;
    }
    let list: Vec<String> = serde_json::from_str(&import_config(&path).ok()?).ok()?;
    (!list.is_empty() && list.iter().all(|v| Publisher::valid(v))).then_some(list)
}

async fn metadata<T: serde::de::DeserializeOwned>(
    request: RequestBuilder,
    expected: &str,
) -> Result<T> {
    let response = request
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(network)?
        .error_for_status()
        .map_err(network)?;
    if response.url().as_str() != expected {
        return Err(Error::new("source", "R-Nacos metadata redirected"));
    }
    let bytes = read_bounded(
        response,
        1024 * 1024,
        Error::new("size", "R-Nacos metadata too large"),
    )
    .await?;
    serde_json::from_slice(&bytes).map_err(|e| Error::new("metadata", e))
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    id: u64,
    browser_download_url: String,
    digest: Option<String>,
}
impl Release {
    fn resolve(self, version: &str) -> Result<(u64, String)> {
        let name = filename(version);
        let mut matches = self.assets.into_iter().filter(|a| a.name == name);
        let asset = matches
            .next()
            .ok_or_else(|| Error::new("metadata", format!("Missing {name} in R-Nacos release")))?;
        if self.tag_name != format!("v{version}")
            || asset.id == 0
            || asset.browser_download_url != Publisher::url(version)
            || matches.next().is_some()
        {
            return Err(Error::new(
                "source",
                "Mismatched or duplicate R-Nacos release asset",
            ));
        }
        let digest = asset.digest.ok_or_else(|| {
            Error::new("checksum", format!("GitHub provides no SHA-256 for {name}"))
        })?;
        Ok((asset.id, parse_sha256(&digest)?))
    }
}

#[derive(Default)]
pub(super) struct Publisher(Mutex<BTreeMap<String, Pin>>);
struct Pin {
    at: Instant,
    id: u64,
    hash: String,
}

impl managed_zip::Publisher for Publisher {
    const BIN: &'static str = "rnacos";
    const FORMAT: Format = Format::TarGz;
    const BUNDLED_CONFIG: Option<&'static str> = Some(".env");
    const METADATA_SOURCE: &'static str = "GitHub release asset digest";
    type Asset = u64;

    fn url(version: &str) -> String {
        format!(
            "https://github.com/nacos-group/r-nacos/releases/download/v{version}/{}",
            filename(version)
        )
    }
    fn valid(version: &str) -> bool {
        version_components(version).is_some_and(|parts| parts.len() == 3)
    }
    fn catalog(root: &Path) -> Result<Vec<String>> {
        if let Some(list) = cached_versions(root) {
            return Ok(list);
        }
        let arch = if cfg!(target_arch = "aarch64") {
            "arm"
        } else {
            "x86"
        };
        let body = serde_json::json!({"app":"r-nacos","os":"mac","arch":arch});
        let response = request_io(metadata(client()?.post(CATALOG).json(&body), CATALOG))?;
        let list = versions(response)?;
        if !list.is_empty()
            && !root.join(CACHE).is_symlink()
            && let Err(e) = flyenv_shared::preferences::write(root, CACHE, &list)
        {
            eprintln!("Could not cache R-Nacos releases: {e}");
        }
        Ok(list)
    }
    async fn verified_asset(&self, client: &Client, version: &str) -> Result<(u64, String)> {
        // Reuse a publisher pin only in this process. A cached archive alone
        // never supplies its own digest.
        let key = Self::url(version);
        {
            let mut pins = lock(&self.0)?;
            pins.retain(|_, pin| pin.at.elapsed() < HOUR);
            if let Some(pin) = pins.get(&key) {
                return Ok((pin.id, pin.hash.clone()));
            }
        }
        let url = format!("{RELEASES}/tags/v{version}");
        let release: Release = metadata(client.get(&url), &url).await?;
        let (id, hash) = release.resolve(version)?;
        lock(&self.0)?.insert(
            key,
            Pin {
                at: Instant::now(),
                id,
                hash: hash.clone(),
            },
        );
        Ok((id, hash))
    }
    async fn asset(client: &Client, id: u64) -> Result<Response> {
        let url = format!("{RELEASES}/assets/{id}");
        let response = client
            .get(&url)
            .header("Accept", "application/octet-stream")
            .send()
            .await
            .and_then(Response::error_for_status)
            .map_err(|e| network(e.without_url()))?;
        if response.url().as_str() != url
            && response.url().host_str() != Some("release-assets.githubusercontent.com")
        {
            return Err(Error::new("source", "R-Nacos release asset source changed"));
        }
        Ok(response)
    }
    fn root(tree: &Path, _version: &str) -> PathBuf {
        tree.to_path_buf()
    }
    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        let bin = checked_private_file(&root.join(Self::BIN), root)?;
        let mode = bin.metadata()?.permissions().mode();
        if mode & 0o111 == 0 {
            return Err(Error::new(
                "version",
                "R-Nacos archive contains no executable",
            ));
        }
        let mut command = discovery::probe(&bin, root);
        let output = isolated_output(&mut command, Duration::from_secs(8), || {
            ctx.ensure_active().map_err(std::io::Error::other)
        });
        ctx.ensure_active()?;
        if discovery::parse(output?)? != version {
            return Err(Error::new(
                "version",
                "The archive reports another R-Nacos version",
            ));
        }
        Ok(())
    }
    fn check_removal(root: &Path) -> Result<()> {
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            if !matches!(
                entry.file_name().to_str(),
                Some(Self::BIN | managed_zip::RECEIPT | ".env")
            ) || !entry.file_type()?.is_file()
            {
                return Err(Error::new(
                    "ownership",
                    format!(
                        "Preserve the unrecognized file at {}",
                        entry.path().display()
                    ),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn entry(version: &str) -> Entry {
        Entry {
            version: version.to_owned(),
            url: Publisher::url(version),
        }
    }
    #[test]
    fn only_accept_matching_macos_rows_in_numeric_order() {
        let catalog = |data| versions(Catalog { code: 200, data });
        assert_eq!(
            catalog(
                ["0.7.9", "0.7.10", "0.8.9", "0.7.10"]
                    .into_iter()
                    .map(entry)
                    .collect()
            )
            .unwrap(),
            ["0.8.9", "0.7.10", "0.7.9"]
        );
        assert!(catalog(vec![]).unwrap().is_empty());
        for version in ["../0.8.9", "0.8", "0.8.9-beta.1"] {
            assert!(catalog(vec![entry(version)]).is_err());
        }
        let row = entry("0.8.9");
        for url in [
            Publisher::url("0.7.10"),
            row.url.replace("https://", "http://"),
            row.url.replace("nacos-group", "other"),
            row.url.replace(std::env::consts::ARCH, "other"),
            row.url.replace(".tar.gz", ".zip"),
        ] {
            assert!(
                catalog(vec![Entry {
                    url,
                    ..entry("0.8.9")
                }])
                .is_err()
            );
        }
    }
    #[test]
    fn release_requires_one_exact_asset_with_publisher_sha256() {
        let hash = "b1".repeat(32);
        let asset = || Asset {
            id: 23,
            name: filename("0.8.9"),
            browser_download_url: Publisher::url("0.8.9"),
            digest: Some(format!("sha256:{hash}")),
        };
        let resolve = |assets| {
            Release {
                tag_name: "v0.8.9".into(),
                assets,
            }
            .resolve("0.8.9")
        };
        assert_eq!(resolve(vec![asset()]).unwrap(), (23, hash.clone()));
        assert!(resolve(vec![asset(), asset()]).is_err());
        assert!(
            Release {
                tag_name: "v0.8.8".into(),
                assets: vec![asset()]
            }
            .resolve("0.8.9")
            .is_err()
        );
        for incorrect in [
            Asset { id: 0, ..asset() },
            Asset {
                name: filename("0.7.10"),
                ..asset()
            },
            Asset {
                browser_download_url: Publisher::url("0.7.10"),
                ..asset()
            },
            Asset {
                digest: None,
                ..asset()
            },
            Asset {
                digest: Some("sha256:bad".into()),
                ..asset()
            },
        ] {
            assert!(resolve(vec![incorrect]).is_err());
        }
    }
    #[test]
    fn empty_invalid_linked_or_expired_catalog_is_not_a_hit() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let cache = root.join(CACHE);
        for text in [r#"[]"#, r#"["../0.8.9"]"#, "invalid"] {
            fs::write(&cache, text).unwrap();
            assert!(cached_versions(&root).is_none());
        }
        fs::write(&cache, br#"["0.8.9"]"#).unwrap();
        assert_eq!(cached_versions(&root).unwrap(), ["0.8.9"]);
        let file = fs::File::options().write(true).open(&cache).unwrap();
        file.set_modified(SystemTime::now() - HOUR).unwrap();
        assert!(cached_versions(&root).is_none());
        file.set_modified(SystemTime::now()).unwrap();
        fs::rename(&cache, root.join("elsewhere")).unwrap();
        symlink("elsewhere", &cache).unwrap();
        assert!(cached_versions(&root).is_none());
    }

    #[test]
    fn edited_bundled_env_survives_refresh_and_blocks_removal_before_stop() {
        use flyenv_platform::version_cache::Fingerprint;
        use flyenv_shared::managed::ManagedDirectory;
        use std::os::unix::fs::MetadataExt;

        let temp = tempfile::tempdir().unwrap();
        let owner = ManagedDirectory::open(temp.path(), "rnacos").unwrap();
        let cache = owner.create_subdirectory(Path::new("cache")).unwrap();
        fs::write(cache.join(CACHE), br#"["0.8.9"]"#).unwrap();
        let dir = owner
            .create_subdirectory(Path::new("packages/rnacos-0.8.9"))
            .unwrap();
        let bin = dir.join("rnacos");
        let config = dir.join(".env");
        fs::write(&bin, b"fixture").unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(&config, b"sample").unwrap();
        let metadata = dir.metadata().unwrap();
        let receipt = serde_json::json!({
            "url":Publisher::url("0.8.9"),"sha256":"12".repeat(32),
            "directory":(metadata.dev(),metadata.ino()),
            "executable":Fingerprint::read(&bin).unwrap(),
            "bundled_config":Fingerprint::read(&config).unwrap(),
        });
        fs::write(dir.join(managed_zip::RECEIPT), receipt.to_string()).unwrap();
        let packages = managed_zip::Packages::<Publisher>::default();
        let token = packages
            .catalog(&owner)
            .unwrap()
            .remove(0)
            .removal_identity
            .unwrap();
        fs::write(&config, b"my configuration").unwrap();
        assert!(packages.catalog(&owner).unwrap()[0].installed);
        let result = packages.remove(&owner, &Mutex::new(()), "0.8.9", Some(&token), |_, _| {
            panic!("stop called for a changed installation")
        });
        assert_eq!(result.unwrap_err().code, "ownership");
        assert!(bin.exists());
        assert_eq!(fs::read(config).unwrap(), b"my configuration");
    }
}
