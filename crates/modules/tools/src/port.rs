//! PortKill, owned by the desktop toolbox. A port read can never send a signal.
//! A stop is a separate, explicitly confirmed selection from this tool's snapshot.
use super::*;
use flyenv_platform::command::check_active;
use flyenv_terminal::{Opened, TerminalManager};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

#[cfg(unix)]
#[path = "port/unix.rs"]
mod os;
#[cfg(windows)]
#[path = "port/windows.rs"]
mod os;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Query {
    port: String,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
struct Row {
    pid: u32,
    ppid: u32,
    user: String,
    command: String,
    #[serde(skip)]
    created: String,
}

#[derive(Serialize)]
pub(super) struct Snapshot {
    id: u32,
    rows: Vec<Row>,
}

#[derive(Default)]
struct Selection {
    id: u32,
    pids: HashSet<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Stop {
    id: u32,
    pids: Vec<u32>,
    confirmed: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[cfg_attr(not(unix), allow(dead_code))]
pub(super) struct Sudo {
    stop: Stop,
    cols: u16,
    rows: u16,
    resume_only: bool,
}

#[derive(Default)]
pub(super) struct Ports {
    selection: Mutex<Selection>,
    pub(super) terminal: Option<Arc<TerminalManager>>,
}

fn port_number(port: &str) -> Result<u16> {
    if (1..=5).contains(&port.len())
        && port.bytes().all(|b| b.is_ascii_digit())
        && let Ok(n @ 1..) = port.parse::<u16>()
    {
        return Ok(n);
    }
    Err(Error::new("argument", "Invalid port"))
}

fn invalid() -> Error {
    Error::new("portQuery", "Invalid process query response")
}

// ProcessSnapshot.ts visits each root before its descendants, skipping old
// children of a reused PID. Build the adjacency list once for all owners.
fn process_tree(roots: &[u32], list: &[Row]) -> Vec<Row> {
    let by_pid: HashMap<_, _> = list.iter().map(|row| (row.pid, row)).collect();
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    for row in list {
        if let Some(parent) = by_pid.get(&row.ppid)
            && !row.created.is_empty()
            && !parent.created.is_empty()
            && row.created < parent.created
        {
            continue;
        }
        children.entry(row.ppid).or_default().push(row.pid);
    }
    let mut seen = HashSet::new();
    let mut result = vec![];
    let mut stack: Vec<_> = roots.iter().copied().rev().collect();
    while let Some(pid) = stack.pop() {
        if let Some(&row) = by_pid.get(&pid)
            && seen.insert(pid)
        {
            result.push(row.clone());
            if let Some(next) = children.get(&pid) {
                stack.extend(next.iter().rev().copied());
            }
        }
    }
    result
}

impl Ports {
    pub(super) fn query(&self, input: Query) -> Result<Snapshot> {
        check_active()?;
        let port = port_number(&input.port)?;
        let roots = os::owners(port)?;
        let rows = if roots.is_empty() {
            vec![]
        } else {
            process_tree(&roots, &os::list()?)
        };
        self.publish(rows)
    }

    fn publish(&self, rows: Vec<Row>) -> Result<Snapshot> {
        let mut selection = lock(&self.selection)?;
        selection.id = selection.id.wrapping_add(1).max(1);
        selection.pids = rows.iter().map(|row| row.pid).collect();
        Ok(Snapshot {
            id: selection.id,
            rows,
        })
    }

    fn targets(&self, request: &Stop) -> Result<Vec<u32>> {
        check_active()?;
        let selection = lock(&self.selection)?;
        if !request.confirmed
            || request.id == 0
            || request.id != selection.id
            || request.pids.is_empty()
            || request.pids.iter().any(|pid| !selection.pids.contains(pid))
        {
            return Err(Error::new(
                "argument",
                "Confirm the current process selection",
            ));
        }
        let mut seen = HashSet::new();
        Ok(request
            .pids
            .iter()
            .copied()
            .filter(|pid| seen.insert(*pid))
            .collect())
    }

    pub(super) fn stop(&self, request: Stop) -> Result<bool> {
        let pids = self.targets(&request)?;
        os::stop(&pids)?;
        Ok(true)
    }

    #[cfg(unix)]
    pub(super) fn sudo(&self, input: Sudo) -> Result<Opened> {
        use flyenv_terminal::{CommandSpec, OpenMode, Program, SessionOptions};
        let terminal = self
            .terminal
            .as_ref()
            .ok_or_else(|| Error::new("terminal", "No terminal available"))?;
        let failure = |e: String| Error::new("terminal", e);
        let options = SessionOptions {
            namespace: Some("tools".into()),
            key: "port-kill".into(),
            cols: input.cols,
            rows: input.rows,
            mode: if input.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        };
        if !input.stop.confirmed || input.stop.pids.is_empty() {
            return Err(Error::new(
                "argument",
                "Confirm the current process selection",
            ));
        }
        let mut signature = input.stop.pids.clone();
        signature.sort_unstable();
        signature.dedup();
        let owner = format!("tools.portKill.{}.{signature:?}", input.stop.id);
        if let Some(session) = terminal.existing(&options, &owner).map_err(failure)? {
            return Ok(session);
        }
        if input.resume_only {
            return Err(failure("terminal.session_missing".into()));
        }
        let pids = self.targets(&input.stop)?;
        if pids.iter().any(|pid| !(2..=i32::MAX as u32).contains(pid)) {
            return Err(Error::new("argument", "No valid process IDs"));
        }
        // Unlike a service stop, sudo is a separate terminal selected by the
        // user. Never send these PIDs to the system's privileged Helper.
        let mut args = vec!["/bin/kill".into(), "-9".into(), "--".into()];
        args.extend(pids.iter().map(u32::to_string));
        let command = CommandSpec {
            program: Program::Executable {
                path: "/usr/bin/sudo".into(),
                args,
            },
            cwd: Some("/".into()),
            ..Default::default()
        };
        terminal
            .reserve_interactive(options, &owner, command)
            .map_err(failure)?
            .launch(|| check_active().map_err(|e| e.to_string()))
            .map_err(failure)
    }

    #[cfg(not(unix))]
    pub(super) fn sudo(&self, _: Sudo) -> Result<Opened> {
        Err(Error::new("platform", "sudo requires Unix"))
    }
}

#[cfg(test)]
#[path = "port/tests.rs"]
mod tests;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct History {
    value: Option<String>,
}

impl Tools {
    pub(super) fn history(&self, input: History) -> Result<Vec<String>> {
        use flyenv_shared::preferences;
        const FILE: &str = "flyenv-search-history-key.json";
        let _guard = lock(&self.files)?;
        if self.owner.path.join(FILE).is_symlink() {
            return Err(Error::new("tools", "Invalid search history file"));
        }
        let mut items: Vec<String> =
            preferences::read(&self.owner.path, FILE).map_err(|e| Error::new("tools", e))?;
        if let Some(key) = input.value.filter(|key| !key.is_empty()) {
            items.retain(|v| v != &key);
            items.insert(0, key);
            items.truncate(10);
            preferences::write(&self.owner.path, FILE, &items)
                .map_err(|e| Error::new("tools", e))?;
        }
        Ok(items)
    }
}
