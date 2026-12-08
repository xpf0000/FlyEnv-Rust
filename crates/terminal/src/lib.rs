//! Native pseudo-terminal sessions. Views attach, detach, and resume by a provider's stable key.
mod command;
mod output;
mod session;

pub use command::{CommandSpec, Program};
pub use output::TerminalBatch;
use serde::Serialize;
use session::{Session, lock};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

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
    pub id: u64,
    pub pid: Option<u32>,
    pub resumed: bool,
}

#[derive(Default)]
struct Registry {
    next: u64,
    sessions: HashMap<u64, Arc<Session>>,
}

impl Registry {
    fn find(&self, options: &SessionOptions, owner: &str) -> Result<Option<Opened>, String> {
        if options.key.is_empty() || options.key.len() > 128 {
            return Err("terminal.invalid_session_key".into());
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
    state: Mutex<Registry>,
}

impl TerminalManager {
    pub fn existing(
        &self,
        options: &SessionOptions,
        owner: &str,
    ) -> Result<Option<Opened>, String> {
        lock(&self.state).find(options, owner)
    }
    pub fn open(
        &self,
        options: SessionOptions,
        owner: &str,
        command: CommandSpec,
    ) -> Result<Opened, String> {
        let mut state = lock(&self.state);
        if let Some(existing) = state.find(&options, owner)? {
            return Ok(existing);
        }
        if options.mode == OpenMode::ResumeOnly {
            return Err("terminal.session_missing".into());
        }
        if state.sessions.len() >= 16 {
            return Err("terminal.session_limit".into());
        }
        state.next = state.next.checked_add(1).ok_or("terminal.id_exhausted")?;
        let session = Session::start(state.next, options, owner, command)?;
        let result = Opened {
            id: session.id,
            pid: session.pid,
            resumed: false,
        };
        state.sessions.insert(session.id, Arc::new(session));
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
        // Serialize teardown with reopen-by-key.
        let mut state = lock(&self.state);
        let session = state.sessions.get(&id).ok_or("terminal.session_missing")?;
        session.close()?;
        let result = session.read(u64::MAX);
        state.sessions.remove(&id);
        result
    }
    pub fn close_all(&self) -> Result<(), String> {
        let mut state = lock(&self.state);
        let mut errors = Vec::new();
        state.sessions.retain(|_, session| match session.close() {
            Ok(()) => false,
            Err(e) => {
                errors.push(e);
                true
            }
        });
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
