use super::{Distribution, TemporalModule, releases};
use flyenv_core::download::managed_zip::Packages;
use flyenv_module_api::{
    module::InstallationProvider,
    service::{Installation, InstallationScan},
};
use flyenv_platform::{
    discovery::{
        DiscoveryLayout, discover_for_version_sort, padded_version_key, version_components,
    },
    scan,
    version_cache::Fingerprint,
};
use flyenv_shared::{Result, directory_batch::DirectoryBatch, lock};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
    time::Duration,
};

#[derive(Clone)]
pub(super) struct InstallationIdentity {
    pub version: String,
    pub fingerprint: Fingerprint,
}

impl<D: Distribution> InstallationProvider for TemporalModule<D> {
    #[cfg(target_os = "linux")]
    fn check_command_target(&self, _bin: &std::path::Path) -> Result<()> {
        // The registry revalidates both this scan and its executable identity.
        Ok(())
    }

    fn installation_revision(&self) -> u64 {
        self.packages.revision.load(Ordering::Acquire)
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
            name: D::BIN,
            formula: "temporal",
            alternatives: &[],
            system_roots: &[],
        };
        let packages = self.owner.path.join(D::DIRECTORY);
        let candidates = discover_for_version_sort(
            layout,
            Some(&packages),
            dirs,
            &permit,
            &self.environment,
            batch,
        )?;
        let home = self.owner.create_subdirectory(Path::new("home"))?;
        let mut report = InstallationScan::default();
        let mut verified = BTreeMap::new();
        for candidate in candidates {
            permit.check()?;
            if candidate.source == "PoC" && !Packages::<D>::owned_bin(&packages, &candidate.bin) {
                continue;
            }
            let other = if D::DEV_SERVER {
                "temporal-server"
            } else {
                "temporal"
            };
            if candidate.bin.file_name().is_some_and(|name| name == other) {
                continue;
            }
            let found = self
                .cache
                .probe_with_fingerprint(
                    &candidate.bin,
                    D::VERSION_CACHE_KEY,
                    || permit.check(),
                    |version: &String| version_components(version).is_some(),
                    |bin| {
                        let output = permit.command_output(
                            &mut releases::probe(bin, &home),
                            Duration::from_secs(10),
                        )?;
                        releases::parse_version::<D>(&output).map_err(|error| {
                            scan::version_probe_error(bin, "--version", &output, &error.message)
                        })
                    },
                )
                .map(|(version, fingerprint)| {
                    verified.insert(
                        candidate.bin.clone(),
                        InstallationIdentity {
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
            .sort_by_cached_key(|row| std::cmp::Reverse(padded_version_key(&row.version)));
        let mut existing = lock(&self.verified)?;
        permit.check()?;
        *existing = verified;
        Ok(report)
    }
}
