//! Official Apache Kafka binary releases. Neither the web catalog nor a
//! client-supplied version can choose a download host or filesystem path.
mod catalog;
mod tree;

use flyenv_core::download::{InstallContext, managed_zip};
use flyenv_shared::{
    Error, Result,
    archive::{Format, unpack_cancellable},
};
use std::path::{Path, PathBuf};

const CDN: &str = "https://downloads.apache.org/kafka";
const ARCHIVE: &str = "https://archive.apache.org/dist/kafka";
pub(crate) const BIN: &str = "bin/kafka-server-start.sh";
const SCALA: &str = "kafka_2.13";

fn parts(version: &str) -> Option<[u32; 3]> {
    let mut iter = version.split('.');
    let mut value = [0; 3];
    for part in &mut value {
        let digits = iter.next()?;
        if digits.is_empty()
            || digits.len() > 1 && digits.starts_with('0')
            || !digits.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        *part = digits.parse().ok()?;
    }
    (iter.next().is_none() && value >= [3, 5, 0]).then_some(value)
}

pub(crate) fn valid(version: &str) -> bool {
    parts(version).is_some()
}
fn archive_name(version: &str) -> String {
    format!("{SCALA}-{version}.tgz")
}

pub(super) fn catalog_checked(
    root: &Path,
    verify: impl FnOnce() -> Result<()>,
) -> Result<Vec<catalog::Release>> {
    catalog::catalog(root, verify)
}

#[derive(Default)]
pub(super) struct Publisher;
impl managed_zip::Publisher for Publisher {
    const BIN: &'static str = SCALA;
    const EXECUTABLE: &'static str = BIN;
    const INSTALL_MARKER: Option<&'static str> = Some("bin/kafka-topics.sh");
    const ARCHIVE: (Format, &'static str) = (Format::TarGz, "tgz");
    const MAX_PACKAGE: u64 = 384 * 1024 * 1024;

    fn flyenv_dirs(version: &str) -> Vec<PathBuf> {
        if !valid(version) {
            return vec![];
        }
        vec![
            Path::new("kafka").join(version),
            PathBuf::from(format!("static-kafka-{version}")),
        ]
    }
    fn flyenv_resources(dir: &Path, version: &str) -> Result<Option<String>> {
        let jar = dir
            .join("libs")
            .join(format!("kafka-clients-{version}.jar"));
        flyenv_core::files::checked_private_file(&jar, dir)?;
        tree::identity(dir, || {
            flyenv_platform::command::check_active().map_err(Error::from)
        })
        .map(Some)
    }
    fn dirname(version: &str) -> String {
        version.to_owned()
    }
    fn url(version: &str) -> String {
        // The durable receipt identifies the Apache archive, even after a
        // version leaves the CDN. The displayed URL is the live HEAD result.
        format!("{ARCHIVE}/{version}/{}", archive_name(version))
    }
    fn urls(version: &str) -> Vec<String> {
        [CDN, ARCHIVE]
            .into_iter()
            .map(|base| format!("{base}/{version}/{}", archive_name(version)))
            .collect()
    }
    fn valid(version: &str) -> bool {
        valid(version)
    }
    fn catalog(cache: &Path) -> Result<Vec<String>> {
        Ok(catalog_checked(cache, || Ok(()))?
            .into_iter()
            .map(|r| r.version)
            .collect())
    }

    fn extract(
        ctx: &InstallContext,
        archive: &Path,
        staging: &tempfile::TempDir,
        _version: &str,
    ) -> Result<tempfile::TempDir> {
        unpack_cancellable(archive, staging, Format::TarGz, 768 * 1024 * 1024, || {
            ctx.ensure_active()
        })
    }
    fn root(tree: &Path, version: &str) -> PathBuf {
        tree.join(format!("{SCALA}-{version}"))
    }

    fn prepare(ctx: &InstallContext, bin: &Path, _: &Path) -> Result<Option<String>> {
        let root = bin
            .ancestors()
            .nth(2)
            .ok_or_else(|| Error::new("path", bin.display()))?;
        tree::identity(root, || ctx.ensure_active()).map(Some)
    }
    fn check_resources(root: &Path, expected: Option<&str>) -> Result<()> {
        if Some(
            tree::identity(root, || {
                flyenv_platform::command::check_active().map_err(Error::from)
            })?
            .as_str(),
        ) != expected
        {
            return Err(Error::new(
                "ownership",
                "The Kafka distribution changed. Preserve its configuration and data.",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use managed_zip::Publisher as _;
    #[test]
    fn exact_apache_version_path() {
        for bad in [
            "3.4.99",
            "3.05.1",
            "4.0",
            "4.0.0.1",
            "4.0.0-rc",
            "1/../4.0.0",
            "4.0.+1",
        ] {
            assert!(!valid(bad));
        }
        assert!(valid("3.5.0"));
        assert_eq!(Publisher::EXECUTABLE, "bin/kafka-server-start.sh");
        assert_eq!(
            Publisher::root(Path::new("stage"), "4.4.0"),
            Path::new("stage/kafka_2.13-4.4.0")
        );
        let urls = Publisher::urls("4.4.0");
        assert!(urls[0].starts_with(CDN));
        assert!(urls[1].starts_with(ARCHIVE));
    }
}
