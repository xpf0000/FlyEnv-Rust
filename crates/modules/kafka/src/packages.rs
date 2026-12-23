//! Each version owns a transfer and receipt snapshot. The host revokes plugin
//! admission before calling shutdown, so no page needs to retain a worker.
use super::{
    KafkaModule,
    releases::{self, Publisher},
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

pub(super) use super::releases::{BIN, valid};

pub(super) fn owned_bin(owner: &ManagedDirectory, bin: &Path) -> bool {
    managed_version(owner, bin).is_ok()
}

/// Validate the exact managed path with a separate inspector, so a service
/// operation never waits on the removal worker's catalog lock.
pub(super) fn managed_version(owner: &ManagedDirectory, bin: &Path) -> Result<String> {
    let invalid = || Error::new("ownership", "Select an installed Kafka release");
    let version = bin
        .ancestors()
        .nth(2)
        .and_then(Path::file_name)
        .and_then(|s| s.to_str())
        .filter(|s| valid(s))
        .ok_or_else(invalid)?;
    let root = owner.path.join(Publisher::DIRECTORY).join(version);
    if bin.as_os_str() != root.join(BIN).as_os_str()
        || Release::<Publisher>::default()
            .inspect_release(owner, version)?
            .is_none()
    {
        return Err(invalid());
    }
    Ok(version.to_owned())
}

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
// after extraction and atomic publication succeeded.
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

impl VersionProvider for KafkaModule {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.check_root()?;
        let cache = self.owner.create_subdirectory(Path::new("cache"))?;
        let rows = releases::catalog_checked(&cache, || self.check_root())?;
        let mut jobs = lock(&self.packages.jobs)?;
        self.check_root()?;
        let mut catalog = Vec::with_capacity(rows.len());
        for row in rows {
            let release = self.packages.entry(&mut jobs, &row.version);
            let removal_identity = match release.inspect_installation(&self.owner, &row.version) {
                Ok(identity) => identity,
                Err(error) if matches!(error.code, "missing" | "ownership") => None,
                Err(error) => return Err(error),
            };
            let external = removal_identity.is_none() && self.external_installed(&row.version);
            catalog.push(ReleaseInfo {
                url: row.url(),
                version: row.version,
                installed: removal_identity.is_some() || external,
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
        if !jobs.listed.contains(version) || !valid(version) {
            return Err(Error::new("catalog", "Select a listed Kafka release"));
        }
        let release = self.packages.entry(&mut jobs, version);
        if active(&release.transfer.snapshot()?) {
            return Err(Error::new("busy", "This Kafka version is being installed"));
        }
        discard_empty(&self.owner, version)?;
        if release
            .inspect_installation(&self.owner, version)?
            .is_some()
            || self.external_installed(version)
        {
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
                return Err(Error::new("ambiguous", "Choose a specific Kafka download"));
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
        let invalid = || Error::new("ownership", "Confirm the selected Kafka installation");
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
                            "Stop this Kafka instance before removal",
                        ));
                    }
                    verify()?;
                    self.stop(ServiceAction::Stop)?;
                    if lock(&self.service)?.has_child() {
                        return Err(Error::new("running", "Kafka is still running"));
                    }
                }
                Ok(())
            },
        )
    }
}

impl KafkaModule {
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
            .ok_or_else(|| Error::new("version", "Unknown Kafka transfer"))?;
        job.transfer.cancel().map(present)
    }
}

#[cfg(test)]
pub(super) fn install_and_wait(module: &KafkaModule, version: &str) -> Result<Progress> {
    let mut row = module.install(version)?;
    let deadline = Instant::now() + Duration::from_secs(680);
    while active(&row) {
        if Instant::now() >= deadline {
            module.cancel_transfer(version)?;
            return Err(Error::new("timeout", "Kafka installation timed out"));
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
mod tests;

impl KafkaModule {
    pub(super) fn check_distribution(&self, bin: &Path) -> Result<()> {
        self.verified_version(bin)?;
        if bin.starts_with(self.owner.path.join(Publisher::DIRECTORY)) {
            verify_tree(bin)?;
        } else {
            let run = bin.with_file_name("kafka-run-class.sh");
            if run.is_symlink() {
                return Err(Error::new("ownership", run.display()));
            }
        }
        Ok(())
    }
}

// Fast discovery relies on the launcher receipt. Check the full distribution
// just before running a bundled script, without rehashing files on every poll.
pub(super) fn verify_tree(bin: &Path) -> Result<()> {
    use flyenv_core::{download::managed_zip::RECEIPT, files};
    let root = bin
        .ancestors()
        .nth(2)
        .ok_or_else(|| Error::new("ownership", bin.display()))?;
    let receipt = files::checked_private_file(&root.join(RECEIPT), root)?;
    let value: serde_json::Value = serde_json::from_str(&files::import_config(&receipt)?)
        .map_err(|e| Error::new("ownership", e))?;
    Publisher::check_resources(root, value["resources"].as_str())
}
