use flyenv_core::download::{
    InstallContext, github_release, managed_zip::Publisher, network, parse_sha256, read_bounded,
};
use flyenv_platform::discovery::version_components;
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_toolchain_xz},
};
use reqwest::{Client, Response};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Default)]
pub(super) struct Zig;

const INDEX: &str = "https://ziglang.org/download/index.json";

/// Local builds report custom revisions. Retain the banner for binding and
/// follow Version.ts versionFixed (numeric prefixes, zero for other fields).
pub(super) fn installed_key(version: &str) -> Option<Vec<u32>> {
    if version.is_empty()
        || version.len() > 256
        || version.contains(['/', '\\'])
        || version.chars().any(char::is_control)
    {
        return None;
    }
    Some(
        version
            .split('.')
            .map(|field| {
                let digits = field.bytes().take_while(u8::is_ascii_digit).count();
                field[..digits].parse().unwrap_or(0)
            })
            .collect(),
    )
}

/// Only published identifiers can participate in archive paths and URLs.
fn parts(version: &str) -> Option<Vec<u32>> {
    let (base, dev) = version
        .split_once("-dev.")
        .map_or((version, None), |(a, b)| (a, Some(b)));
    let mut parts = version_components(base).filter(|v| v.len() == 3)?;
    if let Some(dev) = dev {
        let (number, hash) = dev.split_once('+')?;
        if !(1..=10).contains(&number.len())
            || !number.bytes().all(|b| b.is_ascii_digit())
            || !(1..=40).contains(&hash.len())
            || !hash.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return None;
        }
        parts.push(number.parse().ok()?);
    }
    Some(parts)
}

fn catalog_key(version: &str) -> Option<Vec<u32>> {
    let mut key = parts(version)?;
    key.truncate(3);
    Some(key)
}

fn directory(version: &str) -> String {
    let arch = if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x86_64"
    };
    if catalog_key(version).is_some_and(|v| v.as_slice() < &[0, 14, 1]) {
        format!("zig-macos-{arch}-{version}")
    } else {
        format!("zig-{arch}-macos-{version}")
    }
}

async fn fetch(client: &Client, url: &str, timeout: u64) -> Result<Response> {
    let response = client
        .get(url)
        .timeout(Duration::from_secs(timeout))
        .send()
        .await
        .map_err(network)?
        .error_for_status()
        .map_err(network)?;
    if response.url().as_str() != url {
        return Err(Error::new("source", "Zig source redirected"));
    }
    Ok(response)
}

fn digest(bytes: &[u8], version: &str) -> Result<String> {
    let index: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| Error::new("metadata", e))?;
    let key = if version.contains("-dev.") {
        "master"
    } else {
        version
    };
    let release = &index[key];
    let package = &release[if cfg!(target_arch = "aarch64") {
        "aarch64-macos"
    } else {
        "x86_64-macos"
    }];
    if release["version"].as_str().unwrap_or(key) != version
        || package["tarball"].as_str() != Some(Zig::url(version).as_str())
    {
        return Err(Error::new(
            "source",
            "Zig version or artifact changed. Refresh the catalog",
        ));
    }
    parse_sha256(&format!(
        "sha256:{}",
        package["shasum"].as_str().unwrap_or_default()
    ))
}

impl Publisher for Zig {
    const BIN: &'static str = "zig";
    const ARCHIVE: (Format, &'static str) = (Format::TarXz, "tar.xz");
    const METADATA_SOURCE: &'static str = INDEX;
    type Asset = String;
    fn url(version: &str) -> String {
        let folder = if version.contains("-dev.") {
            "builds".into()
        } else {
            format!("download/{version}")
        };
        format!("https://ziglang.org/{folder}/{}.tar.xz", directory(version))
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        github_release::catalog_with_key(cache, Self::BIN, Self::url, catalog_key)
    }
    fn valid(version: &str) -> bool {
        parts(version).is_some()
    }
    async fn verified_asset(&self, client: &Client, version: &str) -> Result<(String, String)> {
        let bytes = read_bounded(
            fetch(client, INDEX, 30).await?,
            1024 * 1024,
            Error::new("size", "Zig index too large"),
        )
        .await?;
        Ok((Self::url(version), digest(&bytes, version)?))
    }
    async fn asset(client: &Client, url: String) -> Result<Response> {
        fetch(client, &url, 600).await
    }
    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        version: &str,
    ) -> Result<tempfile::TempDir> {
        unpack_toolchain_xz(archive, staging, &directory(version), || {
            ctx.ensure_active()
        })
    }
    fn root(tree: &Path, _: &str) -> PathBuf {
        tree.to_owned()
    }
    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        ctx.ensure_active()?;
        let bin = flyenv_core::files::checked_private_file(&root.join(Self::BIN), root)?;
        let mut cmd = std::process::Command::new(bin);
        cmd.env_clear().current_dir(root).arg("version");
        let output = flyenv_platform::command::command_output(&mut cmd, Duration::from_secs(10))?;
        if !output.status.success()
            || String::from_utf8_lossy(&output.stdout).trim() != version
            || !root.join("lib/std/std.zig").is_file()
        {
            return Err(Error::new("version", "Zig toolchain verification failed"));
        }
        ctx.ensure_active()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn stable_and_development_artifacts_pin_the_right_architecture_and_hash() {
        let dev = "0.18.0-dev.1708+99ab0934a";
        assert_eq!(installed_key(dev).unwrap(), [0, 18, 0, 1708]);
        assert_eq!(
            installed_key("0.18.0-local.23+custom").unwrap(),
            [0, 18, 0, 23]
        );
        for invalid in ["", "0.1.2\n0.2.3", "../zig"] {
            assert!(installed_key(invalid).is_none());
        }
        assert_eq!(catalog_key(dev).unwrap(), [0, 18, 0]);
        assert!(directory("0.14.0").starts_with("zig-macos-"));
        assert!(directory("0.14.1").ends_with("-macos-0.14.1"));
        let arch = if cfg!(target_arch = "aarch64") {
            "aarch64-macos"
        } else {
            "x86_64-macos"
        };
        let hash = "ab".repeat(32);
        let mut data = json!({"0.17.1":{(arch):{"tarball":Zig::url("0.17.1"),"shasum":hash}},
            "master":{"version":dev,(arch):{"tarball":Zig::url(dev),"shasum":hash}}});
        let read = |data: &serde_json::Value, v| digest(data.to_string().as_bytes(), v);
        assert_eq!(read(&data, dev).unwrap(), hash);
        data["master"]["version"] = "0.18.0-dev.1709+cab".into();
        assert!(read(&data, dev).is_err());
        assert_eq!(read(&data, "0.17.1").unwrap(), hash);
        data["0.17.1"][arch]["tarball"] = Zig::url(dev).into();
        assert!(read(&data, "0.17.1").is_err());
        data["0.17.1"][arch]["tarball"] = Zig::url("0.17.1").into();
        data["0.17.1"][arch]["shasum"] = "bad".into();
        assert!(read(&data, "0.17.1").is_err());
        for v in [
            "../zig",
            "0.17",
            "0.17.1+1",
            "0.17.1-dev.1+",
            "0.17.1-dev.1+../a",
            "0.17.1-dev.1+00/../",
        ] {
            assert!(!Zig::valid(v));
        }
    }
}
