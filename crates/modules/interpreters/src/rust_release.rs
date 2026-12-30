//! Static Rust distributions retain the original catalog and run only the
//! publisher's installer, when present, against a private staging tree.
use flyenv_core::{
    download::{InstallContext, github_release, managed_zip::Publisher},
    files::checked_private_file,
};
use flyenv_platform::{command::isolated_output, discovery::version_components};
use flyenv_shared::{
    Error, Result,
    archive::{ArchiveLimits, Format, unpack_prefixed_toolchain_xz},
};
use std::{
    io::{self, Read},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

#[derive(Default)]
pub(super) struct RustRelease;

const DIST: &str = "https://static.rust-lang.org/dist";
const CARGO_BIN: &str = "bin/cargo";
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
    if NATIVE != "aarch64" || !bin.starts_with(packages) {
        return false;
    }
    // The arm catalog may explicitly point at Intel builds of recent releases.
    // Only a thin Mach-O x86_64 executable needs the longer Rosetta probe.
    let mut header = [0u8; 8];
    std::fs::File::open(bin)
        .and_then(|mut file| file.read_exact(&mut header))
        .is_ok()
        && header == [0xcf, 0xfa, 0xed, 0xfe, 7, 0, 0, 1]
}
fn upstream(version: &str, arch: &str) -> String {
    format!("{DIST}/{}.tar.xz", basename(version, arch))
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
    const CACHED_ARCHIVE_PROGRESS: bool = cfg!(target_os = "macos");
    const BIN: &'static str = "rust";
    const EXECUTABLE: &'static str = "bin/rustc";
    const INSTALL_MARKER: Option<&'static str> = Some(CARGO_BIN);
    const ARCHIVE: (Format, &'static str) = (Format::TarXz, "tar.xz");
    const MAX_PACKAGE: u64 = 256 * 1024 * 1024;

    fn url(version: &str) -> String {
        upstream(version, release_arch(version))
    }
    fn valid(version: &str) -> bool {
        key(version).is_some()
    }
    fn accepts_url(version: &str, url: &str) -> bool {
        url == Self::url(version) || (NATIVE == "aarch64" && url == upstream(version, "x86_64"))
    }
    fn sources(cache: &Path) -> Result<Vec<(String, String)>> {
        github_release::sourced_catalog(
            cache,
            Self::BIN,
            |version, _, url| {
                (Self::valid(version) && Self::accepts_url(version, url))
                    .then(|| version.to_owned())
            },
            Some(Self::url),
        )
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        Ok(Self::sources(cache)?
            .into_iter()
            .map(|(key, _)| key)
            .collect())
    }

    fn extract_source(
        ctx: &InstallContext,
        input: &Path,
        staging: &tempfile::TempDir,
        version: &str,
        url: &str,
    ) -> Result<tempfile::TempDir> {
        let arch = if url == upstream(version, "x86_64") {
            "x86_64"
        } else {
            NATIVE
        };
        // The official distribution includes the complete standard library and docs.
        let unpacked = unpack_prefixed_toolchain_xz(
            input,
            staging,
            &basename(version, arch),
            ArchiveLimits {
                entries: 98_304,
                bytes: 2 * 1024 * 1024 * 1024,
                xz_memory: 132 * 1024 * 1024,
            },
            || ctx.ensure_active(),
        )?;
        let script = unpacked.path().join("install.sh");
        let script = match script.symlink_metadata() {
            Ok(_) => checked_private_file(&script, unpacked.path())?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                // Some distributions already contain the installed tree.
                // The publisher checks bin/rustc, while the catalog also
                // requires an executable bin/cargo to consider Rust installed.
                let cargo =
                    checked_private_file(&unpacked.path().join(CARGO_BIN), unpacked.path())?;
                if cargo.metadata()?.permissions().mode() & 0o111 == 0 {
                    return Err(Error::new("archive", "Rust bin/cargo is not executable"));
                }
                return Ok(unpacked);
            }
            Err(error) => return Err(error.into()),
        };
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn preserve_the_admitted_archive_target_and_legacy_catalog() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let cache = root.join(github_release::CACHE);
        let version = "1.85.0";
        let intel = upstream(version, "x86_64");
        fs::write(
            &cache,
            serde_json::json!([{"version":version,"url":intel}]).to_string(),
        )
        .unwrap();
        assert_eq!(
            RustRelease::sources(&root).unwrap(),
            [(version.into(), intel)]
        );
        assert!(!RustRelease::accepts_url(
            version,
            &upstream("1.84.0", "x86_64")
        ));
        assert!(!RustRelease::accepts_url(
            version,
            &upstream(version, "i686")
        ));
        fs::write(&cache, serde_json::json!([version]).to_string()).unwrap();
        assert_eq!(
            RustRelease::sources(&root).unwrap(),
            [(version.into(), RustRelease::url(version))]
        );
    }
}

#[cfg(test)]
mod prebuilt_tests;
