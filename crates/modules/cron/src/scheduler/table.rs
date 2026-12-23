use super::{SystemTask, conflict, quote};
use crate::{expression::Expression, store::valid_id};
use chrono::Local;
use flyenv_shared::Result;
use sha1::{Digest, Sha1};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

const START: &str = "# FlyEnv Cron Start ";
const END: &str = "# FlyEnv Cron End ";

#[derive(Clone)]
pub(super) struct Block {
    pub range: std::ops::Range<usize>,
    pub script: PathBuf,
}
pub(super) struct Table<'a> {
    source: &'a str,
    lines: Vec<(usize, &'a str)>,
}
fn fields(line: &str) -> Option<(&str, &str)> {
    let text = line.trim();
    if text.is_empty() || text.starts_with('#') {
        return None;
    }
    if let Some((key, _)) = text.split_once('=') {
        let key = key.trim_end();
        if !key.is_empty()
            && key
                .bytes()
                .enumerate()
                .all(|(i, c)| c == b'_' || c.is_ascii_alphabetic() || (i > 0 && c.is_ascii_digit()))
        {
            return None;
        }
    }
    let count = if text.starts_with('@') { 1 } else { 5 };
    let mut rest = text;
    for _ in 0..count {
        let n = rest.find(char::is_whitespace)?;
        rest = rest[n..].trim_start();
    }
    (!rest.is_empty()).then(|| (text[..text.len() - rest.len()].trim_end(), rest))
}
fn next(schedule: &str) -> u64 {
    let normalized = match schedule {
        "@yearly" | "@annually" => "0 0 1 1 *",
        "@monthly" => "0 0 1 * *",
        "@weekly" => "0 0 * * 0",
        "@daily" | "@midnight" => "0 0 * * *",
        "@hourly" => "0 * * * *",
        s => s,
    };
    Expression::parse(normalized)
        .ok()
        .and_then(|e| e.next(&Local::now()))
        .and_then(|t| t.timestamp_millis().try_into().ok())
        .unwrap_or(0)
}

pub(super) fn cron_command(script: &Path) -> Result<String> {
    let path = script.to_str().ok_or_else(conflict)?;
    if path.contains(['\n', '\r']) {
        return Err(conflict());
    }
    Ok(format!(
        "{} >/dev/null 2>&1",
        quote(path).replace('%', "\\%")
    ))
}

impl<'a> Table<'a> {
    pub fn parse(source: &'a str) -> Self {
        let mut offset = 0;
        let lines = source
            .split_inclusive('\n')
            .map(|s| {
                let start = offset;
                offset += s.len();
                (start, s)
            })
            .collect();
        Self { source, lines }
    }
    fn block(&self, index: usize, directory: &Path) -> Option<(&'a str, Block)> {
        let id = self.lines.get(index)?.1.trim().strip_prefix(START)?;
        if !valid_id(id) || self.lines.get(index + 2)?.1.trim() != format!("{END}{id}") {
            return None;
        }
        let (_, command) = fields(self.lines[index + 1].1)?;
        let legacy = directory.join(format!("{id}.sh"));
        let script = if command == cron_command(&legacy).ok()? {
            legacy
        } else {
            // Only accept the exact renderer for this app root, ASCII id and content revision.
            let sample =
                cron_command(&directory.join(format!("{id}-{}.sh", "0".repeat(64)))).ok()?;
            let start = sample.rfind(&"0".repeat(64))?;
            let token = command.get(start..start + 64)?;
            if !token
                .bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
            {
                return None;
            }
            let path = directory.join(format!("{id}-{token}.sh"));
            if command != cron_command(&path).ok()? {
                return None;
            }
            path
        };
        let last = self.lines[index + 2];
        Some((
            id,
            Block {
                range: self.lines[index].0..last.0 + last.1.len(),
                script,
            },
        ))
    }
    pub fn owned(&self, id: &str, directory: &Path) -> Result<Option<Block>> {
        let mut starts = 0;
        let mut ends = 0;
        let mut found = None;
        for (index, (_, line)) in self.lines.iter().enumerate() {
            let line = line.trim();
            if line.strip_prefix(START) == Some(id) {
                starts += 1;
                found = self.block(index, directory).map(|(_, block)| block);
            }
            if line.strip_prefix(END) == Some(id) {
                ends += 1;
            }
        }
        match (starts, ends, found) {
            (0, 0, None) => Ok(None),
            (1, 1, Some(block)) => Ok(Some(block)),
            _ => Err(conflict()),
        }
    }
    pub fn rewrite(&self, old: Option<&Block>, new: Option<(&str, &str, &Path)>) -> Result<String> {
        let mut out = self.source.to_owned();
        let block = if let Some((id, schedule, script)) = new {
            format!(
                "{START}{id}\n{schedule} {}\n{END}{id}\n",
                cron_command(script)?
            )
        } else {
            String::new()
        };
        if let Some(old) = old {
            out.replace_range(old.range.clone(), &block);
        } else if !block.is_empty() {
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(&block);
        }
        Ok(out)
    }
    pub fn list(&self, directory: &Path) -> Vec<SystemTask> {
        let mut result = Vec::new();
        let mut counters = HashMap::new();
        let mut index = 0;
        while index < self.lines.len() {
            let line = self.lines[index].1.trim();
            if let Some((id, _)) = self.block(index, directory) {
                let raw = self.lines[index + 1].1.trim();
                let Some((schedule, command)) = fields(raw) else {
                    index += 1;
                    continue;
                };
                result.push(SystemTask {
                    platform: "unix",
                    state: "Enabled",
                    enabled: true,
                    id: format!("flyenv:{id}"),
                    name: format!("FlyEnv-Cron-{id}"),
                    full_name: format!("FlyEnv-Cron-{id}"),
                    schedule: schedule.into(),
                    command: command.into(),
                    is_fly_env: true,
                    job_id: Some(id.into()),
                    next_run_time: next(schedule),
                    raw: raw.into(),
                });
                index += 3;
                continue;
            }
            if let Some((schedule, command)) = fields(line) {
                let occurrence = counters.entry(line).or_insert(0usize);
                let hash = format!("{:x}", Sha1::digest(line.as_bytes()));
                result.push(SystemTask {
                    platform: "unix",
                    state: "Enabled",
                    enabled: true,
                    id: format!("line:{}:{occurrence}", &hash[..16]),
                    name: command.chars().take(80).collect(),
                    full_name: format!("crontab:{}", index + 1),
                    schedule: schedule.into(),
                    command: command.into(),
                    is_fly_env: false,
                    job_id: None,
                    next_run_time: next(schedule),
                    raw: line.into(),
                });
                *occurrence += 1;
            }
            index += 1;
        }
        result
    }
}
