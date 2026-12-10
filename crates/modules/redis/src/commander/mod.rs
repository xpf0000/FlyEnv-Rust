//! One companion belongs to the running Redis service, independently of its UI and browser.
mod health;
mod package;
mod runtime;
mod secrets;

use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use serde::Serialize;
use std::{
    io,
    path::PathBuf,
    sync::{Arc, Condvar, Mutex, OnceLock},
};

pub(super) struct Connection {
    pub pid: u32,
    pub port: u16,
    pub idle_timeout: u32,
    pub private: Option<super::auth::Readiness>,
    pub password: Option<super::auth::Password>,
}

pub struct NodeBinding {
    pub bin: PathBuf,
    pub confirm: Box<dyn Fn() -> Result<()> + Send + Sync>,
}
pub type NodeSelection = Arc<dyn Fn() -> Result<NodeBinding> + Send + Sync>;
#[derive(Serialize, Clone, Copy, Default)]
#[serde(rename_all = "camelCase")]
enum Phase {
    #[default]
    Stopped,
    Resolving,
    Installing,
    Starting,
    Running,
    Stopping,
    Failed,
}
#[derive(Serialize, Clone, Default)]
pub struct Status {
    phase: Phase,
    pid: Option<u32>,
    port: Option<u16>,
    error: Option<String>,
}
#[derive(Serialize)]
pub struct Opened {
    pub url: String,
}
#[derive(Default)]
struct Intent {
    generation: u64,
    stopping: usize,
    opening: Option<Arc<OnceLock<Result<()>>>>,
}
pub(super) struct Commander {
    base: PathBuf,
    pub node: Option<NodeSelection>,
    owner: OnceLock<ManagedDirectory>,
    operation: Mutex<()>,
    state: Mutex<Status>,
    live: Mutex<Option<runtime::Session>>,
    intent: Mutex<Intent>,
    changed: Condvar,
}

impl Commander {
    pub fn new(base: PathBuf) -> Self {
        Self {
            base,
            node: None,
            owner: Default::default(),
            operation: Default::default(),
            state: Default::default(),
            live: Default::default(),
            intent: Default::default(),
            changed: Default::default(),
        }
    }
    fn root(&self) -> Result<&ManagedDirectory> {
        if let Some(owner) = self.owner.get() {
            return Ok(owner);
        }
        let owner = ManagedDirectory::open(&self.base, "redis-commander")?;
        owner.mark_initialized()?;
        let _ = self.owner.set(owner);
        self.owner
            .get()
            .ok_or_else(|| Error::new("internal", "Companion storage unavailable"))
    }
    fn check(&self, generation: u64) -> Result<()> {
        flyenv_platform::command::check_active()?;
        if lock(&self.intent)?.generation != generation {
            return Err(Error::new("superseded", "Redis Commander open was stopped"));
        }
        Ok(())
    }
    fn phase(&self, phase: Phase) -> Result<()> {
        *lock(&self.state)? = Status {
            phase,
            ..Default::default()
        };
        Ok(())
    }
    fn failed(&self, error: &Error) -> Result<()> {
        let mut state = lock(&self.state)?;
        state.phase = Phase::Failed;
        state.error = Some(error.message.clone());
        Ok(())
    }
    pub fn status(&self) -> Result<Status> {
        if let Ok(mut live) = self.live.try_lock()
            && let Some(session) = live.as_mut()
            && session.process.try_wait()?.is_some()
        {
            if let Some(owner) = self.owner.get() {
                runtime::retire_markers(&owner.path, session.pid)?;
            }
            live.take();
            self.failed(&Error::new("commanderExited", "Redis Commander exited"))?;
        }
        Ok(lock(&self.state)?.clone())
    }
    pub fn open(&self, target: impl Fn() -> Result<Arc<Connection>>) -> Result<Opened> {
        let mut intent = lock(&self.intent)?;
        while intent.stopping > 0 {
            intent = self
                .changed
                .wait(intent)
                .map_err(|_| Error::new("internal", "Companion lock poisoned"))?;
        }
        let generation = intent.generation;
        if let Some(flight) = intent.opening.clone() {
            while flight.get().is_none() && intent.generation == generation {
                intent = self
                    .changed
                    .wait(intent)
                    .map_err(|_| Error::new("internal", "Companion lock poisoned"))?;
            }
            drop(intent);
            self.check(generation)?;
            flight
                .get()
                .ok_or_else(|| Error::new("superseded", "Redis Commander request expired"))?
                .clone()?;
            let live = lock(&self.live)?;
            let running = live
                .as_ref()
                .ok_or_else(|| Error::new("superseded", "Redis Commander has stopped"))?;
            self.check(generation)?;
            if !Arc::ptr_eq(&running.redis, &target()?) {
                return Err(Error::new("superseded", "Running Redis changed"));
            }
            return self.opened(running);
        }
        let flight = Arc::new(OnceLock::new());
        intent.opening = Some(flight.clone());
        drop(intent);
        let result = (|| {
            let _op = lock(&self.operation)?;
            self.check(generation)?;
            self.phase(Phase::Resolving)?;
            self.open_current(generation, &target)
        })();
        if let Err(error) = &result {
            self.failed(error)?;
        }
        let mut intent = lock(&self.intent)?;
        let _ = flight.set(result.as_ref().map(|_| ()).map_err(Clone::clone));
        intent.opening = None;
        self.changed.notify_all();
        result
    }
    fn open_current(
        &self,
        generation: u64,
        target: &impl Fn() -> Result<Arc<Connection>>,
    ) -> Result<Opened> {
        let connection = target()?;
        let node = self.node.as_ref().ok_or_else(|| {
            Error::new("nodeSelection", "Node.js selection provider unavailable")
        })?()?;
        let check = || {
            self.check(generation)?;
            if !Arc::ptr_eq(&connection, &target()?) {
                return Err(Error::new("superseded", "Running Redis changed"));
            }
            Ok(())
        };
        check()?;
        let owner = self.root()?;
        let mut live = lock(&self.live)?;
        if let Some(session) = live.as_mut() {
            if Arc::ptr_eq(&session.redis, &connection)
                && secrets::Credentials::read(&owner.path)?.as_ref() == Some(&session.credentials)
                && session.node.bin == node.bin
                && session.process.try_wait()?.is_none()
                && let Some(pid) = session.pid
                && session.owns_pid(pid)
                && health::authenticated(pid, session.http_port, &session.credentials).is_ok()
            {
                check()?;
                (node.confirm)()?;
                return self.opened(session);
            }
            session.stop()?;
            runtime::retire_markers(&owner.path, session.pid)?;
            live.take();
        }
        drop(live);
        runtime::retire_markers(&owner.path, None)?;
        let entry = if let Some(path) = package::entry(&owner.path)? {
            path
        } else {
            self.phase(Phase::Installing)?;
            package::install(owner, &node.bin, || {
                check().map_err(|_| {
                    io::Error::new(
                        io::ErrorKind::Interrupted,
                        "Redis Commander install interrupted",
                    )
                })
            })?
        };
        check()?;
        (node.confirm)()?;
        self.phase(Phase::Starting)?;
        let mut live = lock(&self.live)?;
        let session = live.insert(runtime::launch(owner, node, &entry, &connection)?);
        if let Err(err) = session
            .ready(&owner.path, check)
            .and_then(|_| (session.node.confirm)())
        {
            session.stop()?;
            runtime::retire_markers(&owner.path, session.pid)?;
            live.take();
            return Err(err);
        }
        self.opened(session)
    }
    fn opened(&self, session: &runtime::Session) -> Result<Opened> {
        (session.node.confirm)()?;
        let url = session.credentials.url(session.http_port)?;
        *lock(&self.state)? = Status {
            phase: Phase::Running,
            pid: session.pid,
            port: Some(session.http_port),
            error: None,
        };
        Ok(Opened { url })
    }
    pub fn stop(&self) -> Result<Status> {
        {
            let mut intent = lock(&self.intent)?;
            intent.generation = intent.generation.wrapping_add(1);
            intent.stopping += 1;
            self.changed.notify_all();
        }
        self.phase(Phase::Stopping)?;
        let result = (|| {
            let _op = lock(&self.operation)?;
            let mut live = lock(&self.live)?;
            if let Some(session) = live.as_mut() {
                session.stop()?;
                runtime::retire_markers(&self.root()?.path, session.pid)?;
                live.take();
            }
            self.phase(Phase::Stopped)?;
            Ok(Status::default())
        })();
        if let Err(err) = &result {
            self.failed(err)?;
        }
        lock(&self.intent)?.stopping -= 1;
        self.changed.notify_all();
        result
    }
    pub fn log(&self, kind: &str) -> Option<(PathBuf, PathBuf)> {
        let name = runtime::log_name(kind)?;
        let root = self.base.join("redis-commander");
        Some((root.join("log").join(name), root))
    }
}
