use super::{
    RustFsModule,
    releases::{RustFsRelease, parse_version, probe, version_key},
};
use flyenv_core::download::managed_zip::{Packages, Publisher};
use flyenv_module_api::{
    module::InstallationProvider,
    service::{Installation, InstallationScan},
};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_layout},
    scan,
    version_cache::Fingerprint,
};
use flyenv_shared::{Result, directory_batch::DirectoryBatch, lock};
use std::{
    collections::BTreeMap, path::Path, path::PathBuf, sync::atomic::Ordering, time::Duration,
};

#[derive(Clone, Eq, PartialEq)]
pub(super) struct Installed {
    pub version: String,
    pub fingerprint: Fingerprint,
}

impl InstallationProvider for RustFsModule {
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
            name: RustFsRelease::BIN,
            formula: "rustfs",
            alternatives: &[],
            system_roots: &[],
        };
        let packages = self.owner.path.join(RustFsRelease::DIRECTORY);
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
            if candidate.source == "PoC"
                && !Packages::<RustFsRelease>::owned_bin(&packages, &candidate.bin)
            {
                continue;
            }
            let found = self
                .cache
                .probe_with_fingerprint(
                    &candidate.bin,
                    "rustfs/version/full/1",
                    || permit.check(),
                    |version: &String| version_key(version).is_some(),
                    |bin| {
                        let private = tempfile::tempdir_in(&probe_root)?;
                        parse_version(permit.command_output(
                            &mut probe(bin, private.path()),
                            Duration::from_secs(12),
                        )?)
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
            .sort_by_cached_key(|row| std::cmp::Reverse(version_key(&row.version)));
        let mut existing = lock(&self.verified)?;
        permit.check()?;
        *existing = verified;
        Ok(report)
    }
}
