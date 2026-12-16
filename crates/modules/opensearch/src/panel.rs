//! OpenSearch owns the Dashboards process across page and request lifetimes.
//! A successful prepare publishes only a generation. Only open may start Node.
mod brew;
mod config;
mod coordination;
mod http;
mod process;
#[cfg(test)]
mod tests;

use flyenv_shared::{Error, Result, lock};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Backend {
    pub bin: PathBuf,
    pub pid: u32,
    pub version: String,
    pub config: PathBuf,
}
impl Backend {
    fn install(&self) -> Result<&Path> {
        let parent = self.bin.parent().ok_or_else(invalid)?;
        if parent.ends_with("bin") || parent.ends_with("sbin") {
            parent.parent().ok_or_else(invalid)
        } else {
            Ok(parent)
        }
    }

    fn key(&self) -> Result<String> {
        let parts: Vec<_> = self.version.split('.').collect();
        if self.pid < 2
            || !self.bin.is_absolute()
            || !self.config.is_absolute()
            || parts.len() != 3
            || parts
                .iter()
                .any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err(Error::new(
                "dashboardsVersionInvalid",
                "Expected a running OpenSearch installation and a verified x.y.z version",
            ));
        }
        let install = self.install()?;
        let mut hash = Sha256::new();
        hash.update(&self.version);
        for part in [install, &self.bin] {
            hash.update([0]);
            hash.update(part.as_os_str().as_encoded_bytes());
        }
        Ok(format!("{:x}", hash.finalize())[..20].to_string())
    }
}

fn invalid() -> Error {
    Error::new(
        "dashboardsInstanceInvalid",
        "Dashboards instance identity could not be verified",
    )
}
fn cancelled() -> Error {
    Error::new("dashboardsOpenCancelled", "Dashboards operation cancelled")
}

type Flight = Arc<OnceLock<Result<String>>>;

#[derive(Default)]
struct State {
    epoch: u64,
    pending_stops: usize,
    root: Option<PathBuf>,
    flights: BTreeMap<(Backend, Option<String>), Flight>,
    stage: &'static str,
}

#[derive(Default)]
pub(super) struct Panel {
    state: Mutex<State>,
    // Held only for lifecycle operations. Stop can still invalidate work via state.
    running: Mutex<Option<process::Running>>,
}

struct Task<'a> {
    owner: &'a Panel,
    check: &'a dyn Fn() -> Result<()>,
    epoch: u64,
    until: Instant,
    dir: PathBuf,
    generation: String,
}
impl Task<'_> {
    fn active(&self) -> Result<()> {
        flyenv_platform::command::check_active()?;
        self.owner.current(self.epoch)?;
        if Instant::now() >= self.until {
            return Err(Error::new("dashboardsReadyTimeout", "Dashboards timed out"));
        }
        if coordination::read(&self.dir)? != self.generation {
            return Err(cancelled());
        }
        (self.check)()
    }
    fn stage(&self, value: &'static str) -> Result<()> {
        self.active()?;
        lock(&self.owner.state)?.stage = value;
        Ok(())
    }
    fn wait(&self, duration: Duration) -> Result<()> {
        let end = Instant::now() + duration;
        while Instant::now() < end {
            self.active()?;
            thread::sleep(
                end.saturating_duration_since(Instant::now())
                    .min(Duration::from_millis(100)),
            );
        }
        self.active()
    }
    fn package(&self, backend: &Backend) -> Result<brew::Package> {
        let _file =
            coordination::acquire(&self.dir, &format!("software-{}", backend.version), || {
                self.active()
            })?;
        self.active()?;
        let package = brew::locate(self, &backend.version)?;
        self.active()?;
        Ok(package)
    }
}
impl Panel {
    pub(super) fn progress(&self) -> Result<String> {
        Ok(lock(&self.state)?.stage.to_string())
    }
    pub(super) fn prepare(
        &self,
        root: &Path,
        backend: &Backend,
        check: impl Fn() -> Result<()>,
    ) -> Result<String> {
        self.run(root, backend, None, &check)
    }
    pub(super) fn open(
        &self,
        root: &Path,
        backend: &Backend,
        generation: &str,
        check: impl Fn() -> Result<()>,
    ) -> Result<String> {
        self.run(root, backend, Some(generation), &check)
    }
    fn current(&self, epoch: u64) -> Result<()> {
        let state = lock(&self.state)?;
        if state.pending_stops > 0 || state.epoch != epoch {
            return Err(cancelled());
        }
        Ok(())
    }
    fn run(
        &self,
        root: &Path,
        backend: &Backend,
        generation: Option<&str>,
        check: &dyn Fn() -> Result<()>,
    ) -> Result<String> {
        backend.key()?;
        check()?;
        let key = (backend.clone(), generation.map(str::to_owned));
        let (epoch, flight) = {
            let mut state = lock(&self.state)?;
            if state.pending_stops > 0 {
                return Err(cancelled());
            }
            if state.root.get_or_insert_with(|| root.into()) != root {
                return Err(invalid());
            }
            (
                state.epoch,
                state.flights.entry(key.clone()).or_default().clone(),
            )
        };
        let result = flight
            .get_or_init(|| {
                let mut running = lock(&self.running)?;
                self.current(epoch)?;
                let result = self.perform(root, backend, generation, check, epoch, &mut running);
                lock(&self.state)?.stage = "";
                result
            })
            .clone();
        let mut state = lock(&self.state)?;
        if state
            .flights
            .get(&key)
            .is_some_and(|other| Arc::ptr_eq(other, &flight))
        {
            state.flights.remove(&key);
        }
        drop(state);
        self.current(epoch)?;
        check()?;
        result
    }
    fn perform(
        &self,
        root: &Path,
        backend: &Backend,
        generation: Option<&str>,
        check: &dyn Fn() -> Result<()>,
        epoch: u64,
        running: &mut Option<process::Running>,
    ) -> Result<String> {
        let base = coordination::directory(root, "opensearch-dashboards")?;
        let dir = coordination::directory(&base, ".coordination")?;
        let task = Task {
            owner: self,
            check,
            epoch,
            until: Instant::now()
                + Duration::from_secs(if generation.is_some() { 300 } else { 900 }),
            generation: coordination::generation(&dir)?,
            dir,
        };
        if generation.is_some_and(|g| g != task.generation) {
            return Err(cancelled());
        }
        task.stage("backend")?;
        let _lifecycle = generation
            .map(|_| coordination::acquire(&task.dir, "lifecycle", || task.active()))
            .transpose()?;
        let backend_port = http::probe(&task, backend)?;
        if generation.is_none() {
            task.package(backend)?;
            return Ok(task.generation);
        }
        let instances = coordination::directory(&base, "instances")?;
        let instance = coordination::directory(&instances, &backend.key()?)?;
        if let Some(prior) = running.as_mut() {
            task.active()?;
            if prior.reusable(backend, &instance, backend_port)? {
                task.active()?;
                return Ok(prior.url());
            }
            task.active()?;
            process::retire(running)?;
        }
        let package = task.package(backend)?;
        task.stage("starting")?;
        let child = process::launch(&task, backend, &instance, backend_port, &package)?;
        *running = Some(child);
        let child = running.as_mut().ok_or_else(invalid)?;
        match child.ready(&task).and_then(|()| task.active()) {
            Ok(()) => Ok(child.url()),
            Err(error) => match process::retire(running) {
                Ok(()) => Err(error),
                Err(cleanup) => Err(Error::new(
                    error.code,
                    format!("{error}. Dashboards cleanup failed: {cleanup}"),
                )),
            },
        }
    }
    pub(super) fn stop(&self) -> Result<()> {
        let root = {
            let mut state = lock(&self.state)?;
            state.pending_stops += 1;
            state.epoch = state.epoch.wrapping_add(1);
            state.flights.clear();
            state.root.clone()
        };
        let result = (|| {
            let invalidation = root.as_deref().map(coordination::invalidate).transpose();
            let mut running = lock(&self.running)?;
            let cleanup = process::retire(&mut running);
            match (invalidation, cleanup) {
                (Err(first), Err(second)) => Err(Error::new(
                    "dashboardsStopPartial",
                    format!("{first}. {second}"),
                )),
                (Err(e), _) | (_, Err(e)) => Err(e),
                _ => Ok(()),
            }
        })();
        lock(&self.state)?.pending_stops -= 1;
        result
    }
}
