//! Row ownership is opt-in. One catalog and revision counter belong to the
//! module, while independent releases can be staged, cancelled and retried.
use super::{
    Arc, BTreeMap, Error, InstallContext, ManagedDirectory, Mutex, Packages, Path, Progress,
    Publisher, ReleaseInfo, Result, Transfer, lock,
};
use flyenv_module_api::module::ModuleOperation;
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Rows {
    jobs: BTreeMap<String, Arc<Transfer>>,
    last: Option<Arc<Transfer>>,
}

impl<P: Publisher> Packages<P> {
    pub fn per_version() -> Self {
        Self {
            rows: Some(Mutex::default()),
            ..Self::default()
        }
    }

    pub(super) fn start_transfer(
        &self,
        version: &str,
        destination: &Path,
        work: impl FnOnce(&InstallContext) -> Result<()> + Send + 'static,
    ) -> Result<Progress> {
        let Some(rows) = &self.rows else {
            return self.transfer.start(version, destination, work);
        };
        let mut rows = lock(rows)?;
        let job = rows.jobs.entry(version.into()).or_default().clone();
        let result = job.start(version, destination, work)?;
        rows.last = Some(job);
        Ok(result)
    }

    // Removal already holds the catalog and lifecycle locks. Reserve the
    // same slot that a previously admitted install will see when it starts.
    pub(super) fn for_removal(&self, version: &str) -> Result<Arc<Transfer>> {
        let Some(rows) = &self.rows else {
            return Ok(self.transfer.clone());
        };
        Ok(lock(rows)?.jobs.entry(version.into()).or_default().clone())
    }

    // Old clients poll or cancel their latest accepted request. MCP follows
    // its chosen release even if a second row is started in the meantime.
    pub fn transfer_for(&self, version: Option<&str>) -> Result<Arc<Transfer>> {
        let Some(rows) = &self.rows else {
            return Ok(self.transfer.clone());
        };
        let rows = lock(rows)?;
        if let Some(version) = version {
            return rows
                .jobs
                .get(version)
                .cloned()
                .ok_or_else(|| Error::new("download", "No transfer for this release"));
        }
        Ok(rows.last.as_ref().unwrap_or(&self.transfer).clone())
    }

    // A completed installation scan can follow an MCP install or an external
    // move. Reconcile only already admitted releases, without a feed request,
    // directory creation, or accepting new URLs from the client.
    fn local_releases(&self, owner: &ManagedDirectory) -> Result<Vec<ReleaseInfo>> {
        let mut catalog = lock(&self.catalog)?;
        let versions = catalog
            .iter()
            .map(|(v, row)| (v.clone(), row.url.clone()))
            .collect();
        Self::inspect_catalog(owner, &mut catalog, versions)
    }

    pub fn transfer_operations<'a>(
        &'a self,
        owner: &'a ManagedDirectory,
    ) -> [ModuleOperation<'a>; 3] {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Empty {}
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Release {
            version: String,
        }
        [
            ModuleOperation::new("localReleases", move |_: Empty| self.local_releases(owner)),
            ModuleOperation::new("transfers", |_: Empty| {
                let Some(rows) = &self.rows else {
                    return Ok(vec![self.transfer.snapshot()?]);
                };
                lock(rows)?
                    .jobs
                    .values()
                    .map(|job| job.snapshot())
                    .filter(|result| !matches!(result, Ok(p) if p.version.is_empty()))
                    .collect::<Result<Vec<_>>>()
            }),
            ModuleOperation::new("cancelTransfer", |request: Release| {
                self.transfer_for(Some(&request.version))?.cancel()
            }),
        ]
    }

    pub fn shutdown_transfers(&self, budget: Duration) -> Result<()> {
        let Some(rows) = &self.rows else {
            return self.transfer.shutdown(budget);
        };
        let rows = lock(rows)?;
        let start = Instant::now();
        let mut result = Ok(());
        // Signal every worker before waiting. A slow first worker must not
        // allow another row to publish just because it was later in the map.
        for job in rows.jobs.values() {
            result = result.and(job.cancel().map(drop));
        }
        for job in rows.jobs.values() {
            result = result.and(job.shutdown(budget.saturating_sub(start.elapsed())));
        }
        result
    }
}
