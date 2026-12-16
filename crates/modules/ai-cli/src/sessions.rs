//! macOS session adapters. The parent serializes each list, delete or launch preparation
//! for its client. The renderer never supplies a file path for deletion.
mod database;
mod files;
mod opencode;
#[cfg(test)]
mod tests;

use super::{Client, paths::Paths};
use chrono::{DateTime, NaiveDateTime, SecondsFormat, Utc};
use flyenv_platform::command::check_active;
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
};

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Session {
    pub id: String,
    pub title: String,
    pub last_prompt: String,
    pub work_dir: String,
    pub updated_at: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Delete {
    pub ids: Vec<String>,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub(super) struct Deleted {
    pub deleted_ids: Vec<String>,
    pub failed_ids: Vec<String>,
    pub cleanup_failed_ids: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Mode {
    New,
    Last,
    Resume,
    Export,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Launch {
    pub mode: Mode,
    pub id: String,
    pub work_dir: String,
}

pub(super) struct Prepared {
    pub cwd: PathBuf,
    pub args: Vec<String>,
}

struct Record {
    row: Session,
    // Only populated from provider-owned enumeration, never from a request.
    source: Option<files::Target>,
}

fn invalid() -> Error {
    Error::new(
        "session",
        "Session missing or changed. Refresh the session list.",
    )
}

fn safe_id(id: &str) -> bool {
    !id.trim().is_empty()
        && !matches!(id, "." | "..")
        && !id.starts_with('-')
        && !id.contains(['/', '\\'])
        && !id.chars().any(char::is_control)
}

fn iso(time: DateTime<Utc>) -> String {
    time.to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn millis(value: &str) -> Option<i64> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|d| d.timestamp_millis())
        .or_else(|| {
            NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S%.f")
                .ok()
                .map(|d| d.and_utc().timestamp_millis())
        })
}

// Match String.slice's UTF-16 limit without emitting a broken surrogate.
fn clip(s: &str, max: usize) -> String {
    let mut left = max;
    s.chars()
        .take_while(|c| {
            if let Some(next) = left.checked_sub(c.len_utf16()) {
                left = next;
                true
            } else {
                false
            }
        })
        .collect()
}

fn scan(client: Client, paths: &Paths) -> Result<Vec<Record>> {
    check_active()?;
    let rows = match client {
        Client::OpenCode => opencode::scan(paths)?,
        Client::CopilotCli => database::copilot(paths)?,
        Client::Antigravity => database::antigravity(paths)?,
        _ => files::scan(client, paths)?,
    };
    check_active()?;
    Ok(rows)
}

// 08b3b5e7: preserve insertion order on ties, prefer the newest *valid* timestamp.
fn preferred(rows: Vec<Record>, sort: bool) -> Vec<Record> {
    let mut positions = HashMap::<String, usize>::new();
    let mut result = Vec::<(Option<i64>, Record)>::new();
    for record in rows {
        let row = &record.row;
        if !safe_id(&row.id) {
            continue;
        }
        let timestamp = millis(&row.updated_at);
        if let Some(&i) = positions.get(&row.id) {
            if timestamp > result[i].0 {
                result[i] = (timestamp, record);
            }
        } else {
            positions.insert(row.id.clone(), result.len());
            result.push((timestamp, record));
        }
    }
    if sort {
        result.sort_by_key(|(date, _)| std::cmp::Reverse(*date));
    }
    result.into_iter().map(|(_, s)| s).collect()
}

fn dedupe(rows: Vec<Record>, sort: bool) -> Vec<Session> {
    preferred(rows, sort)
        .into_iter()
        .map(|record| record.row)
        .collect()
}

pub(super) fn list(client: Client, paths: &Paths) -> Result<Vec<Session>> {
    Ok(dedupe(scan(client, paths)?, client != Client::CopilotCli))
}

pub(super) fn delete(client: Client, paths: &Paths, request: Delete) -> Result<Deleted> {
    let mut seen = HashSet::new();
    let ids: Vec<_> = request
        .ids
        .into_iter()
        .filter(|id| seen.insert(id.clone()))
        .collect();
    let mut result = Deleted::default();
    if ids.is_empty() {
        return Ok(result);
    }
    let mut matched = HashMap::<String, Vec<files::Target>>::new();
    let rows = scan(client, paths)?;
    // Kimi removes just one bucket. Choose it with the same timestamp and tie
    // rules as the row shown in the list, never by directory order alone.
    let rows = if client == Client::Kimi {
        preferred(rows, false)
    } else {
        rows
    };
    for record in rows {
        if safe_id(&record.row.id) && seen.contains(&record.row.id) {
            let targets = matched.entry(record.row.id).or_default();
            targets.extend(record.source);
        }
    }
    // Each ID has an independent outcome. Cancellation must not lose previous receipts.
    for id in ids {
        let removed = matched.remove(&id).is_some_and(|targets| {
            if check_active().is_err() {
                return false;
            }
            match client {
                Client::OpenCode => opencode::delete(paths, &id).is_ok(),
                // A duplicate index entry cannot authorize removing another folder.
                Client::Kimi => targets
                    .into_iter()
                    .next()
                    .is_some_and(|target| target.remove(client).is_ok()),
                Client::CopilotCli => targets.first().is_some_and(|target| {
                    match database::delete_copilot(paths, &id, target) {
                        Ok(database::Removal::Complete) => true,
                        Ok(database::Removal::CleanupFailed) => {
                            result.cleanup_failed_ids.push(id.clone());
                            true
                        }
                        Err(_) => false,
                    }
                }),
                _ => {
                    !targets.is_empty()
                        && targets
                            .into_iter()
                            .all(|target| target.remove(client).is_ok())
                }
            }
        });
        if removed {
            result.deleted_ids.push(id)
        } else {
            result.failed_ids.push(id)
        }
    }
    Ok(result)
}

pub(super) fn prepare(client: Client, paths: &Paths, request: Launch) -> Result<Prepared> {
    let Launch { mode, id, work_dir } = request;
    let group = matches!(mode, Mode::New | Mode::Last);
    if (group && !id.is_empty())
        || (!group && !safe_id(&id))
        || (mode == Mode::Export && client != Client::Kimi)
    {
        return Err(invalid());
    }
    let valid = list(client, paths)?.iter().any(|row| {
        (group || row.id == id)
            && (row.work_dir == work_dir || (work_dir == "Unknown" && row.work_dir.is_empty()))
    });
    if !valid {
        return Err(invalid());
    }
    let cwd = if work_dir.is_empty() || work_dir == "Unknown" || mode == Mode::Export {
        paths.home.clone()
    } else {
        PathBuf::from(work_dir)
    };
    if !cwd.is_absolute()
        || cwd
            .as_os_str()
            .as_encoded_bytes()
            .iter()
            .any(|b| b.is_ascii_control())
        || !cwd.is_dir()
        || (paths.fixture && !cwd.canonicalize()?.starts_with(&paths.home))
    {
        return Err(invalid());
    }
    let args = match mode {
        Mode::New => vec![],
        Mode::Last if client == Client::Codex => vec!["resume".into(), "--last".into()],
        Mode::Last => vec!["--continue".into()],
        Mode::Export => vec!["export".into(), id],
        Mode::Resume => match client {
            Client::ClaudeCode => vec!["--resume".into(), id],
            Client::Codex => vec!["resume".into(), id],
            Client::Kimi | Client::OpenCode => vec!["--session".into(), id],
            Client::Antigravity => vec!["--conversation".into(), id],
            Client::CopilotCli => vec![format!("--resume={id}")],
        },
    };
    Ok(Prepared { cwd, args })
}
