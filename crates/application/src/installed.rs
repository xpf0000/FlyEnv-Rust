//! One installed-list owner per registered module. Scans run outside the state lock.
use crate::registry::ModuleRegistry;
use flyenv_module_api::service::{Installation, InstallationIssue, InstallationScan};
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use std::{
    ffi::OsString,
    path::PathBuf,
    sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum QueryMode {
    Cached,
    Load,
    Refresh,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ListStatus {
    #[default]
    Unscanned,
    Ready,
    Stale,
    Failed,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ListTarget {
    pub module: String,
    pub dirs: Vec<PathBuf>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstalledQuery {
    pub targets: Vec<ListTarget>,
    pub mode: QueryMode,
}

#[derive(Clone, Default, Serialize)]
pub struct InstalledList {
    pub module: String,
    pub state: ListStatus,
    pub items: Arc<[Installation]>,
    pub issues: Arc<[InstallationIssue]>,
    pub error: Option<Error>,
}

#[derive(PartialEq, Eq)]
pub(crate) struct ScanInputs {
    dirs: Vec<PathBuf>,
    environment: Vec<Option<OsString>>,
    revision: u64,
    environment_generation: u64,
}
impl ScanInputs {
    pub fn new(
        dirs: &[PathBuf],
        revision: u64,
        environment_generation: u64,
        module_environment: &[&str],
    ) -> Self {
        Self {
            dirs: dirs.into(),
            environment: [
                "PATH",
                "HOME",
                "FLYENV_DATA_ROOT",
                "HOMEBREW_PREFIX",
                "HOMEBREW_CELLAR",
                "PORTABLE_EXECUTABLE_DIR",
                "XDG_CONFIG_HOME",
            ]
            .iter()
            .chain(module_environment)
            .map(std::env::var_os)
            .collect(),
            revision,
            environment_generation,
        }
    }
}

#[derive(Default)]
struct Flight {
    result: OnceLock<Result<InstalledList>>,
    cancel: flyenv_platform::command::Cancellation,
}

#[cfg(any(windows, target_os = "macos"))]
pub(crate) type Identities =
    Arc<std::collections::BTreeMap<PathBuf, flyenv_platform::version_cache::Fingerprint>>;

#[cfg(any(windows, target_os = "macos"))]
pub(crate) struct CommandSelection {
    pub item: Installation,
    scan: Identities,
}

#[cfg(any(windows, target_os = "macos"))]
impl CommandSelection {
    pub fn check_scan(&self, latest: Self) -> Result<()> {
        if !Arc::ptr_eq(&self.scan, &latest.scan) || self.item.bin != latest.item.bin {
            return Err(Error::new("selection", "Refresh the installation list"));
        }
        Ok(())
    }
}

#[derive(Default)]
struct State {
    executing: bool,
    inputs: Option<ScanInputs>,
    last: InstalledList,
    #[cfg(any(windows, target_os = "macos"))]
    identities: Identities,
    flight: Option<Arc<Flight>>,
}
impl State {
    fn invalidate(&mut self) {
        if let Some(flight) = self.flight.take() {
            flight.cancel.cancel();
        }
        if self.last.state != ListStatus::Unscanned {
            self.last.state = ListStatus::Stale;
            self.last.error = None;
        }
    }
}

#[derive(Default)]
pub(crate) struct ListCache {
    state: Mutex<State>,
    changed: Condvar,
}
impl ListCache {
    #[cfg(target_os = "macos")]
    pub(crate) fn snapshot(&self) -> Result<InstalledList> {
        Ok(lock(&self.state)?.last.clone())
    }
    #[cfg(target_os = "macos")]
    pub(crate) fn scan_identities(&self, list: &InstalledList) -> Result<Option<Identities>> {
        let current = lock(&self.state)?;
        Ok((current.last.state == ListStatus::Ready
            && Arc::ptr_eq(&current.last.items, &list.items))
        .then(|| Arc::clone(&current.identities)))
    }
    pub(crate) fn known_installations(&self) -> Result<Arc<[Installation]>> {
        Ok(Arc::clone(&lock(&self.state)?.last.items))
    }

    pub fn invalidate(&self) -> Result<()> {
        lock(&self.state)?.invalidate();
        self.changed.notify_all();
        Ok(())
    }

    #[cfg(any(windows, target_os = "macos"))]
    pub(crate) fn command_item(
        &self,
        bin: &std::path::Path,
        provider: &dyn flyenv_module_api::module::InstallationProvider,
    ) -> Result<CommandSelection> {
        use flyenv_platform::version_cache::Fingerprint;
        provider.check_command_target(bin)?;
        let revision = provider.installation_revision();
        let stale = || Error::new("selection", "Refresh the installation list");
        let state = lock(&self.state)?;
        if state.last.state != ListStatus::Ready
            || state.inputs.as_ref().is_none_or(|s| s.revision != revision)
        {
            return Err(stale());
        }
        let row = state
            .last
            .items
            .iter()
            .find(|row| row.bin == bin)
            .cloned()
            .ok_or_else(stale)?;
        let identities = Arc::clone(&state.identities);
        drop(state);
        let unchanged = |path: &std::path::Path| {
            identities.get(path).is_some_and(|expected| {
                Fingerprint::read(path).is_ok_and(|current| &current == expected)
            })
        };
        if row.install_dir.parent().is_none()
            || row.install_dir.canonicalize()? != row.install_dir
            || !row.bin.starts_with(&row.install_dir)
            || row.bin.canonicalize()? != row.bin
            || !unchanged(&row.bin)
            || provider
                .command_path(&row)
                .is_some_and(|command| command != row.bin && !unchanged(command))
        {
            return Err(stale());
        }
        Ok(CommandSelection {
            item: row,
            scan: identities,
        })
    }

    pub fn installation_directory(&self, bin: &std::path::Path) -> Result<PathBuf> {
        let state = lock(&self.state)?;
        let list = &state.last;
        if !matches!(list.state, ListStatus::Ready | ListStatus::Failed) {
            return Err(Error::new("selection", "Refresh the installation list"));
        }
        let directory = list
            .issues
            .iter()
            .find(|row| row.bin == bin)
            .map(|row| &row.install_dir)
            .or_else(|| {
                if list.state != ListStatus::Ready {
                    return None;
                }
                list.items
                    .iter()
                    .find(|row| row.bin == bin)
                    .map(|row| &row.install_dir)
            })
            .ok_or_else(|| Error::new("selection", "Choose a discovered installation"))?
            .clone();
        drop(state);
        if !bin.is_file()
            || bin.canonicalize()? != bin
            || !bin.starts_with(&directory)
            || !directory.is_dir()
            || directory.canonicalize()? != directory
        {
            return Err(Error::new(
                "selection",
                "Installation directory changed; refresh the list",
            ));
        }
        Ok(directory)
    }

    pub fn preferences_saved(&self, dirs: &[PathBuf]) -> Result<()> {
        let mut state = lock(&self.state)?;
        if state
            .inputs
            .as_ref()
            .is_some_and(|scope| scope.dirs != dirs)
        {
            state.invalidate();
            self.changed.notify_all();
        }
        Ok(())
    }

    pub fn query(
        &self,
        module: &str,
        mode: QueryMode,
        inputs: ScanInputs,
        scan: impl FnOnce() -> Result<InstallationScan>,
    ) -> Result<InstalledList> {
        let deadline = flyenv_platform::scan::deadline();
        let flight = {
            let mut state = lock(&self.state)?;
            if mode == QueryMode::Cached {
                let mut snapshot = state.last.clone();
                snapshot.module = module.into();
                if snapshot.state != ListStatus::Unscanned && state.inputs.as_ref() != Some(&inputs)
                {
                    snapshot.state = ListStatus::Stale;
                    snapshot.error = None;
                }
                return Ok(snapshot);
            }
            if state.inputs.as_ref() != Some(&inputs) {
                state.invalidate();
                state.inputs = Some(inputs);
            }
            state.last.module = module.into();
            if mode == QueryMode::Load && state.last.state == ListStatus::Ready {
                return Ok(state.last.clone());
            }
            if state.last.state == ListStatus::Ready {
                state.last.state = ListStatus::Stale;
            }
            if let Some(flight) = state.flight.as_ref().map(Arc::clone) {
                loop {
                    if let Some(result) = flight.result.get() {
                        return result.clone();
                    }
                    if !state
                        .flight
                        .as_ref()
                        .is_some_and(|active| Arc::ptr_eq(active, &flight))
                    {
                        return Err(Error::new(
                            "superseded",
                            "Installation query was superseded",
                        ));
                    }
                    state = self.wait(state, deadline)?;
                }
            }
            let flight = Arc::new(Flight::default());
            state.flight = Some(Arc::clone(&flight));
            self.changed.notify_all();
            flight
        };
        #[cfg(any(windows, target_os = "macos"))]
        let (result, identities) =
            flyenv_platform::version_cache::observe_scan(|| self.execute(&flight, deadline, scan));
        #[cfg(not(any(windows, target_os = "macos")))]
        let result = self.execute(&flight, deadline, scan);
        let mut state = lock(&self.state)?;
        let result = if state
            .flight
            .as_ref()
            .is_some_and(|f| Arc::ptr_eq(f, &flight))
        {
            state.flight = None;
            match result {
                Ok(rows) => {
                    state.last.error = rows.failure();
                    state.last.issues = rows.issues.into();
                    if state.last.error.is_some() {
                        state.last.state = ListStatus::Failed;
                    } else {
                        #[cfg(any(windows, target_os = "macos"))]
                        {
                            state.identities = Arc::new(identities);
                        }
                        state.last.items = rows.items.into();
                        state.last.state = ListStatus::Ready;
                    }
                }
                Err(error) => {
                    state.last.issues = Arc::default();
                    state.last.error = Some(error);
                    state.last.state = ListStatus::Failed;
                }
            }
            Ok(state.last.clone())
        } else {
            Err(Error::new(
                "superseded",
                "Installation query was superseded",
            ))
        };
        let _ = flight.result.set(result.clone());
        self.changed.notify_all();
        result
    }

    fn execute(
        &self,
        flight: &Arc<Flight>,
        deadline: Instant,
        scan: impl FnOnce() -> Result<InstallationScan>,
    ) -> Result<InstallationScan> {
        let mut state = lock(&self.state)?;
        loop {
            if !state
                .flight
                .as_ref()
                .is_some_and(|f| Arc::ptr_eq(f, flight))
            {
                return Err(Error::new(
                    "superseded",
                    "Installation query was superseded",
                ));
            }
            flyenv_platform::scan::check_deadline(deadline)?;
            if !state.executing {
                break;
            }
            state = self.wait(state, deadline)?;
        }
        state.executing = true;
        drop(state);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            flyenv_platform::scan::with_deadline(deadline, || {
                flyenv_platform::scan::with_list_cancellation(&flight.cancel, || {
                    let result = scan()?;
                    flyenv_platform::scan::check_deadline(deadline)?;
                    Ok(result)
                })
            })
        }))
        .unwrap_or_else(|_| Err(Error::new("internal", "Installation provider stopped")));
        lock(&self.state)?.executing = false;
        self.changed.notify_all();
        result
    }

    fn wait<'a>(
        &self,
        state: MutexGuard<'a, State>,
        deadline: Instant,
    ) -> Result<MutexGuard<'a, State>> {
        flyenv_platform::command::check_active()?;
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or_else(|| Error::new("timeout", "Installation query deadline exceeded"))?;
        self.changed
            .wait_timeout(state, remaining.min(Duration::from_millis(25)))
            .map(|(state, _)| state)
            .map_err(|_| Error::new("internal", "Installation list lock poisoned"))
    }
}

impl InstalledQuery {
    pub fn run(&self, registry: &ModuleRegistry) -> Result<Vec<InstalledList>> {
        self.run_with_plugins(registry, None)
    }
    pub(crate) fn run_with_plugins(
        &self,
        registry: &ModuleRegistry,
        plugins: Option<&crate::plugins::Catalog>,
    ) -> Result<Vec<InstalledList>> {
        if self.targets.len() > 64 {
            return Err(Error::new("argument", "At most 64 modules per query"));
        }
        let mut seen = std::collections::BTreeSet::new();
        if self
            .targets
            .iter()
            .any(|target| !seen.insert(&target.module))
        {
            return Err(Error::new(
                "argument",
                "Duplicate installation query target",
            ));
        }
        let deadline = flyenv_platform::scan::deadline();
        let batch = flyenv_shared::directory_batch::DirectoryBatch::default();
        let generation = registry.observe_environment();
        let query = |target: &ListTarget| {
            flyenv_platform::command::check_active()
                .map_err(Error::from)
                .and_then(|()| {
                    flyenv_platform::scan::with_deadline(deadline, || {
                        let scan = |selected: &ModuleRegistry| {
                            selected.installed(
                                &target.module,
                                &target.dirs,
                                self.mode,
                                &batch,
                                generation,
                            )
                        };
                        match plugins {
                            Some(plugins) => plugins.with_registry(registry, &target.module, scan),
                            None => scan(registry),
                        }
                    })
                })
                .unwrap_or_else(|error| InstalledList {
                    module: target.module.clone(),
                    state: ListStatus::Failed,
                    error: Some(error),
                    items: Arc::default(),
                    issues: Arc::default(),
                })
        };
        if self.targets.len() <= 1 || self.mode == QueryMode::Cached {
            return Ok(self.targets.iter().map(query).collect());
        }
        // Two workers match the platform scan allowance. Preserve request order.
        let (first, second) = self.targets.split_at(self.targets.len().div_ceil(2));
        std::thread::scope(|scope| {
            let cancellation = flyenv_platform::command::Cancellation::current();
            let worker = scope.spawn(move || {
                let work = || first.iter().map(query).collect::<Vec<_>>();
                match cancellation {
                    Some(token) => token.run(work),
                    None => work(),
                }
            });
            let tail = second.iter().map(query).collect::<Vec<_>>();
            let mut rows = worker
                .join()
                .map_err(|_| Error::new("internal", "Installation query worker stopped"))?;
            rows.extend(tail);
            Ok(rows)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn superseded_queued_provider_never_runs_and_followers_share_result() {
        let lists = ListCache::default();
        let (running, started) = mpsc::sync_channel(0);
        let (release, blocked) = mpsc::sync_channel(0);
        let inputs = |dir| ScanInputs::new(&[PathBuf::from(dir)], 0, 0, &[]);
        std::thread::scope(|scope| {
            let owner = &lists;
            let old = scope.spawn(move || {
                owner.query("fixture", QueryMode::Load, inputs("old"), || {
                    running.send(()).unwrap();
                    blocked.recv().unwrap();
                    Ok(InstallationScan::default())
                })
            });
            started.recv().unwrap();
            let token = flyenv_platform::command::Cancellation::default();
            let waiter_token = token.clone();
            let waiter = scope.spawn(move || {
                waiter_token.run(|| {
                    owner.query("fixture", QueryMode::Refresh, inputs("old"), || {
                        panic!("joined provider ran twice")
                    })
                })
            });
            let deadline = Instant::now() + Duration::from_secs(2);
            loop {
                if lists
                    .state
                    .lock()
                    .unwrap()
                    .flight
                    .as_ref()
                    .is_some_and(|f| Arc::strong_count(f) >= 3)
                {
                    break;
                }
                assert!(Instant::now() < deadline);
                std::thread::yield_now();
            }
            token.cancel();
            assert!(waiter.join().unwrap().is_err());
            let waited = |dir| {
                let deadline = Instant::now() + Duration::from_secs(2);
                let mut state = lists.state.lock().unwrap();
                while state.inputs.as_ref() != Some(&inputs(dir)) {
                    state = lists.wait(state, deadline).unwrap();
                }
            };
            let late = scope.spawn(|| {
                lists.query("fixture", QueryMode::Load, inputs("late"), || {
                    panic!("obsolete provider ran")
                })
            });
            waited("late");
            let latest = scope.spawn(|| {
                lists.query("fixture", QueryMode::Load, inputs("latest"), || {
                    Ok(InstallationScan::default())
                })
            });
            waited("latest");
            let joined = scope.spawn(|| {
                lists.query("fixture", QueryMode::Load, inputs("latest"), || {
                    panic!("duplicate provider ran")
                })
            });
            release.send(()).unwrap();
            assert_eq!(old.join().unwrap().err().unwrap().code, "superseded");
            assert_eq!(late.join().unwrap().err().unwrap().code, "superseded");
            assert_eq!(latest.join().unwrap().unwrap().state, ListStatus::Ready);
            assert_eq!(joined.join().unwrap().unwrap().state, ListStatus::Ready);
        });
    }
}
