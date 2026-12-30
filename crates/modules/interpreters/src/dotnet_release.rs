//! The official .NET index lists the latest SDK from each channel.
use flyenv_core::{
    download::{InstallContext, client, managed_zip::Publisher, network, read_bounded, request_io},
    files::checked_private_file,
};
use flyenv_platform::discovery::version_components;
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_cancellable},
};
use reqwest::{Client, RequestBuilder, Response};
use serde::Deserialize;
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

#[derive(Default)]
pub(super) struct DotNet;

const INDEX: &str =
    "https://dotnetcli.blob.core.windows.net/dotnet/release-metadata/releases-index.json";
const BUILDS: &str = "https://builds.dotnet.microsoft.com/dotnet";
const CACHE: &str = "releases-index.json";
const INDEX_LIMIT: usize = 256 * 1024;
const RID: &str = if cfg!(target_arch = "aarch64") {
    "osx-arm64"
} else {
    "osx-x64"
};

#[derive(Deserialize)]
struct Index {
    #[serde(rename = "releases-index")]
    channels: Vec<Channel>,
}
#[derive(Deserialize)]
struct Channel {
    #[serde(rename = "channel-version")]
    channel: String,
    #[serde(rename = "latest-sdk")]
    latest: Option<String>,
}

fn channels(bytes: &[u8]) -> Result<Vec<Channel>> {
    let list: Index = serde_json::from_slice(bytes).map_err(|e| Error::new("metadata", e))?;
    let mut entries: Vec<_> = list
        .channels
        .into_iter()
        .filter_map(|row| {
            let version = row.latest.as_deref()?;
            let key = version_components(&row.channel)?;
            (key.len() == 2 && DotNet::valid(version)).then_some((key, row))
        })
        .collect();
    entries.sort_by(|a, b| b.0.cmp(&a.0));
    let entries: Vec<_> = entries.into_iter().map(|(_, row)| row).collect();
    if entries.is_empty() {
        return Err(Error::new("catalog", "No .NET SDK releases in the index"));
    }
    Ok(entries)
}

async fn get(request: RequestBuilder, url: &str) -> Result<Response> {
    let response = request
        .send()
        .await
        .map_err(network)?
        .error_for_status()
        .map_err(network)?;
    if response.url().as_str() != url {
        return Err(Error::new("source", "Unexpected .NET release source"));
    }
    Ok(response)
}

async fn metadata(client: &Client, url: &str, limit: usize) -> Result<Vec<u8>> {
    read_bounded(
        get(client.get(url).timeout(Duration::from_secs(30)), url).await?,
        limit,
        Error::new("size", ".NET metadata is too large"),
    )
    .await
}

impl Publisher for DotNet {
    const CACHED_ARCHIVE_PROGRESS: bool = cfg!(target_os = "macos");
    const BIN: &'static str = "dotnet";
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tar.gz");
    const MAX_PACKAGE: u64 = 320 * 1024 * 1024;

    fn url(version: &str) -> String {
        format!("{BUILDS}/Sdk/{version}/dotnet-sdk-{version}-{RID}.tar.gz")
    }
    fn valid(version: &str) -> bool {
        version.len() <= 96
            && version
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'+'))
            && super::dotnet_probe::version_key(version).is_some()
    }

    fn catalog(cache: &Path) -> Result<Vec<String>> {
        let path = cache.join(CACHE);
        let saved = (|| {
            let path = checked_private_file(&path, cache).ok()?;
            let file = path.metadata().ok()?;
            if file.len() > INDEX_LIMIT as u64
                || SystemTime::now()
                    .duration_since(file.modified().ok()?)
                    .ok()?
                    >= Duration::from_secs(3600)
            {
                return None;
            }
            channels(&fs::read(path).ok()?).ok()
        })();
        let entries = if let Some(entries) = saved {
            entries
        } else {
            let bytes = request_io(async { metadata(&client()?, INDEX, INDEX_LIMIT).await })?;
            let list = channels(&bytes)?;
            if !path.is_symlink() {
                let index: serde_json::Value =
                    serde_json::from_slice(&bytes).map_err(|e| Error::new("metadata", e))?;
                if let Err(error) = flyenv_shared::preferences::write(cache, CACHE, &index) {
                    eprintln!("Could not retain .NET version index: {error}");
                }
            }
            list
        };
        // Older channels may name the same SDK. Preserve their display order.
        Ok(entries.into_iter().filter_map(|row| row.latest).collect())
    }

    fn extract(
        ctx: &InstallContext,
        input: &Path,
        staging: &tempfile::TempDir,
        _: &str,
    ) -> Result<tempfile::TempDir> {
        unpack_cancellable(input, staging, Self::ARCHIVE.0, 768 * 1024 * 1024, || {
            ctx.ensure_active()
        })
    }
    fn root(tree: &Path, _: &str) -> PathBuf {
        tree.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn preserves_channel_order_and_duplicate_sdk_versions() {
        let input = json!({"releases-index":[
          {"channel-version":"1.0","latest-sdk":"1.1.14"},
          {"channel-version":"2.0","latest-sdk":"2.1.202"},
          {"channel-version":"1.1","latest-sdk":"1.1.14"},
          {"channel-version":"10.0","latest-sdk":"10.0.405"},
          {"channel-version":"99.0","latest-sdk":null},
          {"channel-version":"../evil","latest-sdk":"3.0.1"}
        ]});
        let rows = channels(input.to_string().as_bytes()).unwrap();
        assert!(DotNet::valid("10.0.100-rc.2.25502.107"));
        assert!(!DotNet::valid("10.0+../release"));
        assert_eq!(
            rows.into_iter()
                .map(|r| r.latest.unwrap())
                .collect::<Vec<_>>(),
            ["10.0.405", "2.1.202", "1.1.14", "1.1.14"]
        );
    }
}
