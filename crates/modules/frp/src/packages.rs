//! Each version owns a transfer and receipt snapshot. The host revokes plugin
//! admission before calling shutdown, so no page needs to retain a worker.
use super::{
    FrpModule,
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
use flyenv_shared::{Error, Result, lock};
use std::{
    collections::BTreeMap,
    path::Path,
    sync::{Arc, Mutex, atomic::AtomicU64},
    time::{Duration, Instant},
};

type Package<const CLIENT: bool> = Arc<Release<Publisher<CLIENT>>>;

#[derive(Default)]
struct Jobs<const CLIENT: bool> {
    entries: BTreeMap<String, Package<CLIENT>>,
    last: Option<Package<CLIENT>>,
}

#[derive(Default)]
pub(super) struct Packages<const CLIENT: bool> {
    pub(super) revision: Arc<AtomicU64>,
    jobs: Mutex<Jobs<CLIENT>>,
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

impl<const CLIENT: bool> Packages<CLIENT> {
    fn entry(&self, jobs: &mut Jobs<CLIENT>, version: &str) -> Package<CLIENT> {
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

impl<const CLIENT: bool> FrpModule<CLIENT> {
    pub(super) fn refresh_catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.list_releases(true)
    }

    fn list_releases(&self, refresh: bool) -> Result<Vec<ReleaseInfo>> {
        self.check_root()?;
        let cache = self.owner.create_subdirectory(Path::new("cache"))?;
        let rows = releases::catalog_checked(&cache, refresh, || self.check_root())?;
        let mut jobs = lock(&self.packages.jobs)?;
        self.check_root()?;
        let mut catalog = Vec::with_capacity(rows.len());
        for row in rows {
            let release = self.packages.entry(&mut jobs, &row);
            let removal_identity = match release.inspect_installation(&self.owner, &row) {
                Ok(identity) => identity,
                Err(error) if matches!(error.code, "missing" | "ownership") => None,
                Err(error) => return Err(error),
            };
            let external = removal_identity.is_none() && self.external_installed(&row);
            catalog.push(ReleaseInfo {
                url: Publisher::<CLIENT>::url(&row),
                version: row,
                installed: removal_identity.is_some() || external,
                managed: removal_identity.is_some(),
                removal_identity,
            });
        }

        Ok(catalog)
    }
}

impl<const CLIENT: bool> VersionProvider for FrpModule<CLIENT> {
    fn catalog(&self) -> Result<Vec<ReleaseInfo>> {
        self.list_releases(false)
    }

    fn install(&self, version: &str) -> Result<Progress> {
        let mut jobs = lock(&self.packages.jobs)?;
        self.check_root()?;
        if !releases::version(version) {
            return Err(Error::new("catalog", "Select a listed FRP release"));
        }
        let release = self.packages.entry(&mut jobs, version);
        if active(&release.transfer.snapshot()?) {
            return Err(Error::new("busy", "This FRP version is being installed"));
        }
        if self.external_installed(version) {
            return Ok(Progress {
                state: TransferState::Installed,
                version: version.to_owned(),
                percent: Some(100.0),
                ..Default::default()
            });
        }
        if !releases::stable(version) {
            return Err(Error::new("version", "FRP releases start at 0.52.0"));
        }
        // Even an empty directory might belong to someone else. Require an
        // intact receipt for any pre-existing destination.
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
                return Err(Error::new("ambiguous", "Choose a specific FRP download"));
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
        let invalid = || Error::new("ownership", "Confirm the selected FRP installation");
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
                    if status.state != Phase::Running
                        || status.bin.as_ref() != Some(&dir.join(Publisher::<CLIENT>::BIN))
                    {
                        return Err(Error::new(
                            "running",
                            "Stop this FRP instance before removal",
                        ));
                    }
                    verify()?;
                    self.stop(ServiceAction::Stop)?;
                    if lock(&self.service)?.has_child() {
                        return Err(Error::new("running", "FRP is still running"));
                    }
                }
                Ok(())
            },
        )
    }
}

impl<const CLIENT: bool> FrpModule<CLIENT> {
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
            .ok_or_else(|| Error::new("version", "Unknown FRP transfer"))?;
        job.transfer.cancel().map(present)
    }
}

#[cfg(test)]
pub(super) fn install_and_wait<const CLIENT: bool>(
    module: &FrpModule<CLIENT>,
    version: &str,
) -> Result<Progress> {
    let mut row = module.install(version)?;
    let deadline = Instant::now() + Duration::from_secs(680);
    while active(&row) {
        if Instant::now() >= deadline {
            module.cancel_transfer(version)?;
            return Err(Error::new("timeout", "FRP installation timed out"));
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
