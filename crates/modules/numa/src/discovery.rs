use super::{NumaModule, releases::NumaRelease};
use flyenv_core::download::managed_zip::{Packages, Publisher};
use flyenv_module_api::{
    module::InstallationProvider,
    service::{Installation, InstallationScan},
};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_layout, version_components},
    scan,
    version_cache::Fingerprint,
};
use flyenv_shared::{Error, Result, directory_batch::DirectoryBatch, lock};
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

pub(super) fn probe_in(bin: &Path, root: &Path) -> Result<(tempfile::TempDir, Command)> {
    let directory = tempfile::Builder::new()
        .prefix("numa-probe-")
        .tempdir_in(root)?;
    let home = directory.path();
    let mut command = Command::new(bin);
    command
        .env_clear()
        .current_dir(home)
        .env("HOME", home)
        .env("TMPDIR", home)
        .env("PATH", "/usr/bin:/bin")
        .arg("--version");
    Ok((directory, command))
}

pub(super) fn parse_version(output: Output) -> Result<String> {
    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        if let Some(version) = stdout.lines().chain(stderr.lines()).find_map(|line| {
            let mut parts = line.split_whitespace();
            if parts.next()? != "numa" {
                return None;
            }
            let release = parts.next()?;
            version_components(release).map(|_| release.to_owned())
        }) {
            return Ok(version);
        }
    }
    Err(Error::new(
        "version",
        "Expected a valid Numa version banner",
    ))
}

impl InstallationProvider for NumaModule {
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
            name: NumaRelease::BIN,
            formula: "numa",
            alternatives: &[],
            system_roots: &[],
        };
        let packages = self.owner.path.join(NumaRelease::DIRECTORY);
        let candidates = discover_with_layout(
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
            if (candidate.source == "PoC" || candidate.bin.starts_with(&packages))
                && !Packages::<NumaRelease>::owned_bin(&packages, &candidate.bin)
            {
                continue;
            }
            let found = self
                .cache
                .probe_with_fingerprint(
                    &candidate.bin,
                    "numa/--version/1",
                    || permit.check(),
                    |version: &String| version_components(version).is_some(),
                    |bin| {
                        let (_private, mut probe) = probe_in(bin, &probe_root)?;
                        parse_version(permit.command_output(&mut probe, Duration::from_secs(10))?)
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
            .sort_by_cached_key(|row| std::cmp::Reverse(version_components(&row.version)));
        let mut existing = lock(&self.verified)?;
        permit.check()?;
        *existing = verified;
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;

    #[test]
    fn accepts_only_successful_numa_version_banners() {
        let output = |banner: &str, code: i32| Output {
            stdout: banner.as_bytes().to_owned(),
            stderr: vec![],
            status: ExitStatus::from_raw(code << 8),
        };
        for version in ["0.14", "0.25.4", "1.0.2.3.4"] {
            assert_eq!(
                parse_version(output(&format!("numa {version}\n"), 0)).unwrap(),
                version
            );
        }
        for banner in [
            "NUMA 0.14.3",
            "other 0.25.4",
            "numa 0.25/4",
            "numa 0.1.2.3.4.5",
        ] {
            assert!(parse_version(output(banner, 0)).is_err());
        }
        assert!(parse_version(output("numa 0.25.4", 1)).is_err());
    }
}
