use super::PureFtpd;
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
    fs::OpenOptions,
    io::Read,
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::Path,
    path::PathBuf,
};

#[derive(Clone, Eq, PartialEq)]
pub(super) struct Installed {
    pub version: String,
    pub install_dir: PathBuf,
    pub fingerprint: Fingerprint,
}

// Original allInstalledVersions reads the embedded software header. Never
// execute the daemon to identify it, even for a custom scan directory.
fn version(bin: &Path) -> Result<String> {
    let mut file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW_ANY)
        .open(bin)?;
    let meta = file.metadata()?;
    if !meta.is_file() || meta.len() > 128 * 1024 * 1024 || meta.permissions().mode() & 0o111 == 0 {
        return Err(Error::new(
            "version",
            "Expected an executable Pure-FTPd file",
        ));
    }
    let mut bytes = Vec::new();
    file.by_ref()
        .take(128 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > 128 * 1024 * 1024 {
        return Err(Error::new("version", "Pure-FTPd binary too large"));
    }
    let tag = b"#Software: Pure-FTPd ";
    for (i, _) in bytes
        .windows(tag.len())
        .enumerate()
        .filter(|(_, v)| *v == tag)
    {
        let tail = &bytes[i + tag.len()..];
        let size = tail
            .iter()
            .take_while(|v| v.is_ascii_digit() || **v == b'.')
            .count();
        let value = std::str::from_utf8(&tail[..size])
            .unwrap_or_default()
            .trim_end_matches('.');
        if (2..=5).contains(&value.split('.').count()) && version_components(value).is_some() {
            return Ok(value.into());
        }
    }
    Err(Error::new("version", "Pure-FTPd version header not found"))
}
impl InstallationProvider for PureFtpd {
    fn command_path<'a>(&self, _item: &'a Installation) -> Option<&'a Path> {
        None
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
            name: "pure-ftpd",
            formula: "pure-ftpd",
            alternatives: &[],
            system_roots: &[],
        };
        let candidates =
            discover_with_layout(layout, None, dirs, &permit, &self.environment, batch)?;
        let mut report = InstallationScan::default();
        let mut verified = BTreeMap::new();
        for candidate in candidates {
            permit.check()?;
            let found = self
                .cache
                .probe_with_fingerprint(
                    &candidate.bin,
                    "pure-ftpd/software-header/1",
                    || permit.check(),
                    |version: &String| version_components(version).is_some(),
                    version,
                )
                .map(|(version, fingerprint)| {
                    verified.insert(
                        candidate.bin.clone(),
                        Installed {
                            version: version.clone(),
                            install_dir: candidate.install_dir.clone(),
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
