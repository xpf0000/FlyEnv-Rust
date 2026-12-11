use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_layout},
    scan,
    version_cache::Fingerprint,
};
use flyenv_shared::{Error, directory_batch::DirectoryBatch};

pub(super) struct Install {
    pub version: String,
    pub identity: Fingerprint,
}
impl InstallationProvider for MinioModule {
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
            name: "minio",
            formula: "minio",
            alternatives: &[],
            system_roots: &[],
        };
        let candidates =
            discover_with_layout(layout, None, dirs, &permit, &self.environment, batch)?;
        let mut report = InstallationScan::default();
        let mut verified = BTreeMap::new();
        for c in candidates {
            let version = self
                .cache
                .version(
                    &c.bin,
                    "minio/version/1",
                    || permit.check(),
                    valid_release,
                    |bin| {
                        let home = self.owner.create_subdirectory(Path::new("home"))?;
                        let mut cmd = std::process::Command::new(bin);
                        cmd.current_dir(&home)
                            .env_clear()
                            .env("HOME", &home)
                            .env("TMPDIR", &home)
                            .env("MINIO_UPDATE", "off")
                            .arg("--version");
                        let output =
                            permit.command_output(&mut cmd, std::time::Duration::from_secs(5))?;
                        if !output.status.success() {
                            return Err(Error::new("version", "MinIO version probe failed"));
                        }
                        let text = String::from_utf8_lossy(&output.stdout);
                        let version = text
                            .lines()
                            .find_map(|s| s.strip_prefix("minio version "))
                            .and_then(|s| s.split_once(" (commit-id="))
                            .filter(|(release, commit)| {
                                valid_release(release)
                                    && commit.strip_suffix(')').is_some_and(|id| {
                                        !id.is_empty() && id.bytes().all(|b| b.is_ascii_hexdigit())
                                    })
                            })
                            .ok_or_else(|| {
                                Error::new("version", "Expected the MinIO release banner")
                            })?;
                        Ok(version.0.to_owned())
                    },
                )
                .and_then(|version| {
                    let identity = Fingerprint::read(&c.bin)?;
                    verified.insert(
                        c.bin.clone(),
                        Install {
                            version: version.clone(),
                            identity,
                        },
                    );
                    Ok(version)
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
            .sort_by_key(|row| std::cmp::Reverse(row.version.clone()));
        let mut existing = lock(&self.verified)?;
        permit.check()?;
        *existing = verified;
        Ok(report)
    }
}

fn valid_release(version: &str) -> bool {
    version.strip_prefix("RELEASE.").is_some_and(|date| {
        chrono::NaiveDateTime::parse_from_str(date, "%Y-%m-%dT%H-%M-%SZ").is_ok()
            && date.len() == 20
    })
}
