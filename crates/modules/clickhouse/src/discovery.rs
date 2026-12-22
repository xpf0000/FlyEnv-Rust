use super::{ClickHouseModule, Packages};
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
    process::{Command, Output},
    time::Duration,
};

#[derive(Clone)]
pub(super) struct Install {
    pub version: String,
    pub identity: Fingerprint,
}

impl InstallationProvider for ClickHouseModule {
    fn installation_revision(&self) -> u64 {
        self.packages
            .revision
            .load(std::sync::atomic::Ordering::Acquire)
    }

    fn scan(&self, dirs: &[std::path::PathBuf]) -> Result<Vec<Installation>> {
        scan::with_deadline(scan::deadline(), || {
            self.scan_in_batch(dirs, &Default::default())
        })
    }

    fn scan_in_batch(
        &self,
        dirs: &[std::path::PathBuf],
        batch: &DirectoryBatch,
    ) -> Result<Vec<Installation>> {
        self.scan_report_in_batch(dirs, batch)?.verified()
    }

    fn scan_report_in_batch(
        &self,
        dirs: &[std::path::PathBuf],
        batch: &DirectoryBatch,
    ) -> Result<InstallationScan> {
        let permit = self.scans.start()?;
        let layout = DiscoveryLayout {
            name: "clickhouse",
            formula: "clickhouse",
            alternatives: &[],
            system_roots: &[],
        };
        let packages = self.owner.path.join("packages");
        let candidates = discover_with_layout(
            layout,
            Some(&packages),
            dirs,
            &permit,
            &self.environment,
            batch,
        )?;
        let mut report = InstallationScan::default();
        let mut verified = BTreeMap::new();
        let home = self.owner.create_subdirectory(Path::new("home"))?;
        for candidate in candidates {
            permit.check()?;
            if candidate.source == "PoC" && !Packages::owned_bin(&packages, &candidate.bin) {
                continue;
            }
            let found = self
                .cache
                .probe_with_fingerprint(
                    &candidate.bin,
                    "clickhouse/version/2",
                    || permit.check(),
                    |version: &String| version_components(version).is_some(),
                    |bin| {
                        parse(
                            permit
                                .command_output(&mut probe(bin, &home), Duration::from_secs(10))?,
                        )
                    },
                )
                .map(|(version, identity)| {
                    verified.insert(
                        candidate.bin.clone(),
                        Install {
                            version: version.clone(),
                            identity,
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
            .sort_by_key(|row| std::cmp::Reverse(version_components(&row.version)));
        let mut existing = lock(&self.verified)?;
        permit.check()?;
        *existing = verified;
        Ok(report)
    }
}

pub(super) fn probe(bin: &Path, home: &Path) -> Command {
    let mut command = Command::new(bin);
    command
        .env_clear()
        .current_dir(home)
        .env("HOME", home)
        .env("TMPDIR", home)
        .env("PATH", "/usr/bin:/bin")
        .arg("--version");
    command
}

pub(super) fn parse(output: Output) -> Result<String> {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let version = stdout.lines().chain(stderr.lines()).find_map(|line| {
        let banner = line.trim().strip_prefix("ClickHouse ")?;
        let (_, value) = banner.split_once("version ")?;
        value
            .split_whitespace()
            .next()
            .filter(|v| version_components(v).is_some())
    });
    match (output.status.success(), version) {
        (true, Some(version)) => Ok(version.into()),
        _ => Err(Error::new(
            "version",
            "Expected a ClickHouse version banner",
        )),
    }
}

#[test]
fn local_banners_accept_historical_widths_only_on_success() {
    use std::os::unix::process::ExitStatusExt;
    let banner = |version: &str, code| Output {
        status: std::process::ExitStatus::from_raw(code << 8),
        stdout: format!("ClickHouse local version {version} (official build).").into_bytes(),
        stderr: vec![],
    };
    for version in ["22.8", "22.8.1", "26.3.77.6", "20.1.2.3.4"] {
        assert_eq!(parse(banner(version, 0)).unwrap(), version);
        assert!(parse(banner(version, 1)).is_err());
    }
    for invalid in ["22", "22.8.beta", "1.2.3.4.5.6"] {
        assert!(parse(banner(invalid, 0)).is_err());
    }
}
