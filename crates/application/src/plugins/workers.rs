//! Dedicated plugins only. The host publishes verified installations. Each
//! canonical data root has one process until the OS confirms that it exited.
//! Neither a new installation token nor a shutdown reply releases that slot.
mod process;
mod root;

use flyenv_shared::{Error, Result, lock};
use process::Process;
use serde::Serialize;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs::DirBuilder,
    os::unix::fs::DirBuilderExt,
    path::PathBuf,
    sync::{Arc, Mutex, OnceLock},
    time::Duration,
};

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Installation {
    pub plugin_id: String,
    pub module_id: String,
    pub data_root: PathBuf,
    pub install_generation: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Descriptor {
    #[serde(flatten)]
    pub installation: Installation,
    pub worker_generation: String,
}

struct Owner {
    descriptor: Descriptor,
    process: Process,
}
type Opening = Arc<OnceLock<Result<Arc<Owner>>>>;
struct Entry {
    installation: Installation,
    gated: bool,
    opening: Option<Opening>,
    owner: Option<Arc<Owner>>,
}
#[derive(Default)]
struct State {
    closing: bool,
    entries: BTreeMap<String, Entry>,
}
pub(crate) struct Registry {
    binary: PathBuf,
    root: Option<root::Root>,
    state: Mutex<State>,
    close_timeout: Duration,
}

fn fault(code: &'static str) -> Error {
    Error::new(code, code)
}
fn closed() -> Error {
    fault("plugin_closed_or_stopping")
}
fn stale() -> Error {
    fault("plugin_stale_generation")
}
fn unavailable() -> Error {
    fault("plugin_unavailable")
}

impl Entry {
    fn reap(&mut self) -> Result<()> {
        if self.opening.is_none()
            && let Some(owner) = &self.owner
            && owner.process.exited()?
        {
            self.owner = None;
        }
        Ok(())
    }
    fn require_exit(&mut self) -> Result<()> {
        self.reap()?;
        if self.opening.is_some() || self.owner.is_some() {
            return Err(fault("plugin_owner_stopping"));
        }
        Ok(())
    }
    fn generation(&self, generation: &str) -> Result<()> {
        if self.installation.install_generation != generation {
            return Err(stale());
        }
        Ok(())
    }
}

impl State {
    fn active(&mut self, module: &str) -> Result<&mut Entry> {
        let entry = self.entries.get_mut(module).ok_or_else(unavailable)?;
        if self.closing || entry.gated {
            return Err(closed());
        }
        Ok(entry)
    }
    fn check(&mut self, module: &str, owner: &Arc<Owner>) -> Result<()> {
        let entry = self.active(module)?;
        if !entry
            .owner
            .as_ref()
            .is_some_and(|current| Arc::ptr_eq(current, owner))
        {
            return Err(stale());
        }
        if owner.process.exited()? || !owner.process.accepting()? {
            return Err(fault("plugin_worker_exited"));
        }
        Ok(())
    }
}

impl Registry {
    pub(crate) fn new(binary: PathBuf) -> Self {
        Self {
            binary,
            root: None,
            state: Mutex::default(),
            close_timeout: Duration::from_secs(10),
        }
    }

    pub(crate) fn beneath(binary: PathBuf, root: PathBuf) -> Self {
        Self {
            root: Some(root::Root::new(root)),
            ..Self::new(binary)
        }
    }

    pub(crate) fn register(&self, installation: Installation) -> Result<()> {
        if let Some(root) = &self.root {
            root.validate(&installation)?;
        }
        if installation.module_id.is_empty()
            || installation.plugin_id.is_empty()
            || installation.install_generation.is_empty()
            || !installation.data_root.is_absolute()
            || !self.binary.is_absolute()
        {
            return Err(unavailable());
        }
        let mut state = lock(&self.state)?;
        if state.closing {
            return Err(closed());
        }
        if let Some(old) = state.entries.get_mut(&installation.module_id) {
            if !old.gated && old.installation == installation {
                return Ok(());
            }
            if !old.gated || old.installation.install_generation == installation.install_generation
            {
                return Err(stale());
            }
            old.require_exit()?;
        }
        state.entries.insert(
            installation.module_id.clone(),
            Entry {
                installation,
                gated: false,
                opening: None,
                owner: None,
            },
        );
        Ok(())
    }

    pub(crate) fn unregister(&self, module: &str, generation: &str) -> Result<()> {
        let mut state = lock(&self.state)?;
        let entry = state.entries.get_mut(module).ok_or_else(unavailable)?;
        entry.generation(generation)?;
        if !entry.gated {
            return Err(fault("plugin_owner_busy"));
        }
        entry.require_exit()?;
        state.entries.remove(module);
        Ok(())
    }

    pub(crate) fn capture(&self, module: &str) -> Result<Descriptor> {
        let owner = self.owner(module)?;
        lock(&self.state)?.check(module, &owner)?;
        Ok(owner.descriptor.clone())
    }

    /// The synchronous authorization callback must not re-enter this registry.
    /// Queue the frame in the same critical section as the final identity check.
    pub(crate) fn dispatch(
        &self,
        module: &str,
        method: &str,
        args: Value,
        expected: Option<&Descriptor>,
        authorize: impl FnOnce() -> Result<()>,
    ) -> Result<Value> {
        if method.len() > 64
            || !method
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_alphabetic)
            || !method
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
            || matches!(
                method,
                "constructor" | "prototype" | "init" | "initialize" | "close"
            )
        {
            return Err(fault("plugin_invalid_method"));
        }
        if !args.is_array() {
            return Err(fault("invalid_input"));
        }
        let owner = self.owner(module)?;
        if expected.is_some_and(|token| token != &owner.descriptor) {
            return Err(stale());
        }
        let frame = owner.process.frame(method, args)?;
        let reply = {
            let mut state = lock(&self.state)?;
            state.check(module, &owner)?;
            authorize()?;
            owner.process.send(frame)?
        };
        reply.recv().unwrap_or_else(|_| {
            Ok(serde_json::json!({
                "outcome":"unknown","error_code":"plugin_result_unknown"
            }))
        })
    }

    fn owner(&self, module: &str) -> Result<Arc<Owner>> {
        let (installation, pending) = {
            let mut state = lock(&self.state)?;
            let entry = state.active(module)?;
            if let Some(opening) = entry.opening.clone() {
                drop(state);
                return opening.wait().clone();
            }
            let pending = Arc::new(OnceLock::new());
            entry.opening = Some(Arc::clone(&pending));
            (entry.installation.clone(), pending)
        };
        // Publish the opening before touching the filesystem so close can
        // block admission even while realpath is in progress.
        let result = pending.get_or_init(|| self.start(installation)).clone();
        self.finish_open(module, &pending)?;
        result
    }

    fn finish_open(&self, module: &str, pending: &Opening) -> Result<()> {
        if let Some(entry) = lock(&self.state)?.entries.get_mut(module)
            && entry
                .opening
                .as_ref()
                .is_some_and(|o| Arc::ptr_eq(o, pending))
        {
            entry.opening = None;
        }
        Ok(())
    }

    fn start(&self, mut installation: Installation) -> Result<Arc<Owner>> {
        installation.data_root = if let Some(root) = &self.root {
            root.prepare(&installation)?
        } else {
            let path = &installation.data_root;
            DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(path)
                .map_err(|_| unavailable())?;
            path.canonicalize().map_err(|_| unavailable())?
        };
        let module = installation.module_id.clone();
        let (owner, ready) = {
            let mut state = lock(&self.state)?;
            state
                .active(&module)?
                .generation(&installation.install_generation)?;
            for (other, entry) in &mut state.entries {
                if let Some(owner) = &entry.owner {
                    let same_root =
                        owner.descriptor.installation.data_root == installation.data_root;
                    if other != &module && !same_root {
                        continue;
                    }
                    if !owner.process.exited()? || (other != &module && entry.opening.is_some()) {
                        if other == &module && same_root && owner.process.accepting()? {
                            return Ok(Arc::clone(owner));
                        }
                        return Err(fault("plugin_owner_busy"));
                    }
                    entry.owner = None;
                }
            }
            let descriptor = Descriptor {
                installation,
                worker_generation: uuid::Uuid::new_v4().to_string(),
            };
            let process = Process::spawn(&self.binary, self.close_timeout)?;
            let args = serde_json::to_value(&descriptor).map_err(|_| unavailable())?;
            let ready = process.send(process.frame("initialize", args)?)?;
            let owner = Arc::new(Owner {
                descriptor,
                process,
            });
            state.active(&module)?.owner = Some(Arc::clone(&owner));
            (owner, ready)
        };
        if !matches!(
            ready.recv_timeout(Duration::from_secs(30)),
            Ok(Ok(Value::Bool(true)))
        ) {
            owner.process.stop()?;
            return Err(fault("plugin_initialization_failed"));
        }
        lock(&self.state)?.check(&module, &owner)?;
        Ok(owner)
    }

    pub(crate) fn close(&self, module: &str) -> Result<()> {
        let (pending, owner) = {
            let mut state = lock(&self.state)?;
            let Some(entry) = state.entries.get_mut(module) else {
                return Ok(());
            };
            entry.gated = true;
            (entry.opening.clone(), entry.owner.clone())
        };
        let result = owner.map_or(Ok(()), |owner| owner.process.stop());
        if let Some(pending) = pending {
            // A gate error from an in-progress open is expected. Only an
            // actual stop failure keeps this change from committing.
            let _resolved = pending.wait();
            self.finish_open(module, &pending)?;
        }
        result
    }

    pub(crate) fn reopen(&self, module: &str, generation: &str) -> Result<()> {
        let mut state = lock(&self.state)?;
        if state.closing {
            return Err(closed());
        }
        let entry = state.entries.get_mut(module).ok_or_else(unavailable)?;
        entry.generation(generation)?;
        if entry.gated {
            entry.require_exit()?;
            entry.gated = false;
        }
        Ok(())
    }

    pub(crate) fn close_all(&self) -> Result<()> {
        let modules: Vec<_> = {
            let mut state = lock(&self.state)?;
            state.closing = true;
            state.entries.keys().cloned().collect()
        };
        let mut result = Ok(());
        for module in modules {
            if let Err(error) = self.close(&module) {
                result = Err(error);
            }
        }
        result
    }
}

#[cfg(test)]
mod tests;
