use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
use flyenv_platform::{
    discovery::{
        DiscoveryLayout, discover_for_version_sort, padded_version_key, version_components,
    },
    scan,
    version_cache::Fingerprint,
};
use flyenv_shared::{Error, directory_batch::DirectoryBatch};

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Install {
    pub version: String,
    pub identity: Fingerprint,
}
impl InstallationProvider for RnacosModule {
    #[cfg(target_os = "linux")]
    fn check_command_target(&self, _bin: &std::path::Path) -> Result<()> {
        // The registry revalidates both this scan and its executable identity.
        Ok(())
    }

    fn installation_revision(&self) -> u64 {
        self.packages
            .revision
            .load(std::sync::atomic::Ordering::Acquire)
    }
    fn scan(&self, dirs: &[PathBuf]) -> Result<Vec<Installation>> {
        scan::with_deadline(scan::deadline(), || {
            self.environment.generation();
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
            name: "rnacos",
            formula: "r-nacos",
            alternatives: &[],
            system_roots: &[],
        };
        let packages = self.owner.path.join("packages");
        let candidates = discover_for_version_sort(
            layout,
            Some(&packages),
            dirs,
            &permit,
            &self.environment,
            batch,
        )?;
        let mut report = InstallationScan::default();
        let mut verified = BTreeMap::new();
        for c in candidates {
            permit.check()?;
            if c.source == "PoC" && !packages::Packages::owned_bin(&packages, &c.bin) {
                continue;
            }
            let version = self
                .cache
                .probe_with_fingerprint(
                    &c.bin,
                    "rnacos/version-offline/1",
                    || permit.check(),
                    |value: &String| version_components(value).is_some(),
                    |bin| {
                        let home = self.owner.create_subdirectory(Path::new("home"))?;
                        let mut command = probe(bin, &home);
                        let output = permit
                            .command_output(&mut command, std::time::Duration::from_secs(8))?;
                        parse(&output).map_err(|error| {
                            scan::version_probe_error(bin, "--version", &output, &error.message)
                        })
                    },
                )
                .map(|(version, identity)| {
                    verified.insert(
                        c.bin.clone(),
                        Install {
                            version: version.clone(),
                            identity,
                        },
                    );
                    version
                });
            report.record(
                Installation {
                    components: Default::default(),
                    bin: c.bin,
                    version: String::new(),
                    install_dir: c.install_dir,
                    source: c.source.into(),
                    in_path: c.in_path,
                    in_environment: c.in_environment,
                    aliases: c.aliases,
                    paths: Default::default(),
                },
                version,
            );
        }
        report
            .items
            .sort_by_key(|row| std::cmp::Reverse(padded_version_key(&row.version)));
        let mut existing = lock(&self.verified)?;
        permit.check()?;
        *existing = verified;
        Ok(report)
    }
}

pub(super) fn probe(bin: &Path, home: &Path) -> std::process::Command {
    let mut command = flyenv_platform::process::service_probe(bin, home);
    command.arg("--version");
    command
}

pub(super) fn parse(out: &std::process::Output) -> Result<String> {
    if !out.status.success() {
        return Err(Error::new("version", "The R-Nacos version command failed"));
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let mut words = stdout
        .split_whitespace()
        .chain(stderr.split_whitespace())
        .peekable();
    while let Some(name) = words.next() {
        if !name.eq_ignore_ascii_case("rnacos") {
            continue;
        }
        if let Some(next) = words.peek() {
            let version = next
                .strip_prefix(['v', 'V'])
                .unwrap_or(next)
                .split(|c: char| !c.is_ascii_digit() && c != '.')
                .next()
                .unwrap_or_default();
            if version_components(version).is_some() {
                return Ok(version.to_owned());
            }
        }
    }
    Err(Error::new("version", "Expected an rnacos version banner"))
}
