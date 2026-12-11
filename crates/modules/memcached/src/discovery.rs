use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_with_layout, version_components},
    scan,
    version_cache::Fingerprint,
};
use flyenv_shared::{Error, directory_batch::DirectoryBatch};

pub(super) struct Install {
    pub version: String,
    pub identity: Fingerprint,
}
impl InstallationProvider for MemcachedModule {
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
            name: "memcached",
            formula: "memcached",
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
                    "memcached/-V/1",
                    || permit.check(),
                    |s| version_components(s).is_some(),
                    |bin| {
                        let (ok, text) = permit.version_output(bin, "-V")?;
                        text.trim()
                            .strip_prefix("memcached ")
                            .filter(|s| ok && version_components(s).is_some())
                            .map(str::to_owned)
                            .ok_or_else(|| Error::new("version", "Expected memcached -V output"))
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
            .sort_by_key(|row| std::cmp::Reverse(version_components(&row.version)));
        let mut existing = lock(&self.verified)?;
        permit.check()?;
        *existing = verified;
        Ok(report)
    }
}
