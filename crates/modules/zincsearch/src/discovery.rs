use super::{ZincSearchModule, releases::ZincRelease};
use flyenv_core::download::managed_zip::{Packages, Publisher};
use flyenv_module_api::{
    module::InstallationProvider,
    service::{Installation, InstallationScan},
};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_for_version_sort, version_components},
    scan,
    version_cache::Fingerprint,
};
use flyenv_shared::{Result, directory_batch::DirectoryBatch, lock};
use std::{
    collections::BTreeMap,
    path::Path,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::Ordering,
    time::Duration,
};

#[derive(Clone, Eq, PartialEq)]
pub(super) struct Installed {
    pub version: String,
    pub fingerprint: Fingerprint,
}

pub(super) fn version_key(version: &str) -> Option<Vec<u32>> {
    let (number, suffix) = version.split_once('-').unwrap_or((version, ""));
    let mut numbers = version_components(number).filter(|v| v.len() == 3)?;
    if version.ends_with('-') || number.split('.').any(|p| p.len() > 1 && p.starts_with('0')) {
        return None;
    }
    let stage = if suffix.is_empty() {
        [4, 0]
    } else {
        let offset = suffix.find(|c: char| c.is_ascii_digit())?;
        let (label, serial) = suffix.split_at(offset);
        let serial: u32 = serial.parse().ok()?;
        if serial.to_string() != suffix[offset..] {
            return None;
        }
        let order = match label {
            "alpha" => 1,
            "beta" => 2,
            "rc" => 3,
            _ => return None,
        };
        [order, serial]
    };
    numbers.extend(stage);
    Some(numbers)
}

pub(super) fn probe_in(bin: &Path, root: &Path) -> Result<(tempfile::TempDir, Command)> {
    let directory = tempfile::Builder::new()
        .prefix("zincsearch-probe-")
        .tempdir_in(root)?;
    // Both known ZincSearch branches initialize a store before processing "version".
    // The probe has a private cwd, data and temporary credentials independent of user config.
    let home = directory.path();
    let mut command = Command::new(bin);
    command
        .env_clear()
        .current_dir(home)
        .env("HOME", home)
        .env("TMPDIR", home)
        .env("PATH", "/usr/bin:/bin")
        .env("ZINC_DATA_PATH", home.join("data"))
        .env("ZINC_FIRST_ADMIN_USER", "flyenv-probe")
        .env(
            "ZINC_FIRST_ADMIN_PASSWORD",
            home.file_name().unwrap_or_default(),
        )
        .env("ZINC_SERVER_ADDRESS", "127.0.0.1")
        .env("ZINC_TELEMETRY", "false")
        .env("ZINC_SENTRY", "false")
        .env("ZINC_PROFILER", "false")
        .arg("version");
    Ok((directory, command))
}

// Published prereleases keep their full identity for ordering and data ownership.
// Local binaries may report two to five numeric components.
fn installed_key(release: &str) -> Option<Vec<u32>> {
    if release.contains('-') {
        let mut key = version_key(release)?;
        key.splice(3..3, [0, 0]);
        return Some(key);
    }
    let mut key = version_components(release)?;
    key.resize(5, 0);
    key.extend([4, 0]);
    Some(key)
}

fn parse_version(bin: &Path, output: Output) -> Result<String> {
    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        if let Some(version) = stdout.lines().chain(stderr.lines()).find_map(|line| {
            let line = line.trim().to_ascii_lowercase();
            let (_, reported) = line.split_once("zinc version ")?;
            let reported = reported.strip_prefix('v').unwrap_or(reported);
            let number = reported
                .split(|ch: char| !ch.is_ascii_digit() && ch != '.')
                .next()?
                .trim_end_matches('.');
            version_components(number)?;
            let rest = reported.strip_prefix(number)?;
            if rest.starts_with('-') {
                let release = reported
                    .split(|ch: char| !ch.is_ascii_alphanumeric() && !matches!(ch, '.' | '-'))
                    .next()?;
                version_key(release).map(|_| release.to_owned())
            } else {
                Some(number.to_owned())
            }
        }) {
            return Ok(version);
        }
    }
    Err(scan::version_probe_error(
        bin,
        "version",
        &output,
        "Expected a valid ZincSearch version banner",
    ))
}

impl InstallationProvider for ZincSearchModule {
    fn installation_revision(&self) -> u64 {
        self.packages.revision.load(Ordering::Acquire)
    }

    fn scan(&self, dirs: &[PathBuf]) -> Result<Vec<Installation>> {
        scan::with_deadline(scan::deadline(), || {
            self.scan_in_batch(dirs, &Default::default())
        })
    }

    fn scan_in_batch(&self, dirs: &[PathBuf], batch: &DirectoryBatch) -> Result<Vec<Installation>> {
        self.scan_report_in_batch(dirs, batch)?.verified()
    }

    fn scan_report_in_batch(
        &self,
        dirs: &[PathBuf],
        batch: &DirectoryBatch,
    ) -> Result<InstallationScan> {
        let permit = self.scans.start()?;
        let layout = DiscoveryLayout {
            name: ZincRelease::BIN,
            formula: "zincsearch",
            alternatives: &[],
            system_roots: &[],
        };
        let packages = self.owner.path.join(ZincRelease::DIRECTORY);
        let candidates = discover_for_version_sort(
            layout,
            Some(&packages),
            dirs,
            &permit,
            &self.environment,
            batch,
        )?;
        let probe_root = self.owner.create_subdirectory(Path::new("probe"))?;
        let mut report = InstallationScan::default();
        let mut verified = BTreeMap::new();
        for candidate in candidates {
            permit.check()?;
            if candidate.source == "PoC"
                && !Packages::<ZincRelease>::owned_bin(&packages, &candidate.bin)
            {
                continue;
            }
            let found = self
                .cache
                .probe_with_fingerprint(
                    &candidate.bin,
                    "zincsearch/version/full/1",
                    || permit.check(),
                    |version: &String| installed_key(version).is_some(),
                    |bin| {
                        let (_private, mut probe) = probe_in(bin, &probe_root)?;
                        parse_version(
                            bin,
                            permit.command_output(&mut probe, Duration::from_secs(10))?,
                        )
                    },
                )
                .map(|(version, fingerprint)| {
                    verified.insert(
                        candidate.bin.clone(),
                        Installed {
                            version: version.clone(),
                            fingerprint,
                        },
                    );
                    version
                });
            report.record(
                Installation {
                    version: String::new(),
                    bin: candidate.bin,
                    install_dir: candidate.install_dir,
                    source: candidate.source.into(),
                    in_path: candidate.in_path,
                    in_environment: candidate.in_environment,
                    aliases: candidate.aliases,
                    components: Default::default(),
                    paths: Default::default(),
                },
                found,
            );
        }
        report
            .items
            .sort_by_cached_key(|row| std::cmp::Reverse(installed_key(&row.version)));
        let mut existing = lock(&self.verified)?;
        permit.check()?;
        *existing = verified;
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::version_key;

    #[test]
    fn preserves_and_orders_the_original_beta_releases() {
        let ordered = ["0.4.10", "1.0.0-beta1", "1.0.0-beta3", "1.0.0-rc1", "1.0.0"];
        assert!(
            ordered
                .windows(2)
                .all(|pair| version_key(pair[0]).unwrap() < version_key(pair[1]).unwrap())
        );
        for version in [
            "1.0.0-beta",
            "1.0.0-beta03",
            "1.0.0/../beta",
            "1.0.0-",
            "v1.0.0",
        ] {
            assert!(version_key(version).is_none(), "{version}");
        }
    }
}
