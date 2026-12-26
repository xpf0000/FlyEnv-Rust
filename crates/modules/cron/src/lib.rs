//! User-owned Cron definitions, schedules, and foreground run records.

pub mod expression;
mod host_id;
use host_id::HostId;
mod records;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod scheduler;
mod store;

use flyenv_module_api::module::{ModuleManifest, ModuleOperation, SoftwareModule};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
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
    host_id: Option<HostId>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Save {
    revision: String,
    id: Option<String>,
    host_id: Option<HostId>,
    draft: Draft,
    #[serde(default)]
    apply_system: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    revision: String,
    id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Remove {
    id: String,
    revision: String,
    #[serde(default)]
    apply_system: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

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
    host_id: Option<HostId>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    warning: Option<String>,
}

pub struct Cron {
    owner: ManagedDirectory,
    files: Mutex<()>,
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    scheduler: scheduler::UnixScheduler,
    active: Mutex<BTreeSet<String>>,
    active_license: Box<dyn Fn() -> Result<bool> + Send + Sync>,
}

impl Cron {
    pub fn new(root: &Path) -> Result<Self> {
        let owner = ManagedDirectory::open(root, MANIFEST.type_flag)?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            files: Mutex::new(()),
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            scheduler: scheduler::UnixScheduler::system(),
            active: Mutex::new(BTreeSet::new()),
            active_license: Box::new(|| Ok(false)),
        })
    }

    pub fn with_entitlement(
        mut self,
        active: impl Fn() -> Result<bool> + Send + Sync + 'static,
    ) -> Self {
        self.active_license = Box::new(active);
        self
    }

    fn snapshot(&self, catalog: Catalog, host_id: Option<HostId>) -> Snapshot {
        let mut jobs = Vec::new();
        for job in catalog.jobs {
            if host_id
                .as_ref()
                .is_some_and(|only| !only.includes(job.host_id.as_ref()))
            {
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
            warning: None,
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
        let (mut job, was_registered) = if let Some(id) = args.id {
            self.require_idle(&id)?;
            let previous = catalog.select(&id)?;
            (previous.clone(), scheduled(previous))
        } else {
            // Original statistics count the whole selected scope, before text/state filters.
            if catalog.jobs.iter().any(|job| {
                args.host_id
                    .as_ref()
                    .is_none_or(|scope| scope.includes(job.host_id.as_ref()))
            }) && !(self.active_license)()?
            {
                return Err(Error::new(
                    "license",
                    "An active license is required to add another Cron task in this scope",
                ));
            }
            (
                Job {
                    id: create_id()?,
                    created_at: now(),
                    updated_at: 0,
                    host_id: None,
                    scope: None,
                    draft: draft.clone(),
                    properties: BTreeMap::new(),
                },
                false,
            )
        };
        job.updated_at = now();
        job.draft = draft;
        job.set_scope(args.host_id.or_else(|| job.host_id.clone()));
        let touches_system = was_registered || job.draft.enabled;
        if touches_system {
            job.properties
                .insert("systemRegistered".into(), job.draft.enabled.into());
            job.properties.remove("systemError");
            if job.draft.enabled {
                job.properties.insert(
                    "systemTaskName".into(),
                    format!("FlyEnv-Cron-{}", job.id).into(),
                );
            } else {
                job.properties.remove("systemTaskName");
            }
        }
        catalog.jobs.retain(|old| old.id != job.id);
        catalog.jobs.insert(0, job.clone());
        let warning = if touches_system {
            self.change(&job.id, Some(&job), args.apply_system, || {
                catalog.persist(&self.owner)
            })?
        } else {
            catalog.persist(&self.owner)?;
            None
        };
        Ok(Snapshot {
            warning,
            ..self.snapshot(catalog, None)
        })
    }

    fn change(
        &self,
        id: &str,
        job: Option<&Job>,
        confirmed: bool,
        persist: impl FnOnce() -> Result<()>,
    ) -> Result<Option<String>> {
        if !confirmed {
            return Err(Error::new(
                "scheduler",
                "Confirm the change to your user crontab.",
            ));
        }
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            self.scheduler.change(&self.owner, id, job, persist)
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            let _ = (id, job, persist);
            Err(Error::new(
                "unsupported_platform",
                "System scheduling is unavailable on this platform",
            ))
        }
    }

    fn remove(&self, args: Remove) -> Result<Snapshot> {
        let _files = lock(&self.files)?;
        let mut catalog = Catalog::read(&self.owner)?;
        catalog.require_revision(&args.revision)?;
        self.require_idle(&args.id)?;
        let touches_system = scheduled(catalog.select(&args.id)?);
        catalog.jobs.retain(|job| job.id != args.id);
        let warning = if touches_system {
            self.change(&args.id, None, args.apply_system, || {
                catalog.persist(&self.owner)
            })?
        } else {
            catalog.persist(&self.owner)?;
            None
        };
        Ok(Snapshot {
            warning,
            ..self.snapshot(catalog, None)
        })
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

fn scheduled(job: &Job) -> bool {
    job.draft.enabled
        || job
            .properties
            .get("systemRegistered")
            .and_then(serde_json::Value::as_bool)
            == Some(true)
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
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            ModuleOperation::new("systemTasks", |_: Empty| self.scheduler.list(&self.owner)),
            #[cfg(not(any(target_os = "linux", target_os = "macos")))]
            ModuleOperation::new("systemTasks", |_: Empty| {
                Err::<(), _>(Error::new(
                    "unsupported_platform",
                    "System scheduling is unavailable on this platform",
                ))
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
    fn opaque_site_ids_survive_filters_reopen_and_foreground_history() {
        let parent = tempfile::tempdir().unwrap();
        let work = parent.path().canonicalize().unwrap();
        let cron = Cron::new(&work).unwrap();
        let current = || Catalog::read(&cron.owner).unwrap();
        let keys = [
            HostId::Legacy(31),
            HostId::Site("a0000000000000000000000000000031".into()),
            HostId::Site("b0000000000000000000000000000031".into()),
            HostId::Site("00000000000000000000000000000031".into()),
        ];
        for key in &keys {
            let saved = cron
                .save(Save {
                    revision: current().revision,
                    id: None,
                    host_id: Some(key.clone()),
                    draft: draft(work.clone()),
                    apply_system: false,
                })
                .unwrap();
            assert_eq!(saved.jobs[0].host_id.as_ref(), Some(key));
            let selected = cron.snapshot(current(), Some(key.clone()));
            assert_eq!(selected.jobs.len(), 1);
            assert_eq!(selected.jobs[0].scope, Scope::Host);
        }
        assert!(
            cron.snapshot(current(), Some(HostId::GLOBAL))
                .jobs
                .is_empty()
        );
        let all = current();
        assert_eq!(all.jobs.len(), keys.len());
        let row = all
            .jobs
            .iter()
            .find(|j| j.host_id.as_ref() == Some(&keys[1]))
            .unwrap();
        let job = row.id.clone();
        let result = cron
            .run(Target {
                id: job.clone(),
                revision: all.revision,
            })
            .unwrap();
        assert_eq!(result.host_id.as_ref(), Some(&keys[1]));
        let reopened = records::read(&cron.owner, &job, 1).unwrap();
        assert_eq!(reopened[0].host_id, result.host_id);
        for invalid in [
            r#"{"hostId":9007199254740992}"#,
            r#"{"hostId":"0"}"#,
            r#"{"hostId":"bad/name"}"#,
            r#"{"hostId":""}"#,
        ] {
            assert!(serde_json::from_str::<List>(invalid).is_err());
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
                host_id: Some(HostId::Legacy(19)),
                draft: draft(cwd.clone()),
                apply_system: false,
            })
            .unwrap();
        let row = &saved.jobs[0];
        assert_eq!(row.host_id, Some(HostId::Legacy(19)));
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
        let snapshot = reopened.snapshot(catalog, Some(HostId::Legacy(19)));
        assert_eq!(snapshot.jobs[0].last_exit_code, Some(7));
        assert_eq!(snapshot.jobs[0].last_run_time, Some(result.finished_at));
        assert_eq!(records::read(&reopened.owner, &id, 50).unwrap().len(), 1);
        assert!(
            reopened
                .remove(Remove {
                    revision,
                    id,
                    apply_system: false
                })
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
        assert_eq!(entry.host_id, Some(HostId::Legacy(31)));
        assert!(entry.next_run() > now());
        assert_eq!(entry.properties["futureField"], "undisturbed");
        catalog.persist(&cron.owner).unwrap();
        let error = cron
            .remove(Remove {
                apply_system: false,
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
