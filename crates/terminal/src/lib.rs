//! Native pseudo-terminal sessions, independent of the lifetime of a UI panel.
mod command;
mod output;
mod session;

use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex},
};

use command::{Action, Open};
use serde::Deserialize;
use serde_json::{Value, json};
use session::{Session, lock};

#[derive(Default)]
struct Registry {
    next: u64,
    sessions: HashMap<u64, Arc<Session>>,
}

static SESSIONS: LazyLock<Mutex<Registry>> = LazyLock::new(Mutex::default);

#[derive(Deserialize)]
struct Request {
    id: u64,
    #[serde(default)]
    after: u64,
    #[serde(default)]
    data: String,
    cols: Option<u16>,
    rows: Option<u16>,
}

/// Dispatch a terminal operation from the host's blocking-worker pool.
pub fn dispatch(action: &str, args: Value) -> Result<Value, String> {
    if action == "terminal.closeAll" {
        let mut state = lock(&SESSIONS);
        let mut errors = Vec::new();
        state.sessions.retain(|_, session| match session.close() {
            Ok(()) => false,
            Err(e) => {
                errors.push(e);
                true
            }
        });
        if !errors.is_empty() {
            return Err(errors.join("\n"));
        }
        return Ok(Value::Null);
    }
    if action == "terminal.open" {
        return open(serde_json::from_value(args).map_err(|e| e.to_string())?);
    }
    let req: Request = serde_json::from_value(args).map_err(|e| e.to_string())?;
    if action == "terminal.close" {
        // Serialize close with reopen-by-key, so open never returns an id
        // whose close has already started.
        let mut state = lock(&SESSIONS);
        let session = state
            .sessions
            .get(&req.id)
            .ok_or("terminal.session_missing")?;
        session.close()?;
        let result = session.read(u64::MAX);
        state.sessions.remove(&req.id);
        return result;
    }
    let session = lock(&SESSIONS)
        .sessions
        .get(&req.id)
        .cloned()
        .ok_or_else(|| String::from("terminal.session_missing"))?;
    match action {
        "terminal.read" => return session.read(req.after),
        "terminal.write" => session.write(&req.data)?,
        "terminal.resize" => {
            let cols = req.cols.ok_or("terminal.invalid_size")?;
            let rows = req.rows.ok_or("terminal.invalid_size")?;
            session.resize(cols, rows)?;
        }
        _ => return Err("terminal.unknown_action".into()),
    }
    Ok(Value::Null)
}

fn open(request: Open) -> Result<Value, String> {
    if request.key.is_empty() || request.key.len() > 128 {
        return Err("terminal.invalid_session_key".into());
    }
    let mut state = lock(&SESSIONS);
    if let Some(existing) = state.sessions.values().find(|s| s.key == request.key) {
        if existing.action != request.action {
            return Err("terminal.session_action_mismatch".into());
        }
        return Ok(json!({"id":existing.id, "pid":existing.pid, "resumed":true}));
    }
    if request.resume_only {
        return Err("terminal.session_missing".into());
    }
    if matches!(request.action, Action::Install | Action::Uninstall) {
        for session in state.sessions.values() {
            if matches!(session.action, Action::Install | Action::Uninstall) && session.running()? {
                return Err("terminal.brew_busy".into());
            }
        }
    }
    if state.sessions.len() >= 16 {
        return Err("terminal.session_limit".into());
    }
    state.next = state.next.checked_add(1).ok_or("terminal.id_exhausted")?;
    let session = Session::start(state.next, request)?;
    let result = json!({"id":session.id, "pid":session.pid, "resumed":false});
    state.sessions.insert(session.id, Arc::new(session));
    Ok(result)
}
