mod package;
mod registration;
mod runtime;

use flyenv_platform::version_cache::Fingerprint;
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{
        Arc, Condvar, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};
pub struct PythonBinding {
    pub bin: PathBuf,
    pub confirm: Box<dyn Fn() -> Result<()> + Send + Sync>,
}
type Resolve = Arc<dyn Fn() -> Result<PythonBinding> + Send + Sync>;
pub fn compatible(version: &str) -> Option<(u32, u32)> {
    let mut v = version.trim().split('.');
    let major = v.next()?.parse::<u32>().ok()?;
    let minor = v.next()?.parse::<u32>().ok()?;
    let patch = v.next().unwrap_or("0").parse().ok()?;
    (major == 3 && (9..=13).contains(&minor) && v.next().is_none()).then_some((minor, patch))
}
#[derive(Serialize, Clone, Default)]
pub(crate) struct Status {
    phase: &'static str,
    pid: Option<u32>,
    port: Option<u16>,
    error: Option<String>,
}
#[derive(Serialize, Clone)]
pub(super) struct Opened {
    url: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Empty {}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Target {
    pub generation: u64,
    pub pid: u32,
    pub port: u16,
}
type Flight = Arc<OnceLock<Result<Opened>>>;
#[derive(Default)]
struct Intent {
    generation: u64,
    stopping: usize,
    flight: Option<Flight>,
}
pub(super) struct Panel {
    root: PathBuf,
    storage: Mutex<()>,
    pub resolver: Option<Resolve>,
    owner: OnceLock<ManagedDirectory>,
    pub available: AtomicBool,
    op: Mutex<()>,
    state: Mutex<Status>,
    intent: Mutex<Intent>,
    changes: Condvar,
    live: Mutex<Option<runtime::Session>>,
}
impl Panel {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            storage: Default::default(),
            resolver: None,
            owner: Default::default(),
            available: AtomicBool::new(false),
            op: Default::default(),
            state: Mutex::new(Status {
                phase: "stopped",
                ..Default::default()
            }),
            intent: Default::default(),
            changes: Default::default(),
            live: Default::default(),
        }
    }
    fn owner(&self) -> Result<&ManagedDirectory> {
        if let Some(o) = self.owner.get() {
            return Ok(o);
        }
        let _guard = lock(&self.storage)?;
        if let Some(o) = self.owner.get() {
            return Ok(o);
        }
        let existing = self.root.join("pgadmin4");
        if ["venv", "desktop-mode", "server-identity.json"]
            .iter()
            .any(|name| existing.join(name).exists())
        {
            return Err(Error::new(
                "ownership",
                "Legacy pgAdmin deployment preserved; use a separate managed application directory",
            ));
        }
        let o = ManagedDirectory::open(&self.root, "pgadmin4")?;
        fs::set_permissions(&o.path, fs::Permissions::from_mode(0o700))?;
        for dir in ["log", "tmp", "home"] {
            let path = o.create_subdirectory(Path::new(dir))?;
            fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
        }
        o.mark_initialized()?;
        let _ = self.owner.set(o);
        Ok(self
            .owner
            .get()
            .ok_or_else(|| Error::new("internal", "Missing pgAdmin owner"))?)
    }
    fn phase(&self, phase: &'static str, error: Option<String>) -> Result<()> {
        *lock(&self.state)? = Status {
            phase,
            error,
            ..Default::default()
        };
        Ok(())
    }
    pub fn status(&self) -> Result<Status> {
        let mut live = lock(&self.live)?;
        if let Some(s) = live.as_mut()
            && !s.alive()?
        {
            live.take();
            self.phase(
                "failed",
                Some("pgAdmin exited; reopen the desktop to restart it".into()),
            )?;
        }
        Ok(lock(&self.state)?.clone())
    }
    pub fn open(&self, target: &dyn Fn() -> Result<Target>) -> Result<Opened> {
        let requested = target()?;
        let confirm_listener = || {
            flyenv_core::web_panel::require_ipv4_listener(requested.pid, requested.port).map_err(
                |_| {
                    Error::new(
                        "databaseListener",
                        "The running PostgreSQL instance does not own its IPv4 loopback address",
                    )
                },
            )
        };
        let mut intent = lock(&self.intent)?;
        if intent.stopping != 0 || !self.available.load(Ordering::Acquire) {
            return Err(Error::new("stopping", "PostgreSQL or pgAdmin is stopping"));
        }
        let generation = intent.generation;
        if let Some(flight) = intent.flight.clone() {
            while flight.get().is_none() && intent.generation == generation {
                intent = self
                    .changes
                    .wait(intent)
                    .map_err(|_| Error::new("internal", "Panel lock poisoned"))?;
            }
            if intent.generation != generation {
                return Err(Error::new("superseded", "pgAdmin request was cancelled"));
            }
            drop(intent);
            if target()? != requested {
                return Err(Error::new("superseded", "Running PostgreSQL changed"));
            }
            let result = flight
                .get()
                .ok_or_else(|| Error::new("internal", "Missing pgAdmin result"))?
                .clone();
            if result.is_ok() {
                confirm_listener()?;
            }
            return result;
        }
        let flight = Flight::new(OnceLock::new());
        intent.flight = Some(flight.clone());
        drop(intent);
        let result = (|| {
            let _op = lock(&self.op)?;
            let check = || {
                flyenv_platform::command::check_active()?;
                if lock(&self.intent)?.generation != generation
                    || !self.available.load(Ordering::Acquire)
                    || target()? != requested
                {
                    return Err(Error::new(
                        "superseded",
                        "PostgreSQL changed or pgAdmin was stopped",
                    ));
                }
                Ok(())
            };
            check()?;
            confirm_listener()?;
            self.phase("resolving", None)?;
            let binding = self
                .resolver
                .as_ref()
                .ok_or_else(|| Error::new("python", "Python discovery is unavailable"))?(
            )?;
            let bin = binding.bin;
            (binding.confirm)()?;
            let id = Fingerprint::read(&bin)?;
            let check_runtime = || {
                check()?;
                if Fingerprint::read(&bin)? != id {
                    return Err(Error::new("superseded", "Python installation changed"));
                }
                Ok(())
            };
            check_runtime()?;
            let owner = self.owner()?;
            let pkg = package::resolve(owner, &bin, &check_runtime, || {
                self.phase("installing", None)
            })?;
            (binding.confirm)()?;
            self.phase("starting", None)?;
            registration::prepare(&pkg, owner, requested.port, &check_runtime)?;
            let mut live = lock(&self.live)?;
            if let Some(session) = live.as_mut() {
                if session.target == requested
                    && session.python == bin
                    && session.package == pkg.directory
                    && session.alive()?
                    && session.healthy().is_ok()
                {
                    check_runtime()?;
                    confirm_listener()?;
                    (binding.confirm)()?;
                    return self.opened(session);
                }
                session.stop()?;
                live.take();
            }
            drop(live);
            let mut s = runtime::launch(owner, &pkg, requested, &bin, &check_runtime)?;
            if let Err(e) = check_runtime()
                .and_then(|_| confirm_listener())
                .and_then(|_| (binding.confirm)())
            {
                s.stop()?;
                return Err(e);
            }
            let mut live = lock(&self.live)?;
            self.opened(live.insert(s))
        })();
        let mut intent = lock(&self.intent)?;
        let result = if intent.generation == generation {
            if let Err(e) = &result {
                self.phase("failed", Some(e.message.clone()))?;
            }
            result
        } else {
            Err(Error::new("superseded", "pgAdmin request was cancelled"))
        };
        let _ = flight.set(result.clone());
        if intent
            .flight
            .as_ref()
            .is_some_and(|pending| Arc::ptr_eq(pending, &flight))
        {
            intent.flight = None;
        }
        self.changes.notify_all();
        result
    }
    fn opened(&self, s: &runtime::Session) -> Result<Opened> {
        *lock(&self.state)? = Status {
            phase: "running",
            pid: Some(s.pid),
            port: Some(s.port),
            error: None,
        };
        Ok(Opened {
            url: format!("http://127.0.0.1:{}", s.port),
        })
    }
    pub fn stop(&self) -> Result<Status> {
        {
            let mut i = lock(&self.intent)?;
            i.generation = i.generation.wrapping_add(1);
            i.flight = None;
            i.stopping += 1;
            self.changes.notify_all();
        }
        let result = (|| {
            let _op = lock(&self.op)?;
            self.phase("stopping", None)?;
            let mut live = lock(&self.live)?;
            if let Some(s) = live.as_mut() {
                s.stop()?;
            }
            live.take();
            self.phase("stopped", None)?;
            Ok(lock(&self.state)?.clone())
        })();
        lock(&self.intent)?.stopping -= 1;
        result
    }
    pub fn log(&self, kind: &str) -> Result<Option<(PathBuf, PathBuf)>> {
        let name = match kind {
            "pgadmin-main" => "pgadmin4.log",
            "pgadmin-stdout" => "pgadmin4.start.out.log",
            "pgadmin-stderr" => "pgadmin4.start.err.log",
            _ => return Ok(None),
        };
        let owner = self.owner()?;
        let path = owner.create_subdirectory(Path::new("log"))?.join(name);
        Ok(Some((path, owner.path.clone())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pinned_python_range_and_unclaimed_old_data() {
        assert_eq!(compatible("3.13.12"), Some((13, 12)));
        assert_eq!(compatible("3.9"), Some((9, 0)));
        for v in ["3.14.0", "3.8.17", "2.9.1", "3.13dev", "3.13.1.1"] {
            assert!(compatible(v).is_none());
        }
        let dir = tempfile::tempdir().unwrap();
        let old = dir.path().join("pgadmin4");
        fs::create_dir(&old).unwrap();
        let sentinel = old.join("desktop-mode");
        fs::write(&sentinel, "1").unwrap();
        let panel = Panel::new(dir.path().into());
        assert!(matches!(panel.owner(),Err(e) if e.code=="ownership"));
        assert_eq!(fs::read_to_string(sentinel).unwrap(), "1");
        assert_eq!(fs::read_dir(old).unwrap().count(), 1);
    }
}
