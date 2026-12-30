use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
use flyenv_platform::{
    discovery::{
        DiscoveryLayout, discover_for_version_sort, padded_version_key, version_components,
        version_in_banner,
    },
    scan,
    version_cache::Fingerprint,
};
use flyenv_shared::{Error, directory_batch::DirectoryBatch};

pub(super) struct Install {
    pub version: String,
    pub identity: Fingerprint,
}
impl InstallationProvider for MeilisearchModule {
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
            name: "meilisearch",
            formula: "meilisearch",
            alternatives: &[],
            system_roots: &[],
        };
        let packages = self
            .owner
            .path
            .join(<releases::Release as flyenv_core::download::managed_zip::Publisher>::DIRECTORY);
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
            if c.source == "PoC" && !Packages::<releases::Release>::owned_bin(&packages, &c.bin) {
                continue;
            }
            let version = self
                .cache
                .version(
                    &c.bin,
                    "meilisearch/version/1",
                    || permit.check(),
                    |s| version_components(s).is_some(),
                    |bin| {
                        let home = self.owner.create_subdirectory(Path::new("home"))?;
                        let mut cmd = probe(bin, &home);
                        let output =
                            permit.command_output(&mut cmd, std::time::Duration::from_secs(5))?;
                        let text = String::from_utf8_lossy(&output.stdout).into_owned()
                            + &String::from_utf8_lossy(&output.stderr);
                        version_in_banner(&text, "meilisearch ")
                            .filter(|_| output.status.success())
                            .map(str::to_owned)
                            .ok_or_else(|| {
                                scan::version_probe_error(
                                    bin,
                                    "--version",
                                    &output,
                                    "Expected a Meilisearch release banner",
                                )
                            })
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
            .sort_by_key(|row| std::cmp::Reverse(padded_version_key(&row.version)));
        let mut existing = lock(&self.verified)?;
        permit.check()?;
        *existing = verified;
        Ok(report)
    }
}

pub(super) fn probe(bin: &Path, home: &Path) -> std::process::Command {
    let mut cmd = std::process::Command::new(bin);
    cmd.current_dir(home)
        .env_clear()
        .env("HOME", home)
        .env("TMPDIR", home)
        .env("MEILI_NO_ANALYTICS", "true")
        .arg("--version");
    cmd
}

// A downloaded artifact must still confirm the exact publisher release.
pub(super) fn release_version(output: &std::process::Output) -> Result<String> {
    let text = String::from_utf8_lossy(&output.stdout);
    let version = text
        .trim()
        .strip_prefix("meilisearch ")
        .filter(|v| {
            output.status.success()
                && v.split('.').count() == 3
                && v.split('.')
                    .all(|part| !part.is_empty() && part.bytes().all(|c| c.is_ascii_digit()))
                && version_components(v).is_some()
        })
        .ok_or_else(|| Error::new("version", "Expected meilisearch X.Y.Z"))?;
    Ok(version.to_owned())
}
