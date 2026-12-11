//! Explicit user-crontab reconciliation. Opening the application performs no scheduling operation.
mod table;
mod transport;
mod wrapper;
use crate::{
    expression::portable_schedule,
    store::{Job, valid_id},
};
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use table::Table;
use transport::Transport;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SystemTask {
    pub platform: &'static str,
    pub state: &'static str,
    pub enabled: bool,
    pub id: String,
    pub name: String,
    pub full_name: String,
    pub schedule: String,
    pub command: String,
    pub is_fly_env: bool,
    pub job_id: Option<String>,
    pub next_run_time: u64,
    pub raw: String,
}
#[derive(Serialize)]
pub(crate) struct SystemTasks {
    pub revision: String,
    pub tasks: Vec<SystemTask>,
}
pub(crate) struct UnixScheduler {
    transport: Transport,
    lock_dir: PathBuf,
}
fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}
fn references(tab: &str, path: &std::path::Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| tab.contains(name))
}
fn conflict() -> Error {
    Error::new(
        "schedulerConflict",
        "The crontab changed or the marked job belongs to another installation. Refresh and review the schedule.",
    )
}
fn unresolved() -> Error {
    Error::new(
        "schedulerUnknown",
        "The final crontab could not be verified. The wrapper was retained. Refresh the system tasks before retrying.",
    )
}
impl UnixScheduler {
    pub(crate) fn system() -> Self {
        Self {
            transport: Transport::system(),
            lock_dir: std::env::temp_dir(),
        }
    }
    pub(crate) fn list(&self, owner: &ManagedDirectory) -> Result<SystemTasks> {
        let before = self.transport.read()?;
        Ok(SystemTasks {
            revision: format!("{:x}", Sha256::digest(before.as_bytes())),
            tasks: Table::parse(&before).list(&owner.path.join("tasks")),
        })
    }
    /// Persist includes the caller's optimistic catalog revision. It runs once only after the
    /// crontab has been confirmed. A write with an unknown result retains any referenced script.
    pub(crate) fn change(
        &self,
        owner: &ManagedDirectory,
        id: &str,
        desired: Option<&Job>,
        persist: impl FnOnce() -> Result<()>,
    ) -> Result<Option<String>> {
        if !valid_id(id) || desired.is_some_and(|job| job.id != id) {
            return Err(Error::new("argument", "Invalid job identity"));
        }
        let job = desired.filter(|job| job.draft.enabled);
        if let Some(job) = job {
            if job.draft.schedule.contains(['\r', '\n']) {
                return Err(Error::new(
                    "cronSchedule",
                    "A scheduled expression must fit on one line",
                ));
            }
            portable_schedule(&job.draft.schedule)?;
        }
        let _lease = transport::account_lock(&self.lock_dir)?;
        let before = self.transport.read()?;
        let table = Table::parse(&before);
        let directory = owner.path.join("tasks");
        let old = table.owned(id, &directory)?;
        if let Some(old) = &old
            && !wrapper::owned_contents(owner, id, &old.script)?
        {
            return Err(Error::new(
                "cronWrapper",
                "The registered wrapper has been replaced. It was preserved.",
            ));
        }
        let new = job.map(|job| wrapper::stage(owner, job)).transpose()?;
        let next = table.rewrite(
            old.as_ref(),
            job.zip(new.as_ref())
                .map(|(job, file)| (id, job.draft.schedule.as_str(), file.path.as_path())),
        )?;
        let discard_new = || -> Result<()> {
            if let Some(file) = &new
                && file.created
                && old.as_ref().is_none_or(|o| o.script != file.path)
            {
                wrapper::retire(owner, &file.path)?;
            }
            Ok(())
        };
        if before != next {
            let installation = self.transport.install(&owner.path, &before, &next);
            let observed = self.transport.read().map_err(|_| unresolved())?;
            if observed != next {
                if installation
                    .as_ref()
                    .is_err_and(|e| e.code == "schedulerConflict")
                {
                    if new
                        .as_ref()
                        .is_none_or(|file| !references(&observed, &file.path))
                    {
                        discard_new()?;
                    }
                    return Err(conflict());
                }
                if observed == before {
                    discard_new()?;
                    return Err(installation.err().unwrap_or_else(unresolved));
                }
                // Another process may already have consumed the new wrapper. Never overwrite it
                // or its crontab based on an indeterminate command/observation.
                return Err(unresolved());
            }
            // A command may publish, then fail to send its success response. Its exact snapshot
            // is authoritative, so persistence can continue without dispatching it twice.
        }
        match persist() {
            Ok(()) => (),
            Err(error) => {
                if before != next {
                    let _rollback = self.transport.install(&owner.path, &next, &before);
                    // The command can fail after publishing, including when undoing a change.
                    if self.transport.read().map_err(|_| unresolved())? != before {
                        return Err(unresolved());
                    }
                }
                discard_new()?;
                return Err(error);
            }
        };
        if let Some(previous) = old
            && new.as_ref().is_none_or(|new| new.path != previous.script)
            && !references(&next, &previous.script)
        {
            let retired = wrapper::owned_contents(owner, id, &previous.script).and_then(|owned| {
                if owned {
                    wrapper::retire(owner, &previous.script)
                } else {
                    Err(conflict())
                }
            });
            if retired.is_err() {
                return Ok(Some("The task and crontab were saved, but the previous wrapper could not be removed.".into()));
            }
        }
        Ok(None)
    }
}
#[cfg(test)]
mod tests;
