//! The original per-site JSON format, with revision checks around edits.
use crate::expression::Expression;
use crate::host_id::HostId;
use chrono::{Local, Utc};
use flyenv_core::files;
use flyenv_shared::{Error, Result, managed::ManagedDirectory, wire::MAX_INTEGER};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Write,
    path::PathBuf,
};

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Scope {
    Global,
    Host,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Draft {
    pub name: String,
    pub command: String,
    pub schedule: String,
    pub enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work_dir: Option<PathBuf>,
}

impl Draft {
    pub fn prepare(mut self) -> Result<Self> {
        self.name = self.name.trim().to_owned();
        self.schedule = self.schedule.trim().to_owned();
        if self.name.is_empty()
            || self.name.len() > 256
            || self.command.trim().is_empty()
            || self.command.len() > 64 * 1024
            || self.command.contains('\0')
            || self.schedule.len() > 4096
        {
            return Err(Error::new(
                "argument",
                "A valid job name, command, and schedule are required",
            ));
        }
        if let Some(path) = &self.work_dir
            && !path.as_os_str().is_empty()
            && !path.is_absolute()
        {
            return Err(Error::new("argument", "Use an absolute work directory"));
        }
        self.work_dir = self.work_dir.filter(|path| !path.as_os_str().is_empty());
        Expression::parse(&self.schedule)?;
        Ok(self)
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Job {
    pub id: String,
    pub created_at: u64,
    pub updated_at: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_id: Option<HostId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<Scope>,
    #[serde(flatten)]
    pub draft: Draft,
    #[serde(flatten)]
    pub properties: BTreeMap<String, Value>,
}

impl Job {
    pub fn set_scope(&mut self, host_id: Option<HostId>) {
        self.host_id = host_id.filter(|id| *id != HostId::GLOBAL);
        self.scope = Some(if self.host_id.is_some() {
            Scope::Host
        } else {
            Scope::Global
        });
    }

    pub fn next_run(&self) -> u64 {
        if !self.draft.enabled {
            return 0;
        }
        Expression::parse(&self.draft.schedule)
            .ok()
            .and_then(|cron| cron.next(&Local::now()))
            .and_then(|run| u64::try_from(run.timestamp_millis()).ok())
            .unwrap_or(0)
    }
}

pub(crate) struct Catalog {
    pub revision: String,
    pub jobs: Vec<Job>,
}

impl Catalog {
    pub fn read(owner: &ManagedDirectory) -> Result<Self> {
        let file = store_file(owner)?;
        let document = files::read_config(&file, &owner.path)?;
        let groups: BTreeMap<String, Value> =
            serde_json::from_str(&document.text).map_err(|error| Error::new("cronStore", error))?;
        let mut jobs = Vec::new();
        let mut ids = BTreeSet::new();
        for (host_key, group) in groups {
            let host_key = host_key
                .parse::<u64>()
                .ok()
                .filter(|id| (1..=MAX_INTEGER).contains(id))
                .map(HostId::Legacy);
            let Value::Array(entries) = group else {
                continue;
            };
            for entry in entries {
                let mut job: Job = serde_json::from_value(entry)
                    .map_err(|error| Error::new("cronStore", error))?;
                if !valid_id(&job.id) || !ids.insert(job.id.clone()) {
                    return Err(Error::new("cronStore", "Invalid or duplicate job identity"));
                }
                job.host_id = job
                    .host_id
                    .or_else(|| host_key.clone())
                    .filter(|id| *id != HostId::GLOBAL);
                if job.scope.is_none() {
                    job.set_scope(job.host_id.clone());
                }
                jobs.push(job);
            }
        }
        jobs.sort_by_key(|job| std::cmp::Reverse(job.updated_at));
        Ok(Self {
            revision: document.revision,
            jobs,
        })
    }

    pub fn select(&self, id: &str) -> Result<&Job> {
        self.jobs
            .iter()
            .find(|job| job.id == id)
            .ok_or_else(|| Error::new("missing", "Cron job not found"))
    }

    pub fn require_revision(&self, revision: &str) -> Result<()> {
        if self.revision != revision {
            return Err(Error::new(
                "conflict",
                "Cron jobs changed. Reload before applying your changes.",
            ));
        }
        Ok(())
    }

    pub fn persist(&mut self, owner: &ManagedDirectory) -> Result<()> {
        let file = store_file(owner)?;
        let mut groups = BTreeMap::<HostId, Vec<&Job>>::from([(HostId::GLOBAL, Vec::new())]);
        for job in &self.jobs {
            groups
                .entry(job.host_id.clone().unwrap_or(HostId::GLOBAL))
                .or_default()
                .push(job);
        }
        let text = serde_json::to_string_pretty(&groups)
            .map_err(|error| Error::new("cronStore", error))?;
        self.revision =
            files::save_private_config(&file, &owner.path, &text, &self.revision)?.revision;
        Ok(())
    }
}

fn store_file(owner: &ManagedDirectory) -> Result<PathBuf> {
    let path = owner.path.join("cron-jobs.json");
    if !path.is_symlink() && !path.try_exists()? {
        let mut file = tempfile::NamedTempFile::new_in(&owner.path)?;
        file.write_all(br#"{"0":[]}"#)?;
        file.as_file().sync_all()?;
        file.persist_noclobber(&path).map_err(|error| error.error)?;
    }
    files::checked_private_file(&path, &owner.path)
}

pub(crate) fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 100
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

pub(crate) fn create_id() -> Result<String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|error| Error::new("random", error))?;
    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}

pub(crate) fn now() -> u64 {
    Utc::now().timestamp_millis() as u64
}
