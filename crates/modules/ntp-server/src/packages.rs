//! Each version owns a transfer and receipt snapshot. The host revokes plugin
//! admission before calling shutdown, so no page needs to retain a worker.
use super::{
    NtpModule,
    releases::{self, BIN, Publisher},
};
use flyenv_core::download::{
    Progress, TransferState,
    managed_zip::{Packages as Release, Publisher as _},
};
use flyenv_module_api::{
    download::ReleaseInfo,
    module::{ServiceProvider, VersionProvider},
    service::{Phase, ServiceAction},
};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    sync::{Arc, Mutex, atomic::AtomicU64},
    time::{Duration, Instant},
};

type Package = Arc<Release<Publisher>>;

#[derive(Default)]
struct Jobs {
    listed: BTreeSet<String>,
    entries: BTreeMap<String, Package>,
    last: Option<Package>,
}

#[derive(Default)]
pub(super) struct Packages {
    pub(super) revision: Arc<AtomicU64>,
    jobs: Mutex<Jobs>,
}

fn active(progress: &Progress) -> bool {
    matches!(
        progress.state,
        TransferState::Downloading | TransferState::Verifying | TransferState::Installing
    )
}

// The shared counter tracks bytes. The plugin reports completion only
// after the checksum, extraction and atomic publication all succeeded.
fn present(mut row: Progress) -> Progress {
    row.percent = match row.state {
        TransferState::Installed => Some(100.0),
        _ => row.percent.map(|n| n.min(99.0)),
    };
    row
}

impl Packages {
    fn entry(&self, jobs: &mut Jobs, version: &str) -> Package {
        jobs.entries
            .entry(version.to_owned())
            .or_insert_with(|| {
                let mut release = Release::default();
                release.revision = self.revision.clone();
                Arc::new(release)
            })
            .clone()
    }

    pub(super) fn shutdown(&self) -> Result<()> {
        let jobs = lock(&self.jobs)?;
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut result = Ok(());
        for release in jobs.entries.values() {
            result = result.and(release.transfer.cancel().map(drop));
        }
        for release in jobs.entries.values() {
            result = result.and(
                release
                    .transfer
                    .shutdown(deadline.saturating_duration_since(Instant::now())),
            );
        }
        result
    }
}

// An interrupted removal can leave an empty version directory. Never recurse,
// follow links or erase files to make room for an installation.
fn discard_empty(owner: &ManagedDirectory, version: &str) -> Result<()> {
    let root = owner.create_subdirectory(Path::new(Publisher::DIRECTORY))?;
    let path = root.join(version);
    if path.is_symlink() {
        return Err(Error::new("ownership", path.display()));
    }
    if path.try_exists()? && path.canonicalize()? == path && fs::read_dir(&path)?.next().is_none() {
        fs::remove_dir(path)?;
    }
    Ok(())
}

impl VersionProvider for NtpModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.check_root()?;
        let cache = self.owner.create_subdirectory(Path::new("cache"))?;
        let rows = releases::catalog_checked(&cache, || self.check_root())?;
        let mut jobs = lock(&self.packages.jobs)?;
        self.check_root()?;
        let mut catalog = Vec::with_capacity(rows.len());
        for row in rows {
            let release = self.packages.entry(&mut jobs, &row.version);
            let removal_identity = match release.inspect_release(&self.owner, &row.version) {
                Ok(identity) => identity,
                Err(error) if matches!(error.code, "missing" | "ownership") => None,
                Err(error) => return Err(error),
            };
            catalog.push(ReleaseInfo {
                version: row.version,
                url: row.url,
                installed: removal_identity.is_some(),
                managed: removal_identity.is_some(),
                removal_identity,
            });
        }
        jobs.listed = catalog.iter().map(|row| row.version.clone()).collect();
        Ok(catalog)
    }

    fn install(&self, version: &str) -> Result<Progress> {
        let mut jobs = lock(&self.packages.jobs)?;
        self.check_root()?;
        if !jobs.listed.contains(version) || !releases::valid(version) {
            return Err(Error::new("catalog", "Select a listed NTP Server release"));
        }
        let release = self.packages.entry(&mut jobs, version);
        if active(&release.transfer.snapshot()?) {
            return Err(Error::new(
                "busy",
                "This NTP Server version is being installed",
            ));
        }
        discard_empty(&self.owner, version)?;
        if release.inspect_release(&self.owner, version)?.is_some() {
            return Ok(Progress {
                state: TransferState::Installed,
                version: version.to_owned(),
                percent: Some(100.0),
                ..Default::default()
            });
        }
        let progress = release.install(&self.owner, version)?;
        jobs.last = Some(release);
        Ok(present(progress))
    }

    fn progress(&self) -> Result<Progress> {
        lock(&self.packages.jobs)?.last.as_ref().map_or_else(
            || Ok(Progress::default()),
            |r| r.transfer.snapshot().map(present),
        )
    }

    fn cancel(&self) -> Result<Progress> {
        let jobs = lock(&self.packages.jobs)?;
        let mut target = None;
        for job in jobs.entries.values() {
            if active(&job.transfer.snapshot()?) && target.replace(job).is_some() {
                return Err(Error::new(
                    "ambiguous",
                    "Choose a specific NTP Server download",
                ));
            }
        }
        target.or(jobs.last.as_ref()).map_or_else(
            || Ok(Progress::default()),
            |r| r.transfer.cancel().map(present),
        )
    }

    fn requires_delete_phrase(&self) -> bool {
        true
    }

    fn uninstall(&self, version: &str) -> Result<()> {
        self.uninstall_confirmed(version, None).map(drop)
    }

    fn uninstall_confirmed(&self, version: &str, identity: Option<&str>) -> Result<Option<String>> {
        self.check_root()?;
        let invalid = || Error::new("ownership", "Confirm the selected NTP Server installation");
        let identity = identity.ok_or_else(invalid)?;
        let release = lock(&self.packages.jobs)?
            .entries
            .get(version)
            .cloned()
            .ok_or_else(invalid)?;
        release.remove(
            &self.owner,
            &self.operation,
            version,
            Some(identity),
            |dir, verify| {
                self.check_root()?;
                let status = self.status()?;
                if (matches!(
                    status.state,
                    Phase::Starting | Phase::Running | Phase::Stopping
                ) || lock(&self.service)?.has_child())
                    && status.bin.as_ref().is_none_or(|bin| bin.starts_with(dir))
                {
                    if status.state != Phase::Running || status.bin.as_ref() != Some(&dir.join(BIN))
                    {
                        return Err(Error::new(
                            "running",
                            "Stop this NTP Server instance before removal",
                        ));
                    }
                    verify()?;
                    self.stop(ServiceAction::Stop)?;
                    if lock(&self.service)?.has_child() {
                        return Err(Error::new("running", "NTP Server is still running"));
                    }
                }
                Ok(())
            },
        )
    }
}

impl NtpModule {
    pub fn transfer_progress(&self) -> Result<Vec<Progress>> {
        let jobs = lock(&self.packages.jobs)?;
        let mut rows = Vec::new();
        for job in jobs.entries.values() {
            let progress = job.transfer.snapshot()?;
            if progress.state != TransferState::Idle {
                rows.push(present(progress));
            }
        }
        Ok(rows)
    }

    pub fn cancel_transfer(&self, version: &str) -> Result<Progress> {
        let jobs = lock(&self.packages.jobs)?;
        let job = jobs
            .entries
            .get(version)
            .ok_or_else(|| Error::new("version", "Unknown NTP Server transfer"))?;
        job.transfer.cancel().map(present)
    }
}

#[cfg(test)]
pub(super) fn install_and_wait(module: &NtpModule, version: &str) -> Result<Progress> {
    let mut row = module.install(version)?;
    let deadline = Instant::now() + Duration::from_secs(250);
    while active(&row) {
        if Instant::now() >= deadline {
            module.cancel_transfer(version)?;
            return Err(Error::new("timeout", "NTP Server installation timed out"));
        }
        std::thread::sleep(Duration::from_millis(40));
        row = module.progress()?;
    }
    if row.version != version || row.state != TransferState::Installed {
        return Err(Error::new("install", format!("{row:?}")));
    }
    Ok(row)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::fixture;
    use flyenv_module_api::module::InstallationProvider;
    use std::os::unix::fs::symlink;

    #[test]
    #[ignore = "downloads and verifies the official macOS ZIP from GitHub"]
    fn official_catalog_install_cache_reinstall() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let module = NtpModule::new(temp.path())?;
        let rows = module.catalog()?;
        let selected = rows
            .first()
            .expect("No matching official NTP Server release");
        let version = &selected.version;
        assert!(!selected.installed);
        println!(
            "{} matching releases, selected {}",
            rows.len(),
            selected.url
        );
        let first = install_and_wait(&module, version)?;
        assert!(first.bytes > 0 && first.bytes <= Publisher::MAX_PACKAGE);
        assert_eq!(first.percent, Some(100.0));
        let zip = module
            .owner
            .path
            .join("cache")
            .join(format!("{BIN}-{version}.zip"));
        assert_eq!(zip.metadata()?.len(), first.bytes);
        let digest = first.sha256.expect("verified publisher SHA-256");
        println!(
            "NTP Server {version}, {} bytes, SHA-256 {digest}",
            first.bytes
        );
        let remove = |module: &NtpModule| -> Result<()> {
            let rows = module.catalog()?;
            let row = rows.iter().find(|row| row.version == *version).unwrap();
            assert_eq!(row.url, selected.url);
            assert!(row.installed && row.managed);
            let items = module.scan(&[])?;
            assert_eq!(items.len(), 1);
            assert_eq!(module.verified_version(&items[0].bin)?, *version);
            assert!(
                module
                    .uninstall_confirmed(version, row.removal_identity.as_deref())?
                    .is_none()
            );
            assert!(!items[0].bin.exists());
            assert!(module.scan(&[])?.is_empty());
            assert!(
                module
                    .catalog()?
                    .iter()
                    .any(|r| r.version == *version && !r.installed)
            );
            Ok(())
        };
        remove(&module)?;
        drop(module);
        let reopened = NtpModule::new(temp.path())?;
        assert!(
            reopened
                .catalog()?
                .iter()
                .any(|r| r.version == *version && !r.installed)
        );
        let second = install_and_wait(&reopened, version)?;
        assert_eq!(
            second.bytes, 0,
            "reinstall should rehash the ZIP without downloading it"
        );
        assert_eq!(second.sha256.as_deref(), Some(digest.as_str()));
        remove(&reopened)?;
        println!("ZIP cache hit after reopening, removal and catalog refresh verified");
        Ok(())
    }

    fn setup() -> (tempfile::TempDir, NtpModule) {
        let temp = tempfile::tempdir().unwrap();
        let module = NtpModule::new(temp.path()).unwrap();
        let cache = module
            .owner
            .create_subdirectory(Path::new("cache"))
            .unwrap();
        flyenv_shared::preferences::write(
            &cache,
            &format!("{BIN}-github-tags.json"),
            ["v1.0.1", "1.0.0"],
        )
        .unwrap();
        (temp, module)
    }

    #[test]
    fn cached_catalog_rechecks_receipts_and_removal_requires_the_presented_identity() {
        let (_temp, module) = setup();
        assert!(module.install("../1.0.1").is_err());
        let rows = module.catalog().unwrap();
        assert!(rows[0].url.contains("/v1.0.1/"));
        assert!(rows[1].url.contains("/1.0.0/"));
        assert!(!rows[0].installed);
        let bin = fixture(&module.owner, "1.0.1", b"fixture");
        let rows = module.catalog().unwrap();
        let identity = rows[0].removal_identity.as_deref().unwrap();
        assert!(rows[0].installed && rows[0].managed);
        assert_eq!(
            module.install("1.0.1").unwrap().state,
            TransferState::Installed
        );
        assert!(module.uninstall("1.0.1").is_err());
        assert!(module.uninstall_confirmed("1.0.1", Some("wrong")).is_err());
        let custom = bin.with_file_name("user.txt");
        fs::write(&custom, b"keep").unwrap();
        assert!(module.uninstall_confirmed("1.0.1", Some(identity)).is_err());
        assert_eq!(fs::read(&custom).unwrap(), b"keep");
        fs::remove_file(custom).unwrap();
        module.uninstall_confirmed("1.0.1", Some(identity)).unwrap();
        assert!(!bin.exists());
        assert_eq!(module.installation_revision(), 1);
        assert!(!module.catalog().unwrap()[0].installed);
    }

    #[test]
    fn only_empty_real_directories_can_be_discarded() {
        let (temp, module) = setup();
        let root = module
            .owner
            .create_subdirectory(Path::new(Publisher::DIRECTORY))
            .unwrap();
        let path = root.join("1.0.1");
        fs::create_dir(&path).unwrap();
        discard_empty(&module.owner, "1.0.1").unwrap();
        assert!(!path.exists());
        let external = temp.path().join("other");
        fs::create_dir(&external).unwrap();
        symlink(&external, &path).unwrap();
        assert!(discard_empty(&module.owner, "1.0.1").is_err());
        assert!(external.exists() && path.is_symlink());
    }

    #[test]
    fn progress_finishes_only_after_publication() {
        let mut row = Progress {
            state: TransferState::Verifying,
            percent: Some(100.0),
            ..Default::default()
        };
        assert_eq!(present(row.clone()).percent, Some(99.0));
        row.state = TransferState::Installed;
        row.percent = None;
        assert_eq!(present(row).percent, Some(100.0));
    }

    #[test]
    fn independent_transfers_duplicate_rejection_targeted_cancel_and_shutdown() {
        let (_temp, module) = setup();
        module.catalog().unwrap();
        {
            let jobs = lock(&module.packages.jobs).unwrap();
            for (version, job) in &jobs.entries {
                job.transfer
                    .start(version, &module.owner.path.join(version), |ctx| {
                        ctx.installing()?;
                        let deadline = Instant::now() + Duration::from_secs(5);
                        while Instant::now() < deadline {
                            ctx.ensure_active()?;
                            std::thread::sleep(Duration::from_millis(2));
                        }
                        Err(Error::new("timeout", "missing cancellation"))
                    })
                    .unwrap();
            }
        }
        assert_eq!(module.install("1.0.1").unwrap_err().code, "busy");
        assert_eq!(module.cancel().unwrap_err().code, "ambiguous");
        assert_eq!(module.cancel_transfer("1.0.0").unwrap().version, "1.0.0");
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let rows = module.transfer_progress().unwrap();
            if rows[0].state == TransferState::Cancelled
                && rows[1].state == TransferState::Installing
            {
                assert!(active(&rows[1]));
                break;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(5));
        }
        module.packages.shutdown().unwrap();
        let rows = module.transfer_progress().unwrap();
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|row| row.state == TransferState::Cancelled));
    }
}
