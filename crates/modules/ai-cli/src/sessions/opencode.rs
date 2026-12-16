use super::super::discovery;
use super::{Client, Error, Paths, Record, Result, Session, invalid, iso};
use flyenv_platform::command::catalog_output;
use serde_json::Value;
use std::{process::Command, time::Duration};

fn run(paths: &Paths, args: &[&str]) -> Result<Vec<u8>> {
    let executable = discovery::command(Client::OpenCode, paths)?;
    let mut command = Command::new(executable);
    command.current_dir(&paths.home).args(args);
    if paths.fixture {
        command
            .env_clear()
            .env("HOME", &paths.home)
            .env("PATH", "/usr/bin:/bin")
            .env("OPENCODE_CONFIG_DIR", &paths.config)
            .env("XDG_DATA_HOME", paths.home.join(".local/share"));
    }
    let timeout = Duration::from_secs(25);
    let output = if paths.fixture {
        flyenv_platform::command::isolated_output(&mut command, timeout, || Ok(()))?
    } else {
        command.envs(crate::terminal::environment(paths)?);
        catalog_output(&mut command, timeout)?
    };
    if !output.status.success() {
        return Err(Error::new(
            "sessionCommand",
            "OpenCode session operation failed",
        ));
    }
    Ok(output.stdout)
}

fn parse(bytes: &[u8]) -> Result<Vec<Record>> {
    let Some(start) = bytes.iter().position(|b| matches!(b, b'[' | b'{')) else {
        return Ok(Vec::new());
    };
    let data: Value = serde_json::from_slice(&bytes[start..]).map_err(|_| invalid())?;
    let Some(rows) = data.as_array() else {
        return Ok(Vec::new());
    };
    let mut records = Vec::new();
    for entry in rows {
        let Some(id) = entry["id"].as_str() else {
            continue;
        };
        let t = if entry["updated"].is_null() {
            &entry["created"]
        } else {
            &entry["updated"]
        };
        let date = t
            .as_i64()
            .or_else(|| t.as_str()?.parse().ok())
            .filter(|&n| n != 0)
            .and_then(chrono::DateTime::from_timestamp_millis);
        let row = Session {
            id: id.into(),
            title: entry["title"].as_str().unwrap_or(id).into(),
            work_dir: entry["directory"].as_str().unwrap_or_default().into(),
            updated_at: date.map(iso).unwrap_or_default(),
            last_prompt: String::new(),
        };
        records.push(Record { row, source: None });
    }
    Ok(records)
}

pub(super) fn scan(paths: &Paths) -> Result<Vec<Record>> {
    match run(paths, &["session", "list", "--format", "json"]) {
        Ok(bytes) => parse(&bytes),
        Err(e) if e.code == "missing" => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

pub(super) fn delete(paths: &Paths, id: &str) -> Result<()> {
    run(paths, &["session", "delete", id]).map(|_| ())
}
