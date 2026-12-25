//! Native pseudo-terminal sessions. Views attach, detach, and resume by a provider's stable key.
mod command;
#[cfg(target_os = "macos")]
mod external;
#[cfg(target_os = "macos")]
mod managed;
#[cfg(target_os = "macos")]
pub use external::TerminalJob;
mod output;
mod session;

pub use command::{CommandSpec, Program};
pub use output::TerminalBatch;
use serde::Serialize;
use session::{Lifetime, Session, lock};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

/// Bounded local work owned by a managed command. It must not call back into
/// the terminal manager, which waits for this work during shutdown.
#[cfg(target_os = "macos")]
pub type AfterSuccess = Box<dyn FnOnce() -> Result<(), String> + Send + 'static>;

#[cfg(all(test, target_os = "macos"))]
mod after_success;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum OpenMode {
    #[default]
    CreateOrResume,
    ResumeOnly,
}

#[derive(Clone, Debug)]
pub struct SessionOptions {
    pub namespace: Option<String>,
    pub key: String,
    pub cols: u16,
    pub rows: u16,
    pub mode: OpenMode,
}

impl SessionOptions {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            namespace: None,
            key: key.into(),
            cols: 80,
            rows: 24,
            mode: OpenMode::CreateOrResume,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Opened {
    #[serde(serialize_with = "flyenv_shared::wire::serialize")]
    pub id: u64,
    pub pid: Option<u32>,
    pub resumed: bool,
}

#[derive(Default)]
struct Registry {
    next: u64,
    reserved: HashMap<u64, (Option<String>, String)>,
    sessions: HashMap<u64, Arc<Session>>,
}

impl Registry {
    fn allocate(&mut self) -> Result<u64, String> {
        if self.sessions.len() + self.reserved.len() >= 16 {
            return Err("terminal.session_limit".into());
        }
        self.next = self
            .next
            .checked_add(1)
            .filter(|id| *id <= flyenv_shared::wire::MAX_INTEGER)
            .ok_or("terminal.id_exhausted")?;
        Ok(self.next)
    }

    fn find(&self, options: &SessionOptions, owner: &str) -> Result<Option<Opened>, String> {
        if options.key.is_empty() || options.key.len() > 128 {
            return Err("terminal.invalid_session_key".into());
        }
        if self
            .reserved
            .values()
            .any(|(namespace, key)| *key == options.key && *namespace == options.namespace)
        {
            return Err("terminal.session_action_mismatch".into());
        }
        let Some(existing) = self
            .sessions
            .values()
            .find(|session| session.key == options.key && session.namespace == options.namespace)
        else {
            return Ok(None);
        };
        if existing.owner != owner {
            return Err("terminal.session_action_mismatch".into());
        }
        Ok(Some(Opened {
            id: existing.id,
            pid: existing.pid,
            resumed: true,
        }))
    }
}

#[derive(Default)]
pub struct TerminalManager {
    // Creation and teardown may wait on the OS. Keep other sessions' I/O independent.
    lifecycle: Mutex<()>,
    state: Mutex<Registry>,
}

enum Launch {
    Command(CommandSpec),
    #[cfg(target_os = "macos")]
    Reserved(u64, Box<session::Prepared>),
}

/// Reserve a real PTY before a package operation stops any owned services.
/// The lifecycle lock remains free for other shells while checks are running.
#[cfg(target_os = "macos")]
pub struct Reservation<'a> {
    claim: Claim<'a>,
    prepared: session::Prepared,
    options: SessionOptions,
    owner: String,
    lifetime: Lifetime,
}

#[cfg(target_os = "macos")]
struct Claim<'a> {
    manager: &'a TerminalManager,
    id: u64,
}

#[cfg(target_os = "macos")]
impl Drop for Claim<'_> {
    fn drop(&mut self) {
        lock(&self.manager.state).reserved.remove(&self.id);
    }
}

#[cfg(target_os = "macos")]
impl Reservation<'_> {
    /// Bind the work before the child can exit. A resumed session always
    /// retains the original work, even with no display attached.
    #[must_use]
    pub fn after_success(mut self, work: AfterSuccess) -> Self {
        self.prepared.after_success = Some(work);
        self
    }

    pub fn launch(
        self,
        before_start: impl FnOnce() -> Result<(), String>,
    ) -> Result<Opened, String> {
        self.claim.manager.open_with(
            self.options,
            &self.owner,
            self.lifetime,
            Launch::Reserved(self.claim.id, Box::new(self.prepared)),
            before_start,
        )
    }
}

impl TerminalManager {
    #[cfg(target_os = "macos")]
    pub fn reserve_managed(
        &self,
        options: SessionOptions,
        owner: &str,
        command: CommandSpec,
    ) -> Result<Reservation<'_>, String> {
        self.reserve_with(options, owner, command, Lifetime::Managed)
    }

    /// Reserve a PTY for a foreground task. The session does not inspect
    /// descendant identities or signal them by PID.
    #[cfg(target_os = "macos")]
    pub fn reserve_interactive(
        &self,
        options: SessionOptions,
        owner: &str,
        command: CommandSpec,
    ) -> Result<Reservation<'_>, String> {
        self.reserve_with(options, owner, command, Lifetime::Interactive)
    }

    #[cfg(target_os = "macos")]
    fn reserve_with(
        &self,
        options: SessionOptions,
        owner: &str,
        command: CommandSpec,
        lifetime: Lifetime,
    ) -> Result<Reservation<'_>, String> {
        let _lifecycle = lock(&self.lifecycle);
        let mut state = lock(&self.state);
        if state.find(&options, owner)?.is_some() || options.mode == OpenMode::ResumeOnly {
            return Err("terminal.session_action_mismatch".into());
        }
        let id = state.allocate()?;
        drop(state);
        let prepared = session::Prepared::new(&options, command)?;
        lock(&self.state)
            .reserved
            .insert(id, (options.namespace.clone(), options.key.clone()));
        Ok(Reservation {
            claim: Claim { manager: self, id },
            prepared,
            options,
            owner: owner.into(),
            lifetime,
        })
    }

    pub fn existing(
        &self,
        options: &SessionOptions,
        owner: &str,
    ) -> Result<Option<Opened>, String> {
        let _lifecycle = lock(&self.lifecycle);
        lock(&self.state).find(options, owner)
    }
    pub fn open(
        &self,
        options: SessionOptions,
        owner: &str,
        command: CommandSpec,
    ) -> Result<Opened, String> {
        self.open_with(
            options,
            owner,
            Lifetime::Interactive,
            Launch::Command(command),
            || Ok(()),
        )
    }

    /// Await the complete command tree even when its PTY leader exits first.
    #[cfg(target_os = "macos")]
    pub fn open_managed(
        &self,
        options: SessionOptions,
        owner: &str,
        command: CommandSpec,
        before_start: impl FnOnce() -> Result<(), String>,
    ) -> Result<Opened, String> {
        self.open_with(
            options,
            owner,
            Lifetime::Managed,
            Launch::Command(command),
            before_start,
        )
    }

    fn open_with(
        &self,
        options: SessionOptions,
        owner: &str,
        lifetime: Lifetime,
        launch: Launch,
        before_start: impl FnOnce() -> Result<(), String>,
    ) -> Result<Opened, String> {
        let _lifecycle = lock(&self.lifecycle);
        let id = {
            let mut state = lock(&self.state);
            match &launch {
                #[cfg(target_os = "macos")]
                Launch::Reserved(id, _) => {
                    state
                        .reserved
                        .remove(id)
                        .ok_or("terminal.session_missing")?;
                    *id
                }
                Launch::Command(_) => {
                    if let Some(existing) = state.find(&options, owner)? {
                        return Ok(existing);
                    }
                    if options.mode == OpenMode::ResumeOnly {
                        return Err("terminal.session_missing".into());
                    }
                    state.allocate()?
                }
            }
        };
        let prepared = match launch {
            #[cfg(target_os = "macos")]
            Launch::Reserved(_, ready) => *ready,
            Launch::Command(spec) => session::Prepared::new(&options, spec)?,
        };
        before_start()?;
        let session = Session::start(id, options, owner, prepared, lifetime)?;
        let result = Opened {
            id: session.id,
            pid: session.pid,
            resumed: false,
        };
        lock(&self.state)
            .sessions
            .insert(session.id, Arc::new(session));
        Ok(result)
    }
    fn session(&self, id: u64) -> Result<Arc<Session>, String> {
        lock(&self.state)
            .sessions
            .get(&id)
            .cloned()
            .ok_or_else(|| "terminal.session_missing".into())
    }
    pub fn running(&self, id: u64) -> Result<Option<bool>, String> {
        let session = lock(&self.state).sessions.get(&id).cloned();
        session.map(|session| session.running()).transpose()
    }
    pub fn read(&self, id: u64, after: u64) -> Result<TerminalBatch, String> {
        self.session(id)?.read(after)
    }
    pub fn write(&self, id: u64, data: &str) -> Result<(), String> {
        self.session(id)?.write(data)
    }
    pub fn resize(&self, id: u64, cols: u16, rows: u16) -> Result<(), String> {
        self.session(id)?.resize(cols, rows)
    }
    pub fn close(&self, id: u64) -> Result<TerminalBatch, String> {
        let _lifecycle = lock(&self.lifecycle);
        let session = self.session(id)?;
        session.close()?;
        let result = session.read(u64::MAX);
        lock(&self.state).sessions.remove(&id);
        result
    }
    pub fn close_all(&self) -> Result<(), String> {
        let _lifecycle = lock(&self.lifecycle);
        let sessions: Vec<_> = {
            let mut state = lock(&self.state);
            state.reserved.clear();
            state.sessions.values().cloned().collect()
        };
        let mut errors = Vec::new();
        for session in sessions {
            match session.close() {
                Ok(()) => {
                    lock(&self.state).sessions.remove(&session.id);
                }
                Err(error) => errors.push(error),
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("\n"))
        }
    }
}

impl Drop for TerminalManager {
    fn drop(&mut self) {
        // The application explicitly closes all sessions so it can surface errors.
        let _ = self.close_all();
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{sync::mpsc, thread, time::Duration};

    #[cfg(target_os = "macos")]
    #[test]
    fn draining_while_waiting_for_lifecycle_cannot_open_a_package_session() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let manager = TerminalManager::default();
        let draining = AtomicBool::new(false);
        let lifecycle = lock(&manager.lifecycle);
        let (send, recv) = mpsc::channel();
        thread::scope(|threads| {
            let worker = threads.spawn(|| {
                send.send(()).unwrap();
                manager.open_managed(
                    SessionOptions::new("draining"),
                    "test",
                    CommandSpec::default(),
                    || {
                        assert!(manager.lifecycle.try_lock().is_err());
                        if draining.load(Ordering::Acquire) {
                            Err("closing".into())
                        } else {
                            Ok(())
                        }
                    },
                )
            });
            recv.recv_timeout(Duration::from_secs(2)).unwrap();
            draining.store(true, Ordering::Release);
            drop(lifecycle);
            assert_eq!(worker.join().unwrap().unwrap_err(), "closing");
        });
        assert!(lock(&manager.state).sessions.is_empty());
    }

    #[test]
    fn terminal_io_remains_available_while_lifecycle_changes_are_serialized() {
        let manager = TerminalManager::default();
        let opened = manager
            .open(
                SessionOptions::new("console"),
                "test",
                CommandSpec::default(),
            )
            .unwrap();
        thread::scope(|threads| {
            let lifecycle = lock(&manager.lifecycle);
            let (send, receive) = mpsc::channel();
            let manager = &manager;
            threads.spawn(move || {
                let read = manager.read(opened.id, 0);
                send.send(read.is_ok()).unwrap();
            });
            let finished_before_teardown = receive.recv_timeout(Duration::from_secs(2));
            drop(lifecycle);
            assert_eq!(finished_before_teardown, Ok(true));
        });
        manager.close_all().unwrap();
    }
}
