use super::{CliProxyApiModule, releases::CliProxyApiRelease};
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
        .prefix("cliproxyapi-probe-")
        .tempdir_in(root)?;
    let home = directory.path();
    let mut command = Command::new(bin);
    command
        .env_clear()
        .current_dir(home)
        .env("HOME", home)
        .env("TMPDIR", home)
        .env("PATH", "/usr/bin:/bin")
        .arg("--help");
    Ok((directory, command))
}

pub(super) fn parse_version(output: Output) -> Result<String> {
    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        if let Some(version) = stdout.lines().chain(stderr.lines()).find_map(|line| {
            let tail = line.split_once("Version: ")?.1;
            let digits = tail
                .split(|c: char| !c.is_ascii_digit() && c != '.')
                .next()?;
            let parts = version_components(digits)?;
            Some(
                parts
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join("."),
            )
        }) {
            return Ok(version);
        }
    }
    Err(Error::new(
        "version",
        "Expected a valid CLIProxyAPI version banner",
    ))
}

impl InstallationProvider for CliProxyApiModule {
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
            name: CliProxyApiRelease::EXECUTABLE,
            formula: "cliproxyapi",
            alternatives: &["cliproxyapi"],
            system_roots: &[],
        };
        let packages = self.owner.path.join(CliProxyApiRelease::DIRECTORY);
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
                && !Packages::<CliProxyApiRelease>::owned_bin(&packages, &candidate.bin)
            {
                continue;
            }
            let found = self
                .cache
                .probe_with_fingerprint(
                    &candidate.bin,
                    "cliproxyapi/--help/1",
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
    fn accepts_only_successful_cliproxyapi_version_banners() {
        let output = |banner: &str, code: i32| Output {
            stdout: banner.as_bytes().to_owned(),
            stderr: vec![],
            status: ExitStatus::from_raw(code << 8),
        };
        for version in ["0.14", "0.25.4", "1.0.2.3.4"] {
            assert_eq!(
                parse_version(output(
                    &format!("CLIProxyAPI Version: {version}, Commit: test\n"),
                    0
                ))
                .unwrap(),
                version
            );
        }
        for banner in [
            "CLIProxyAPI 0.14.3",
            "other 0.25.4",
            "Version: 0/25",
            "Version: 0.1.2.3.4.5",
        ] {
            assert!(parse_version(output(banner, 0)).is_err());
        }
        assert!(parse_version(output("Version: 0.25.4", 1)).is_err());
    }
}
