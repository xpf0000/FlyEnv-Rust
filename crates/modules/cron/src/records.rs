use super::store::{Job, Scope, create_id, now, valid_id};
use base64::{Engine, engine::general_purpose::STANDARD};
use flyenv_core::files;
use flyenv_platform::command::command_output;
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    fs::{File, OpenOptions},
    io::{BufRead, BufReader, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

const LOG_TAIL: u64 = 32 * 1024 * 1024;
pub(crate) const RUN_LIMIT: usize = 50;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RunRecord {
    id: String,
    job_id: String,
    pub host_id: Option<crate::host_id::HostId>,
    scope: Option<Scope>,
    started_at: u64,
    pub finished_at: u64,
    duration: u64,
    pub exit_code: i32,
    pub output: Option<String>,
    pub error: Option<String>,
    pub record_error: Option<String>,
    #[serde(skip_serializing)]
    output_base64: Option<String>,
    #[serde(skip_serializing)]
    error_base64: Option<String>,
}

fn run_file(owner: &ManagedDirectory, id: &str) -> Result<PathBuf> {
    if !valid_id(id) {
        return Err(Error::new("argument", "Invalid job identity"));
    }
    let directory = owner.create_subdirectory(Path::new("runs"))?;
    let path = directory.join(format!("{id}.jsonl"));
    if path.is_symlink() || path.try_exists()? {
        files::checked_private_file(&path, &owner.path)
    } else {
        Ok(path)
    }
}

fn decode(value: Option<&str>) -> String {
    value
        .and_then(|encoded| STANDARD.decode(encoded).ok())
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default()
}

pub(crate) fn read(owner: &ManagedDirectory, id: &str, limit: usize) -> Result<Vec<RunRecord>> {
    let path = run_file(owner, id)?;
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let offset = file.metadata()?.len().saturating_sub(LOG_TAIL);
    file.seek(SeekFrom::Start(offset))?;
    let mut lines = BufReader::new(file.take(LOG_TAIL)).lines();
    if offset > 0 {
        let _ = lines.next();
    }
    let mut tail = VecDeque::with_capacity(limit);
    for line in lines {
        let line = line?;
        if !line.trim().is_empty() {
            if tail.len() == limit {
                tail.pop_front();
            }
            tail.push_back(line);
        }
    }
    let mut records = Vec::with_capacity(tail.len());
    for line in tail {
        let Ok(mut record) = serde_json::from_str::<RunRecord>(&line) else {
            continue;
        };
        if record.job_id != id {
            continue;
        }
        if record.output.is_none() {
            record.output = Some(decode(record.output_base64.as_deref()));
        }
        if record.error.is_none() {
            record.error = Some(decode(record.error_base64.as_deref()));
        }
        records.push(record);
    }
    Ok(records)
}

pub(crate) fn append(owner: &ManagedDirectory, job: &Job, record: &RunRecord) -> Result<()> {
    let path = run_file(owner, &job.id)?;
    let mut options = OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let mut file = options.open(&path)?;
    files::checked_private_file(&path, &owner.path)?;
    let mut line = serde_json::to_vec(record).map_err(|error| Error::new("cronRecord", error))?;
    line.push(b'\n');
    file.write_all(&line)?;
    file.sync_data()?;
    Ok(())
}

pub(crate) fn run(owner: &ManagedDirectory, job: &Job) -> Result<RunRecord> {
    let started_at = now();
    let start = Instant::now();
    let home =
        std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
    let directory = job
        .draft
        .work_dir
        .as_deref()
        .filter(|value| value.is_dir())
        .or_else(|| home.as_deref().filter(|value| value.is_dir()))
        .unwrap_or(&owner.path);
    let mut command = shell_command(&job.draft.command);
    command.current_dir(directory);
    let (output, error, exit_code) = match command_output(&mut command, Duration::from_secs(60)) {
        Ok(result) => (
            String::from_utf8_lossy(&result.stdout).into_owned(),
            String::from_utf8_lossy(&result.stderr).into_owned(),
            result.status.code().unwrap_or(1),
        ),
        Err(error) => (String::new(), error.to_string(), 1),
    };
    Ok(RunRecord {
        id: create_id()?,
        job_id: job.id.clone(),
        host_id: job.host_id.clone(),
        scope: job.scope,
        started_at,
        finished_at: now(),
        duration: start.elapsed().as_millis() as u64,
        exit_code,
        output: Some(output),
        error: Some(error),
        record_error: None,
        output_base64: None,
        error_base64: None,
    })
}

fn shell_command(script: &str) -> Command {
    if cfg!(windows) {
        let shell = std::env::var_os("ComSpec")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute() && path.is_file())
            .unwrap_or_else(|| PathBuf::from("cmd.exe"));
        let mut command = Command::new(shell);
        command.args(["/d", "/c", script]);
        command
    } else {
        let shell = std::env::var_os("SHELL")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute() && path.is_file())
            .unwrap_or_else(|| {
                PathBuf::from(if cfg!(target_os = "macos") {
                    "/bin/zsh"
                } else {
                    "/bin/bash"
                })
            });
        let mut command = Command::new(shell);
        command.args(["-c", script]);
        command
    }
}
