//! User-owned Cron definitions, schedules, and foreground run records.

pub mod expression;
mod records;
mod store;

use flyenv_module_api::module::{ModuleManifest, ModuleOperation, SoftwareModule};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory, wire::MAX_INTEGER};
use records::{RUN_LIMIT, RunRecord};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::Mutex,
};
use store::{Catalog, Draft, Job, Scope, create_id, now};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "cron",
    capabilities: &[],
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct List {
    host_id: Option<u64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Save {
    revision: String,
    id: Option<String>,
    host_id: Option<u64>,
    draft: Draft,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    revision: String,
    id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct History {
    id: String,
    limit: Option<usize>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct JobView {
    id: String,
    host_id: Option<u64>,
    scope: Scope,
    draft: Draft,
    system_registered: bool,
    system_error: Option<String>,
    next_run_time: u64,
    last_run_time: Option<u64>,
    last_exit_code: Option<i32>,
}

#[derive(Serialize)]
struct Snapshot {
    revision: String,
    jobs: Vec<JobView>,
}

pub struct Cron {
    owner: ManagedDirectory,
    files: Mutex<()>,
    active: Mutex<BTreeSet<String>>,
}

impl Cron {
    pub fn new(root: &Path) -> Result<Self> {
        let owner = ManagedDirectory::open(root, MANIFEST.type_flag)?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            files: Mutex::new(()),
            active: Mutex::new(BTreeSet::new()),
        })
    }

    fn snapshot(&self, catalog: Catalog, host_id: Option<u64>) -> Snapshot {
        let mut jobs = Vec::new();
        for job in catalog.jobs {
            if host_id.is_some_and(|only| only != job.host_id.unwrap_or(0)) {
                continue;
            }
            let last = records::read(&self.owner, &job.id, 1)
                .ok()
                .and_then(|mut rows| rows.pop());
            let legacy_last = job
                .properties
                .get("lastRunTime")
                .and_then(serde_json::Value::as_u64);
            let last = last.filter(|row| Some(row.finished_at) > legacy_last);
            jobs.push(JobView {
                next_run_time: job.next_run(),
                id: job.id,
                host_id: job.host_id,
                scope: job.scope.unwrap_or(Scope::Global),
                draft: job.draft,
                system_registered: job
                    .properties
                    .get("systemRegistered")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false),
                system_error: job
                    .properties
                    .get("systemError")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned),
                last_run_time: last.as_ref().map(|row| row.finished_at).or(legacy_last),
                last_exit_code: last.as_ref().map(|row| row.exit_code).or_else(|| {
                    job.properties
                        .get("lastExitCode")
                        .and_then(serde_json::Value::as_i64)
                        .and_then(|code| i32::try_from(code).ok())
                }),
            });
        }
        Snapshot {
            revision: catalog.revision,
            jobs,
        }
    }

    fn require_idle(&self, id: &str) -> Result<()> {
        if lock(&self.active)?.contains(id) {
            return Err(Error::new("inUse", "Cron job is running"));
        }
        Ok(())
    }

    fn save(&self, args: Save) -> Result<Snapshot> {
        let _files = lock(&self.files)?;
        let mut catalog = Catalog::read(&self.owner)?;
        catalog.require_revision(&args.revision)?;
        let draft = args.draft.prepare()?;
        if args.host_id.is_some_and(|id| id > MAX_INTEGER) {
            return Err(Error::new("argument", "Invalid Host identity"));
        }
        if let Some(id) = args.id {
            self.require_idle(&id)?;
            let job = catalog
                .jobs
                .iter_mut()
                .find(|job| job.id == id)
                .ok_or_else(|| Error::new("missing", "Cron job not found"))?;
            check_unregistered(job.draft.enabled || draft.enabled)?;
            job.updated_at = now();
            job.draft = draft;
            job.set_scope(args.host_id);
        } else {
            check_unregistered(draft.enabled)?;
            let time = now();
            let mut job = Job {
                id: create_id()?,
                created_at: time,
                updated_at: time,
                host_id: None,
                scope: None,
                draft,
                properties: BTreeMap::new(),
            };
            job.set_scope(args.host_id);
            catalog.jobs.insert(0, job);
        }
        catalog.persist(&self.owner)?;
        Ok(self.snapshot(catalog, None))
    }

    fn remove(&self, args: Target) -> Result<Snapshot> {
        let _files = lock(&self.files)?;
        let mut catalog = Catalog::read(&self.owner)?;
        catalog.require_revision(&args.revision)?;
        self.require_idle(&args.id)?;
        check_unregistered(catalog.select(&args.id)?.draft.enabled)?;
        catalog.jobs.retain(|job| job.id != args.id);
        catalog.persist(&self.owner)?;
        Ok(self.snapshot(catalog, None))
    }

    fn run(&self, args: Target) -> Result<RunRecord> {
        let job;
        {
            let _files = lock(&self.files)?;
            let catalog = Catalog::read(&self.owner)?;
            catalog.require_revision(&args.revision)?;
            job = catalog.select(&args.id)?.clone();
            if !lock(&self.active)?.insert(job.id.clone()) {
                return Err(Error::new("inUse", "Cron job is already running"));
            }
        }
        let _permit = RunningJob {
            id: &job.id,
            active: &self.active,
        };
        let result = records::run(&self.owner, &job)?;
        let _files = lock(&self.files)?;
        let mut result = result;
        if let Err(error) = records::append(&self.owner, &job, &result) {
            result.record_error = Some(error.message);
        }
        Ok(result)
    }
}

fn check_unregistered(enabled: bool) -> Result<()> {
    if enabled {
        return Err(Error::new(
            "scheduler",
            "Editing an enabled job requires the system scheduler",
        ));
    }
    Ok(())
}

struct RunningJob<'a> {
    id: &'a str,
    active: &'a Mutex<BTreeSet<String>>,
}
impl Drop for RunningJob<'_> {
    fn drop(&mut self) {
        if let Ok(mut active) = self.active.lock() {
            active.remove(self.id);
        }
    }
}

impl SoftwareModule for Cron {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }

    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("jobs", |args: List| {
                let _guard = lock(&self.files)?;
                Ok(self.snapshot(Catalog::read(&self.owner)?, args.host_id))
            }),
            ModuleOperation::new("saveJob", |args| self.save(args)),
            ModuleOperation::new("removeJob", |args| self.remove(args)),
            ModuleOperation::new("runJob", |args| self.run(args)),
            ModuleOperation::new("history", |args: History| {
                let _guard = lock(&self.files)?;
                Catalog::read(&self.owner)?.select(&args.id)?;
                records::read(
                    &self.owner,
                    &args.id,
                    args.limit.unwrap_or(RUN_LIMIT).clamp(1, RUN_LIMIT),
                )
            }),
        ]
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf};

    fn draft(path: PathBuf) -> Draft {
        Draft {
            name: " Private job ".into(),
            command: "printf '%s' \"$PWD\"; printf 'private warning' >&2; exit 7".into(),
            schedule: " */15 * * * * ".into(),
            enabled: false,
            description: Some("Temp fixture".into()),
            work_dir: Some(path),
        }
    }

    #[test]
    fn stores_a_private_job_and_persists_real_stdout_stderr_and_exit_status() {
        let parent = tempfile::tempdir().unwrap();
        let work = tempfile::tempdir().unwrap();
        let cwd = work.path().canonicalize().unwrap();
        let cron = Cron::new(parent.path()).unwrap();
        let initial = Catalog::read(&cron.owner).unwrap().revision;
        let saved = cron
            .save(Save {
                revision: initial.clone(),
                id: None,
                host_id: Some(19),
                draft: draft(cwd.clone()),
            })
            .unwrap();
        let row = &saved.jobs[0];
        assert_eq!(row.host_id, Some(19));
        assert_eq!(row.scope, Scope::Host);
        assert_eq!(row.draft.name, "Private job");
        assert_eq!(row.draft.schedule, "*/15 * * * *");
        let id = row.id.clone();
        let conflict = cron.run(Target {
            revision: initial,
            id: id.clone(),
        });
        assert_eq!(conflict.unwrap_err().code, "conflict");
        let result = cron
            .run(Target {
                revision: saved.revision,
                id: id.clone(),
            })
            .unwrap();
        assert_eq!(result.exit_code, 7);
        assert_eq!(result.output.as_deref(), cwd.to_str());
        assert_eq!(result.error.as_deref(), Some("private warning"));
        drop(cron);
        let reopened = Cron::new(parent.path()).unwrap();
        let catalog = Catalog::read(&reopened.owner).unwrap();
        let keys: serde_json::Value =
            serde_json::from_slice(&fs::read(reopened.owner.path.join("cron-jobs.json")).unwrap())
                .unwrap();
        assert_eq!(keys["19"][0]["id"], id);
        let revision = catalog.revision.clone();
        let snapshot = reopened.snapshot(catalog, Some(19));
        assert_eq!(snapshot.jobs[0].last_exit_code, Some(7));
        assert_eq!(snapshot.jobs[0].last_run_time, Some(result.finished_at));
        assert_eq!(records::read(&reopened.owner, &id, 50).unwrap().len(), 1);
        assert!(
            reopened
                .remove(Target { revision, id })
                .unwrap()
                .jobs
                .is_empty()
        );
    }

    #[test]
    fn preserves_legacy_records_and_rejects_escaping_paths_and_system_changes() {
        let parent = tempfile::tempdir().unwrap();
        let cron = Cron::new(parent.path()).unwrap();
        let path = cron.owner.path.join("cron-jobs.json");
        fs::write(&path, br#"{"31":[{"id":"legacy-unit","name":"Kept","command":"printf kept","schedule":"0 5 * * *","enabled":true,"createdAt":1,"updatedAt":1,"systemRegistered":true,"futureField":"undisturbed"}]}"#).unwrap();
        let mut catalog = Catalog::read(&cron.owner).unwrap();
        let entry = catalog.select("legacy-unit").unwrap();
        assert_eq!(entry.scope, Some(Scope::Host));
        assert_eq!(entry.host_id, Some(31));
        assert!(entry.next_run() > now());
        assert_eq!(entry.properties["futureField"], "undisturbed");
        catalog.persist(&cron.owner).unwrap();
        let error = cron
            .remove(Target {
                revision: catalog.revision,
                id: "legacy-unit".into(),
            })
            .err()
            .unwrap();
        assert_eq!(error.code, "scheduler");
        let dir = cron.owner.create_subdirectory(Path::new("runs")).unwrap();
        fs::write(dir.join("legacy-unit.jsonl"), br#"{"id":"r1","jobId":"legacy-unit","hostId":31,"startedAt":4,"finishedAt":9,"duration":5,"exitCode":6,"outputBase64":"b3V0cHV0","errorBase64":"b2xk"}
not-json
"#).unwrap();
        let history = records::read(&cron.owner, "legacy-unit", 50).unwrap();
        assert_eq!(history[0].output.as_deref(), Some("output"));
        assert_eq!(history[0].error.as_deref(), Some("old"));
        assert!(records::read(&cron.owner, "../cron-jobs", 50).is_err());
    }
}
