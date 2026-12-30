use flyenv_core::download::{InstallContext, github_release, managed_zip::Publisher};
use flyenv_platform::discovery::version_components;
use flyenv_shared::{
    Result,
    archive::{Format, unpack_toolchain_xz},
};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct Zig;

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

impl Publisher for Zig {
    const CACHED_ARCHIVE_PROGRESS: bool = cfg!(target_os = "macos");
    const BIN: &'static str = "zig";
    const ARCHIVE: (Format, &'static str) = (Format::TarXz, "tar.xz");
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
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_and_development_artifacts_use_the_right_architecture() {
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
