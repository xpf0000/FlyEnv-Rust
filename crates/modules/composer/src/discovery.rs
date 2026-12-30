use super::phar::read_version;
use super::*;
use flyenv_module_api::service::{Installation, InstallationScan};
use flyenv_platform::{
    discovery::{DiscoveryLayout, discover_documents, version_components},
    scan,
};
use flyenv_shared::directory_batch::DirectoryBatch;

impl InstallationProvider for ComposerModule {
    fn alias_interpreter(&self) -> Option<&'static str> {
        Some("php")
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
            name: "composer",
            formula: "composer",
            alternatives: &[],
            system_roots: &[],
        };
        let packages = self.owner.path.join("packages");
        let mut report = InstallationScan::default();
        for c in discover_documents(
            layout,
            Some(&packages),
            dirs,
            &permit,
            &self.environment,
            batch,
        )? {
            if (c.source == "PoC" || c.bin.starts_with(&packages))
                && !releases::Packages::owned_bin(&packages, &c.bin)
            {
                continue;
            }
            let version = self.cache.version(
                &c.bin,
                "composer/phar-version/1",
                || permit.check(),
                |v| version_components(v).is_some(),
                |bin| read_version(bin, || permit.check()),
            );
            report.record(
                Installation {
                    components: Default::default(),
                    bin: c.bin,
                    install_dir: c.install_dir,
                    version: String::new(),
                    in_path: c.in_path,
                    in_environment: c.in_environment,
                    source: c.source.into(),
                    aliases: c.aliases,
                    paths: Default::default(),
                },
                version,
            );
        }
        report
            .items
            .sort_by_cached_key(|row| std::cmp::Reverse(version_components(&row.version)));
        let mut verified = lock(&self.verified)?;
        permit.check()?;
        *verified = report.items.iter().map(|row| row.bin.clone()).collect();
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, fs, io};

    #[test]
    fn scans_binary_data_in_blocks_and_honors_cancellation() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let file = tmp.path().join("composer");
        let mut data = vec![0xff; 65530];
        data.extend_from_slice(b"public const VERSION = '2.10.3';");
        fs::write(&file, data)?;
        assert_eq!(read_version(&file, || Ok(()))?, "2.10.3");
        let calls = Cell::new(0);
        assert!(
            read_version(&file, || {
                if calls.replace(1) == 0 {
                    Ok(())
                } else {
                    Err(io::ErrorKind::Interrupted.into())
                }
            })
            .is_err()
        );
        for bad in ["2", "2.1.0-dev", "2.1.0.0.0.0", "2.x", ""] {
            fs::write(&file, format!("public const VERSION = '{bad}';"))?;
            assert!(read_version(&file, || Ok(())).is_err());
        }
        Ok(())
    }
}
