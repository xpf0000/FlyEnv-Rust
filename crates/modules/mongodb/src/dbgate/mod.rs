//! App-owned DbGate workspace. Database identity gates opening and stopping the panel.
mod runtime;
use flyenv_core::node_package::{NodeSelection, Package};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use serde::Serialize;
use std::{
    io,
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, OnceLock},
    time::Duration,
};

const PACKAGE: Package = Package {
    name: "dbgate-serve",
    version: Some("7.3.7"),
    entry: "node_modules/dbgate-serve/bin/dbgate-serve.js",
    lifecycle_scripts: true,
    timeout: Duration::from_secs(600),
    install_error: "dbgateInstall",
};
fn manifest(root: &Path) -> Result<Vec<u8>> {
    use serde_json::{Value, json};
    let path = root.join("package.json");
    let mut data: Value = if path.try_exists()? || path.is_symlink() {
        let safe = flyenv_core::files::checked_private_file(&path, root)?;
        if safe.metadata()?.len() > 1024 * 1024 {
            return Err(Error::new("dbgatePackage", "Private manifest is too large"));
        }
        serde_json::from_slice(&std::fs::read(safe)?)
            .map_err(|_| Error::new("dbgatePackage", "Invalid private DbGate manifest"))?
    } else {
        json!({})
    };
    let obj = data
        .as_object_mut()
        .ok_or_else(|| Error::new("dbgatePackage", "Invalid private DbGate manifest"))?;
    obj.entry("name").or_insert(json!("flyenv-dbgate"));
    obj.insert("private".into(), json!(true));
    for (key, name, version) in [
        ("dependencies", "dbgate-serve", "7.3.7"),
        ("overrides", "dbgate-pg-dumper", "1.0.0"),
        ("overrides", "dbgate-mysql-dumper", "0.1.3"),
    ] {
        obj.entry(key)
            .or_insert(json!({}))
            .as_object_mut()
            .ok_or_else(|| Error::new("dbgatePackage", "Invalid private DbGate dependency list"))?
            .insert(name.into(), json!(version));
    }
    serde_json::to_vec_pretty(&data).map_err(|e| Error::new("dbgatePackage", e))
}
#[derive(Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub phase: &'static str,
    pub pid: Option<u32>,
    pub port: Option<u16>,
    pub error: Option<String>,
}
#[derive(Serialize)]
pub struct Opened {
    pub url: String,
}
#[derive(Default)]
struct Intent {
    generation: u64,
    stopping: usize,
    opening: Option<(u64, Arc<OnceLock<Result<()>>>)>,
}
pub(super) struct Panel {
    base: PathBuf,
    pub node: Option<NodeSelection>,
    owner: OnceLock<ManagedDirectory>,
    root_lock: Mutex<()>,
    live: Mutex<Option<runtime::Live>>,
    op: Mutex<()>,
    state: Mutex<Status>,
    intent: Mutex<Intent>,
    changed: Condvar,
}
impl Panel {
    pub fn new(base: &Path) -> Self {
        Self {
            base: base.to_owned(),
            node: None,
            owner: Default::default(),
            root_lock: Default::default(),
            live: Default::default(),
            op: Default::default(),
            state: Mutex::new(Status {
                phase: "stopped",
                ..Default::default()
            }),
            intent: Default::default(),
            changed: Default::default(),
        }
    }
    fn root(&self) -> Result<&ManagedDirectory> {
        if let Some(root) = self.owner.get() {
            return Ok(root);
        }
        let _creation = lock(&self.root_lock)?;
        if let Some(root) = self.owner.get() {
            return Ok(root);
        }
        let owner = ManagedDirectory::open(&self.base, "dbgate")?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&owner.path, std::fs::Permissions::from_mode(0o700))?;
        }
        owner.mark_initialized()?;
        let _ = self.owner.set(owner);
        Ok(self
            .owner
            .get()
            .ok_or_else(|| Error::new("internal", "Missing DBGate owner"))?)
    }
    fn phase(&self, phase: &'static str) -> Result<()> {
        *lock(&self.state)? = Status {
            phase,
            ..Default::default()
        };
        Ok(())
    }
    fn valid(&self, epoch: u64) -> Result<()> {
        flyenv_platform::command::check_active()?;
        if lock(&self.intent)?.generation != epoch {
            return Err(Error::new("superseded", "DbGate open was stopped"));
        }
        Ok(())
    }
    pub fn status(&self) -> Result<Status> {
        if let Ok(mut guard) = self.live.try_lock()
            && let Some(live) = guard.as_mut()
            && live.process.try_wait()?.is_some()
        {
            live.stop()?;
            guard.take();
            *lock(&self.state)? = Status {
                phase: "failed",
                error: Some("DbGate exited".into()),
                ..Default::default()
            };
        }
        Ok(lock(&self.state)?.clone())
    }
    pub fn in_use(&self) -> bool {
        self.live.try_lock().is_ok_and(|live| live.is_some())
            || self
                .state
                .lock()
                .is_ok_and(|s| !matches!(s.phase, "stopped" | "failed"))
    }
    pub fn open(&self, target: impl Fn() -> Result<u32>) -> Result<Opened> {
        let parent = target()?;
        let mut intent = lock(&self.intent)?;
        if intent.stopping > 0 {
            return Err(Error::new("stopping", "DbGate is stopping"));
        }
        let epoch = intent.generation;
        if let Some((generation, flight)) = intent.opening.clone()
            && generation == epoch
        {
            while flight.get().is_none() && intent.generation == epoch {
                intent = self
                    .changed
                    .wait(intent)
                    .map_err(|_| Error::new("internal", "DbGate operation failed"))?;
            }
            drop(intent);
            self.valid(epoch)?;
            flight
                .get()
                .ok_or_else(|| Error::new("superseded", "DbGate open expired"))?
                .clone()?;
            return self.opened(parent, &target, epoch);
        }
        let flight = Arc::new(OnceLock::new());
        intent.opening = Some((epoch, flight.clone()));
        drop(intent);
        let result = (|| {
            let _guard = lock(&self.op)?;
            let check = || {
                self.valid(epoch)?;
                if target()? != parent {
                    return Err(Error::new("superseded", "The running MongoDB changed"));
                }
                Ok(())
            };
            check()?;
            self.status()?;
            if lock(&self.live)?.is_some() {
                return self.opened(parent, &target, epoch);
            }
            self.phase("resolving")?;
            let selected = self.node.as_ref().ok_or_else(|| {
                Error::new("nodeSelection", "Select an installed Node.js runtime")
            })?()?;
            let root = self.root()?;
            flyenv_core::web_panel::retire_markers(&root.path, "dbgate.pid", "dbgate.port", None)?;
            let verify = || {
                check()?;
                (selected.confirm)()
            };
            let entry = if let Some(entry) = PACKAGE.entry(&root.path)? {
                entry
            } else {
                self.phase("installing")?;
                let manifest = manifest(&root.path)?;
                PACKAGE.install(&manifest, root, &selected.bin, || {
                    verify().map_err(io::Error::other)
                })?
            };
            verify()?;
            self.phase("starting")?;
            let mut live = runtime::launch(root, selected, &entry, parent)?;
            let ready = live.ready(check).and_then(|_| check());
            if let Err(cause) = ready {
                if let Err(stopping) = live.stop() {
                    *lock(&self.live)? = Some(live);
                    return Err(stopping);
                }
                return Err(cause);
            }
            let result = Opened { url: live.url() };
            *lock(&self.state)? = Status {
                phase: "running",
                pid: live.pid,
                port: Some(live.port),
                error: None,
            };
            *lock(&self.live)? = Some(live);
            Ok(result)
        })();
        let mut intent = lock(&self.intent)?;
        let result = if intent.generation != epoch {
            Err(Error::new("superseded", "DbGate open was stopped"))
        } else {
            result
        };
        if let Err(err) = &result
            && intent.generation == epoch
        {
            lock(&self.state)?.error = Some(err.message.clone());
            lock(&self.state)?.phase = "failed";
        }
        let _ = flight.set(result.as_ref().map(|_| ()).map_err(Clone::clone));
        if intent
            .opening
            .as_ref()
            .is_some_and(|(_, pending)| Arc::ptr_eq(pending, &flight))
        {
            intent.opening = None;
        }
        self.changed.notify_all();
        result
    }
    fn opened(&self, parent: u32, target: &impl Fn() -> Result<u32>, epoch: u64) -> Result<Opened> {
        self.valid(epoch)?;
        let guard = lock(&self.live)?;
        let live = guard
            .as_ref()
            .ok_or_else(|| Error::new("superseded", "DbGate is no longer running"))?;
        if live.parent != parent || target()? != parent {
            return Err(Error::new("superseded", "The MongoDB owner changed"));
        }
        (live.node.confirm)()?;
        live.authenticate()?;
        self.valid(epoch)?;
        Ok(Opened { url: live.url() })
    }
    pub fn stop(&self) -> Result<Status> {
        let mut intent = lock(&self.intent)?;
        intent.generation = intent.generation.wrapping_add(1);
        intent.stopping += 1;
        self.changed.notify_all();
        drop(intent);
        let result = (|| {
            let _op = lock(&self.op)?;
            self.phase("stopping")?;
            let mut live = lock(&self.live)?;
            if let Some(live) = live.as_mut() {
                live.stop()?
            }
            live.take();
            self.phase("stopped")?;
            Ok(lock(&self.state)?.clone())
        })();
        let mut intent = lock(&self.intent)?;
        intent.stopping -= 1;
        self.changed.notify_all();
        result
    }
    const LOGS: [(&'static str, &'static str); 3] = [
        ("dbgate-start-out", "dbgate.start.out.log"),
        ("dbgate-start-error", "dbgate.start.error.log"),
        ("dbgate", "dbgate.log"),
    ];
    pub(super) fn managed_logs(&self) -> Vec<(String, PathBuf)> {
        let dir = self.base.join("dbgate/log");
        Self::LOGS
            .into_iter()
            .map(|(kind, name)| (kind.into(), dir.join(name)))
            .collect()
    }
    pub fn log(&self, kind: &str) -> Result<PathBuf> {
        let (_, name) = Self::LOGS
            .into_iter()
            .find(|(id, _)| *id == kind)
            .ok_or_else(|| Error::new("argument", "Unknown DbGate log"))?;
        let root = self.root()?;
        let dir = root.create_subdirectory(Path::new("log"))?;
        let file = dir.join(name);
        if file.try_exists()? || file.is_symlink() {
            flyenv_core::files::checked_private_file(&file, &root.path)?;
        }
        Ok(file)
    }
}
