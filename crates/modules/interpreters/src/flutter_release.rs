//! Flutter publishes a separate macOS index. Keep the channel in the managed
//! identity so the two tabs cannot share a receipt or a cached SDK.
use flyenv_core::{
    download::{InstallContext, client, managed_zip::Publisher, network, read_bounded, request_io},
    files::checked_private_file,
};
use flyenv_platform::command::isolated_output;
use flyenv_shared::{Error, Result};
use reqwest::{Client, RequestBuilder, Response};
use serde::Deserialize;
use std::{
    collections::HashSet,
    fs,
    io::{self, Read},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

#[derive(Default)]
pub(super) struct Flutter;

const BASE: &str = "https://storage.googleapis.com/flutter_infra_release/releases";
const INDEX: &str =
    "https://storage.googleapis.com/flutter_infra_release/releases/releases_macos.json";
const ARM: bool = cfg!(target_arch = "aarch64");
const DART: &str = "bin/cache/dart-sdk/bin/dart";

#[derive(Deserialize)]
struct Index {
    base_url: String,
    releases: Vec<Release>,
}

#[derive(Deserialize)]
struct Release {
    version: String,
    channel: String,
    archive: String,
    sha256: Option<String>,
}

fn split(key: &str) -> Option<(&str, &str)> {
    let (version, channel) = key.rsplit_once('-')?;
    let number = version.strip_prefix('v').unwrap_or(version);
    (matches!(channel, "stable" | "beta")
        && key.len() <= 96
        && number.starts_with(|c: char| c.is_ascii_digit())
        && !number.contains("..")
        && number
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'+' | b'-')))
    .then_some((version, channel))
}

fn archive(key: &str) -> Option<String> {
    let (_, channel) = split(key)?;
    let arch = if ARM { "arm64_" } else { "" };
    Some(format!("{channel}/macos/flutter_macos_{arch}{key}.zip"))
}

fn releases(body: &[u8]) -> Result<Vec<(String, String)>> {
    let index: Index = serde_json::from_slice(body).map_err(|e| Error::new("metadata", e))?;
    if index.base_url != BASE {
        return Err(Error::new("source", "Unexpected Flutter release origin"));
    }
    let mut seen = HashSet::new();
    let mut rows = Vec::new();
    for row in index.releases {
        if !matches!(row.channel.as_str(), "stable" | "beta") {
            continue;
        }
        let key = format!("{}-{}", row.version, row.channel);
        // The publisher re-issued 3.13.3 and 3.17.0-0.0.pre under identical
        // URLs. Keep the first (newest) record, never retry a superseded digest.
        if archive(&key).as_deref() != Some(row.archive.as_str()) || !seen.insert(key.clone()) {
            continue;
        }
        if let Some(hash) = row
            .sha256
            .filter(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
        {
            rows.push((key, hash.to_ascii_lowercase()));
        }
    }
    if rows.is_empty() {
        return Err(Error::new(
            "catalog",
            "No verifiable Flutter SDK for this Mac",
        ));
    }
    Ok(rows)
}

async fn get(request: RequestBuilder, url: &str) -> Result<Response> {
    let response = request
        .send()
        .await
        .and_then(Response::error_for_status)
        .map_err(network)?;
    if response.url().as_str() != url {
        return Err(Error::new("source", "Unexpected Flutter release redirect"));
    }
    Ok(response)
}

async fn fetch(client: &Client) -> Result<Vec<(String, String)>> {
    let response = get(client.get(INDEX).timeout(Duration::from_secs(30)), INDEX).await?;
    let body = read_bounded(
        response,
        4 * 1024 * 1024,
        Error::new("size", "Flutter release index too large"),
    )
    .await?;
    releases(&body)
}

fn verify_sdk(root: &Path, key: &str) -> Result<()> {
    let (version, channel) =
        split(key).ok_or_else(|| Error::new("version", "Invalid Flutter release"))?;
    for name in [Flutter::EXECUTABLE, DART] {
        let path = checked_private_file(&root.join(name), root)?;
        if path.metadata()?.permissions().mode() & 0o111 == 0 {
            return Err(Error::new("executable", path.display()));
        }
    }
    // Read the SDK's own manifest instead of starting Flutter (which can
    // bootstrap dependencies) during publication. Older zips use version.
    let manifest = root.join("bin/cache/flutter.version.json");
    let matches = if manifest.try_exists()? {
        let file = checked_private_file(&manifest, root)?;
        let data: serde_json::Value =
            serde_json::from_reader(fs::File::open(file)?.take(128 * 1024))
                .map_err(|e| Error::new("version", e))?;
        data.get("frameworkVersion")
            .or_else(|| data.get("flutterVersion"))
            .and_then(|v| v.as_str())
            == Some(version)
            && data["channel"] == channel
    } else {
        let file = checked_private_file(&root.join("version"), root)?;
        fs::read_to_string(file)?.trim().trim_start_matches('v') == version.trim_start_matches('v')
    };
    if !matches {
        return Err(Error::new(
            "version",
            "Flutter SDK does not match the selected release",
        ));
    }
    Ok(())
}

fn initialize_git(root: &Path, check: impl Fn() -> io::Result<()>) -> Result<()> {
    // A linked gitdir can redirect init outside this staging tree.
    let git = root.join(".git");
    match fs::symlink_metadata(&git) {
        Ok(meta) if meta.is_dir() && git.canonicalize()? == git => {
            if git.join("commondir").try_exists()? || git.join("commondir").is_symlink() {
                return Err(Error::new(
                    "ownership",
                    "Unexpected shared Flutter repository",
                ));
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        _ => return Err(Error::new("ownership", "Unexpected Flutter git directory")),
    }
    let output = isolated_output(
        Command::new("/usr/bin/git")
            .current_dir(root)
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_DIR", &git)
            .env("GIT_WORK_TREE", root)
            .args(["init", "--quiet", "--template="]),
        Duration::from_secs(20),
        check,
    )?;
    if !output.status.success() {
        return Err(Error::new(
            "git",
            format!(
                "Flutter git init: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        ));
    }
    checked_private_file(&git.join("HEAD"), root)?;
    Ok(())
}

impl Publisher for Flutter {
    const BIN: &'static str = "flutter";
    const EXECUTABLE: &'static str = "bin/flutter";
    const INSTALL_MARKER: Option<&'static str> = Some(DART);
    const MAX_PACKAGE: u64 = 4 * 1024 * 1024 * 1024;
    const METADATA_SOURCE: &'static str = INDEX;
    type Asset = String;

    fn url(key: &str) -> String {
        archive(key)
            .map(|path| format!("{BASE}/{path}"))
            .unwrap_or_default()
    }
    fn valid(key: &str) -> bool {
        split(key).is_some()
    }
    fn catalog(_cache: &Path) -> Result<Vec<String>> {
        let rows = request_io(async { fetch(&client()?).await })?;
        Ok(rows.into_iter().map(|(key, _)| key).collect())
    }
    async fn verified_asset(&self, client: &Client, key: &str) -> Result<(String, String)> {
        fetch(client)
            .await?
            .into_iter()
            .find(|(version, _)| version == key)
            .map(|(_, hash)| (Self::url(key), hash))
            .ok_or_else(|| Error::new("source", "Flutter catalog changed. Refresh the list"))
    }
    async fn asset(client: &Client, url: String) -> Result<Response> {
        get(client.get(&url), &url).await
    }
    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        _: &str,
    ) -> Result<tempfile::TempDir> {
        super::flutter_archive::extract(ctx, archive, staging)
    }
    fn root(tree: &Path, _: &str) -> PathBuf {
        tree.join("flutter")
    }
    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        verify_sdk(root, version)?;
        initialize_git(root, || {
            ctx.ensure_active().map_err(|e| io::Error::other(e.message))
        })?;
        ctx.ensure_active()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{InterpreterModule, Runtime};
    use flyenv_module_api::{
        download::TransferState,
        module::{InstallationProvider, SoftwareModule},
    };
    use flyenv_platform::version_cache::VersionCache;
    use serde_json::json;
    use std::{os::unix::fs::symlink, sync::Arc, time::Instant};

    #[test]
    fn macos_channels_match_the_exact_archive_and_newest_digest() {
        let key = "3.17.0-0.0.pre-beta";
        let path = archive(key).unwrap();
        let other = if ARM {
            path.replace("_arm64_", "_")
        } else {
            path.replace("macos_", "macos_arm64_")
        };
        let release = |file: &str, hash: &str| json!({"channel":"beta","version":"3.17.0-0.0.pre","archive":file,"sha256":hash});
        let hash = "af".repeat(32);
        let mut feed = json!({"base_url":BASE,"releases":[
            release(&other,&"dd".repeat(32)),
            release(&path,&hash),
            release(&path,&"ee".repeat(32)),
            {"channel":"stable","version":"3.41.9","archive":archive("3.41.9-stable"),"sha256":hash},
            {"channel":"dev","version":"3.41.9","archive":"dev/macos/flutter.zip","sha256":hash}
        ]});
        assert_eq!(
            releases(feed.to_string().as_bytes()).unwrap(),
            [
                (key.to_owned(), hash.clone()),
                ("3.41.9-stable".into(), hash)
            ]
        );
        feed["base_url"] = json!("https://untrusted.invalid");
        assert!(releases(feed.to_string().as_bytes()).is_err());
        feed["base_url"] = json!(BASE);
        feed["releases"] = json!([
            release(&path, "bad"),
            release(&path, "a".repeat(64).as_str())
        ]);
        assert!(releases(feed.to_string().as_bytes()).is_err());
        for invalid in [
            "3.41.9",
            "3.4-dev",
            "../x-stable",
            "1%2f2-beta",
            "3.1.2?bad-stable",
        ] {
            assert!(!Flutter::valid(invalid));
        }
        assert!(Flutter::valid("v1.12.13+hotfix.9-stable"));
    }

    #[test]
    fn checks_channel_and_rejects_an_external_git_directory() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        for bin in [Flutter::EXECUTABLE, DART] {
            let file = root.join(bin);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, "fixture").unwrap();
            fs::set_permissions(file, fs::Permissions::from_mode(0o755)).unwrap();
        }
        fs::write(
            root.join("bin/cache/flutter.version.json"),
            r#"{"frameworkVersion":"3.41.9","channel":"stable"}"#,
        )
        .unwrap();
        verify_sdk(&root, "3.41.9-stable").unwrap();
        assert!(verify_sdk(&root, "3.41.9-beta").is_err());
        assert!(verify_sdk(&root, "3.41.8-stable").is_err());
        let external = tempfile::tempdir().unwrap();
        symlink(external.path(), root.join(".git")).unwrap();
        assert!(initialize_git(&root, || Ok(())).is_err());
        assert!(!external.path().join("HEAD").exists());
        fs::remove_file(root.join(".git")).unwrap();
        initialize_git(&root, || Ok(())).unwrap();
        initialize_git(&root, || Ok(())).unwrap();
        assert!(root.join(".git/HEAD").is_file());
    }

    #[test]
    #[ignore = "requires the Google macOS index and FLYENV_FLUTTER_ARCHIVE (3.41.9 stable)"]
    fn official_install_and_uninstall() {
        let root = tempfile::tempdir().unwrap();
        let app = InterpreterModule::new(
            Runtime::Flutter,
            root.path(),
            Arc::new(VersionCache::new(root.path().join("cache"))),
            Arc::default(),
            Arc::new(|| Ok(false)),
        )
        .unwrap();
        let provider = app.versions().unwrap();
        let owner = root.path().join("flutter");
        let key = "3.41.9-stable";
        let archive = std::env::var_os("FLYENV_FLUTTER_ARCHIVE").unwrap();
        let rows = provider.catalog().unwrap();
        let row = rows.iter().find(|row| row.version == key).unwrap();
        assert!(rows.iter().any(|row| row.version.ends_with("-beta")));
        eprintln!("{} Flutter candidates, selected {}", rows.len(), row.url);
        fs::copy(
            archive,
            owner.join("cache").join(format!("flutter-{key}.zip")),
        )
        .unwrap();
        provider.install(key).unwrap();
        let started = Instant::now();
        loop {
            let progress = provider.progress().unwrap();
            if progress.state == TransferState::Installed {
                eprintln!("{progress:?}");
                assert_eq!(progress.bytes, 0);
                assert_eq!(
                    progress.sha256.as_deref(),
                    Some(if ARM {
                        "d692b030a63466c44d6b2bc88583380371ecbe328f22cc4057835f59739821a1"
                    } else {
                        "eaee3b6aa6da114eb0be843ac53f4f138d3d8827779ff1e4546b345c75b9cba1"
                    })
                );
                break;
            }
            assert!(
                started.elapsed().as_secs() < 900
                    && !matches!(
                        progress.state,
                        TransferState::Error | TransferState::Cancelled
                    ),
                "{progress:?}"
            );
            std::thread::sleep(Duration::from_millis(250));
        }
        let dir = owner.join("packages").join(Flutter::dirname(key));
        let bin = dir.join(Flutter::EXECUTABLE).canonicalize().unwrap();
        assert!(dir.join(".git/HEAD").is_file());
        assert!(
            app.scan(&[])
                .unwrap()
                .iter()
                .any(|item| item.bin == bin && item.version == "3.41.9")
        );
        let installed = provider
            .catalog()
            .unwrap()
            .into_iter()
            .find(|row| row.version == key && row.installed && row.managed)
            .unwrap();
        provider
            .uninstall_confirmed(key, installed.removal_identity.as_deref())
            .unwrap();
        assert!(!dir.exists());
    }
}
