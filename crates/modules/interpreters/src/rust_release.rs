//! Static Rust distributions retain the original catalog and run only the
//! publisher's installer against a private staging tree.
use flyenv_core::{
    download::{
        InstallContext, github_release, managed_zip::Publisher, network, parse_sha256, read_bounded,
    },
    files::checked_private_file,
};
use flyenv_platform::{command::isolated_output, discovery::version_components};
use flyenv_shared::{
    Error, Result,
    archive::{ArchiveLimits, Format, unpack_prefixed_toolchain_xz},
};
use reqwest::{Client, RequestBuilder, Response};
use std::{
    io,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

#[derive(Default)]
pub(super) struct RustRelease;

const DIST: &str = "https://static.rust-lang.org/dist";
const NATIVE: &str = if cfg!(target_arch = "aarch64") {
    "aarch64"
} else {
    "x86_64"
};
fn key(version: &str) -> Option<Vec<u32>> {
    version_components(version).filter(|parts| parts.len() == 3)
}
fn basename(version: &str, arch: &str) -> String {
    format!("rust-{version}-{arch}-apple-darwin")
}
fn release_arch(version: &str) -> &'static str {
    // Rust 1.49 introduced official macOS arm64 toolchains. The older
    // versions in FlyEnv's catalog retain the original Intel distribution.
    if NATIVE == "aarch64"
        && key(version).is_some_and(|parts| parts.as_slice() < [1, 49, 0].as_slice())
    {
        "x86_64"
    } else {
        NATIVE
    }
}
pub(super) fn translated_managed_release(bin: &Path, packages: &Path) -> bool {
    bin.parent()
        .and_then(Path::parent)
        .filter(|dir| dir.parent() == Some(packages))
        .and_then(Path::file_name)
        .and_then(|name| name.to_str()?.strip_prefix("rust-"))
        .is_some_and(|version| release_arch(version) != NATIVE)
}
fn upstream(version: &str, arch: &str) -> String {
    format!("{DIST}/{}.tar.xz", basename(version, arch))
}

async fn fetch(request: RequestBuilder, url: &str) -> Result<Response> {
    let response = request
        .send()
        .await
        .map_err(network)?
        .error_for_status()
        .map_err(network)?;
    if response.url().as_str() != url {
        return Err(Error::new("source", "Unexpected Rust distribution URL"));
    }
    Ok(response)
}

fn run(
    ctx: &InstallContext,
    command: &mut Command,
    duration: Duration,
) -> Result<std::process::Output> {
    let result = isolated_output(command, duration, || {
        ctx.ensure_active()
            .map_err(|e| io::Error::new(io::ErrorKind::Interrupted, e))
    });
    ctx.ensure_active()?;
    result.map_err(Error::from)
}

impl Publisher for RustRelease {
    const BIN: &'static str = "rust";
    const EXECUTABLE: &'static str = "bin/rustc";
    const INSTALL_MARKER: Option<&'static str> = Some("bin/cargo");
    const ARCHIVE: (Format, &'static str) = (Format::TarXz, "tar.xz");
    const MAX_PACKAGE: u64 = 256 * 1024 * 1024;
    const METADATA_SOURCE: &'static str = DIST;
    type Asset = String;

    fn url(version: &str) -> String {
        upstream(version, release_arch(version))
    }
    fn valid(version: &str) -> bool {
        key(version).is_some()
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        // The FlyEnv feed can include Intel URLs in the arm response. Trust
        // only the matching official version on either known macOS target.
        github_release::catalog_matching(cache, Self::BIN, key, |version, url| {
            url == Self::url(version) || (NATIVE == "aarch64" && url == upstream(version, "x86_64"))
        })
    }

    async fn verified_asset(&self, client: &Client, version: &str) -> Result<(String, String)> {
        let url = Self::url(version);
        let checksum = format!("{url}.sha256");
        let response = fetch(
            client.get(&checksum).timeout(Duration::from_secs(30)),
            &checksum,
        )
        .await?;
        let bytes =
            read_bounded(response, 512, Error::new("size", "Rust checksum too large")).await?;
        let text = std::str::from_utf8(&bytes).map_err(|e| Error::new("metadata", e))?;
        let mut words = text.split_ascii_whitespace();
        let digest = words.next().unwrap_or_default();
        let archive = basename(version, release_arch(version)) + ".tar.xz";
        if words.next().map(|name| name.trim_start_matches('*')) != Some(archive.as_str())
            || words.next().is_some()
        {
            return Err(Error::new(
                "source",
                "The Rust checksum did not name the requested archive",
            ));
        }
        Ok((url, parse_sha256(&format!("sha256:{digest}"))?))
    }

    async fn asset(client: &Client, url: String) -> Result<Response> {
        fetch(client.get(&url), &url).await
    }

    fn extract(
        ctx: &InstallContext,
        input: &Path,
        staging: &tempfile::TempDir,
        version: &str,
    ) -> Result<tempfile::TempDir> {
        // The official distribution includes the complete standard library and docs.
        let unpacked = unpack_prefixed_toolchain_xz(
            input,
            staging,
            &basename(version, release_arch(version)),
            ArchiveLimits {
                entries: 98_304,
                bytes: 2 * 1024 * 1024 * 1024,
                xz_memory: 132 * 1024 * 1024,
            },
            || ctx.ensure_active(),
        )?;
        let script = checked_private_file(&unpacked.path().join("install.sh"), unpacked.path())?;
        let dest = tempfile::tempdir_in(staging.path())?;
        let path = dest
            .path()
            .to_str()
            .ok_or_else(|| Error::new("archivePath", "Invalid staging path"))?;
        let mut command = Command::new("/bin/sh");
        command
            .arg(script)
            .arg(format!("--destdir={path}"))
            .arg("--prefix=/")
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", dest.path())
            .current_dir(unpacked.path());
        let result = run(ctx, &mut command, Duration::from_secs(120))?;
        if !result.status.success() {
            let text = String::from_utf8_lossy(&result.stderr);
            return Err(Error::new(
                "install",
                format!(
                    "Rust installer exited with {}: {}",
                    result.status,
                    text.trim().chars().take(512).collect::<String>()
                ),
            ));
        }
        Ok(dest)
    }

    fn root(tree: &Path, _version: &str) -> PathBuf {
        tree.to_owned()
    }

    fn verify(ctx: &InstallContext, root: &Path, version: &str) -> Result<()> {
        checked_private_file(&root.join("bin/cargo"), root)?;
        let rustc = checked_private_file(&root.join(Self::EXECUTABLE), root)?;
        let mut command = Command::new(rustc);
        command.arg("--version").env_clear().current_dir(root);
        let seconds = if NATIVE != release_arch(version) {
            45
        } else {
            8
        };
        let result = run(ctx, &mut command, Duration::from_secs(seconds))?;
        let expected = format!("rustc {version}");
        let text = String::from_utf8_lossy(&result.stdout);
        if !result.status.success()
            || text.split_once(" (").map_or(text.trim(), |(v, _)| v) != expected
        {
            return Err(Error::new(
                "version",
                "Rust did not report the selected toolchain",
            ));
        }
        Ok(())
    }
}
