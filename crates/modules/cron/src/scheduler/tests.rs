use super::*;
use crate::store::{Draft, Scope};
use std::{
    fs,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::PathBuf,
    process::Command,
};
struct Private {
    _temp: tempfile::TempDir,
    base: PathBuf,
    peer: PathBuf,
    owner: ManagedDirectory,
    scheduler: UnixScheduler,
}
#[cfg(test)]
impl Private {
    fn open() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let home = base.join("app's 100% root");
        let owner = ManagedDirectory::open(&home, "cron").unwrap();
        owner.mark_initialized().unwrap();
        let peer = base.join("peer");
        fs::create_dir(&peer).unwrap();
        fs::set_permissions(&peer, fs::Permissions::from_mode(0o700)).unwrap();
        fs::write(peer.join(".private-crontab-fixture"), "private").unwrap();
        let cmd = peer.join("private-crontab");
        fs::write(
            &cmd,
            include_bytes!("../../../../../tests/fixtures/cron/crontab.py"),
        )
        .unwrap();
        fs::set_permissions(&cmd, fs::Permissions::from_mode(0o700)).unwrap();
        let scheduler = UnixScheduler {
            transport: Transport::private(&cmd),
            lock_dir: peer.clone(),
        };
        Self {
            _temp: tmp,
            base,
            owner,
            peer,
            scheduler,
        }
    }
    fn tab(&self) -> String {
        fs::read_to_string(self.peer.join("user.tab")).unwrap()
    }
    fn job(&self, id: &str) -> Job {
        Job {
            id: id.into(),
            created_at: 0,
            updated_at: 0,
            host_id: Some(crate::HostId::Legacy(27)),
            scope: Some(Scope::Host),
            properties: Default::default(),
            draft: Draft {
                name: "hello".into(),
                command: "printf 'cwd:%s' \"$PWD\"; printf 'err\n' >&2; exit 7".into(),
                schedule: "*/5 * * * *".into(),
                enabled: true,
                description: None,
                work_dir: Some(self.base.clone()),
            },
        }
    }
    fn current(&self, id: &str) -> PathBuf {
        Table::parse(&self.tab())
            .owned(id, &self.owner.path.join("tasks"))
            .unwrap()
            .unwrap()
            .script
    }
    fn set(&self, job: &Job) {
        self.scheduler
            .change(&self.owner, &job.id, Some(job), || Ok(()))
            .unwrap();
    }
}

#[test]
fn scheduled_history_retains_the_exact_string_site_id() {
    let env = Private::open();
    let mut job = env.job("site-opaque");
    job.host_id = Some(crate::HostId::Site(
        "a0000000000000000000000000000031".into(),
    ));
    env.set(&job);
    let out = Command::new("/bin/sh")
        .arg(env.current(&job.id))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(7));
    let rows = crate::records::read(&env.owner, &job.id, 1).unwrap();
    assert_eq!(rows[0].host_id, job.host_id);
}

#[test]
fn private_system_command_lists_and_changes_only_the_exact_registered_root_and_id() {
    let env = Private::open();
    let id = "abc-1";
    assert!(env.scheduler.list(&env.owner).unwrap().tasks.is_empty());
    let outer = "# note\r\nMAILTO=me\r\n\r\n@daily echo keep\r\n0 1 * * * echo duplicate\n0 1 * * * echo duplicate\n";
    fs::write(env.peer.join("user.tab"), outer).unwrap();
    let mut job = env.job(id);
    env.set(&job);
    let path = env.current(id);
    let list = env.scheduler.list(&env.owner).unwrap();
    assert_eq!(list.tasks.len(), 4);
    assert_eq!(list.tasks[1].id.rsplit_once(':').unwrap().1, "0");
    assert_eq!(list.tasks[2].id.rsplit_once(':').unwrap().1, "1");
    assert_eq!(list.tasks[3].job_id.as_deref(), Some(id));
    assert!(list.tasks[3].is_fly_env);
    assert_eq!(list.tasks[0].full_name, "crontab:4");
    assert!(env.tab().starts_with(outer));
    assert!(env.tab().contains("\\%"));
    assert_eq!(fs::metadata(&path).unwrap().mode() & 0o777, 0o700);
    let run = Command::new(&path)
        .env_clear()
        .env("HOME", &env.base)
        .env("PATH", "/usr/bin:/bin")
        .output()
        .unwrap();
    assert_eq!(
        run.status.code(),
        Some(7),
        "{:?}",
        String::from_utf8_lossy(&run.stderr)
    );
    let record = crate::records::read(&env.owner, id, 1)
        .unwrap()
        .pop()
        .unwrap();
    let encoded = serde_json::to_value(&record).unwrap();
    assert_eq!(encoded["jobId"], id);
    assert_eq!(record.host_id, Some(crate::HostId::Legacy(27)));
    assert_eq!(encoded["scope"], "host");
    assert_eq!(record.output, Some(format!("cwd:{}", env.base.display())));
    assert_eq!(record.error, Some("err\n".into()));
    job.draft.command = "printf new".into();
    job.draft.schedule = "*/15 * * * *".into();
    env.set(&job);
    assert_ne!(env.current(id), path);
    assert!(!path.exists());
    assert!(env.tab().starts_with(outer));
    let new = env.current(id);
    env.scheduler
        .change(&env.owner, id, None, || Ok(()))
        .unwrap();
    assert_eq!(env.tab(), outer);
    assert!(!new.exists());
    let foreign = format!(
        "{outer}# FlyEnv Cron Start {id}\n*/5 * * * * '/other/tasks/{id}.sh' >/dev/null 2>&1\n# FlyEnv Cron End {id}\n"
    );
    fs::write(env.peer.join("user.tab"), &foreign).unwrap();
    assert!(
        env.scheduler
            .change(&env.owner, id, None, || Ok(()))
            .is_err()
    );
    assert_eq!(env.tab(), foreign);
    assert!(
        !env.scheduler
            .list(&env.owner)
            .unwrap()
            .tasks
            .last()
            .unwrap()
            .is_fly_env
    );
}
#[test]
fn private_system_command_retains_previous_wrapper_on_table_or_storage_failure() {
    let env = Private::open();
    let id = "job";
    let mut job = env.job(id);
    env.set(&job);
    let before = env.tab();
    let old = env.current(id);
    let count = || fs::read_dir(env.owner.path.join("tasks")).unwrap().count();
    job.draft.command = "printf revision2".into();
    fs::write(env.peer.join("deny-read"), "").unwrap();
    assert_eq!(
        env.scheduler
            .change(&env.owner, id, Some(&job), || Ok(()))
            .unwrap_err()
            .code,
        "schedulerRead"
    );
    assert_eq!(env.tab(), before);
    fs::remove_file(env.peer.join("deny-read")).unwrap();
    fs::write(env.peer.join("deny-write"), "").unwrap();
    assert_eq!(
        env.scheduler
            .change(&env.owner, id, Some(&job), || Ok(()))
            .unwrap_err()
            .code,
        "schedulerWrite"
    );
    assert_eq!(count(), 1);
    fs::remove_file(env.peer.join("deny-write")).unwrap();
    assert_eq!(
        env.scheduler
            .change(&env.owner, id, Some(&job), || Err::<(), _>(Error::new(
                "persist",
                "store failed"
            )))
            .unwrap_err()
            .code,
        "persist"
    );
    assert_eq!(env.tab(), before);
    assert!(old.is_file());
    assert_eq!(count(), 1);
    fs::write(env.peer.join("fail-after-apply"), "").unwrap();
    env.set(&job);
    assert!(!old.exists());
    assert_eq!(count(), 1);
    fs::remove_file(env.peer.join("fail-after-apply")).unwrap();
    fs::write(env.peer.join("read-count"), "0").unwrap();
    fs::write(env.peer.join("update-on-read"), "2").unwrap();
    assert!(
        env.scheduler
            .change(&env.owner, id, None, || Ok(()))
            .is_err()
    );
    assert!(env.tab().contains("# added by external editor"));
    assert!(env.current(id).exists());
}

#[test]
fn exact_legacy_wrapper_external_reference_and_unrelated_replacement_are_preserved() {
    let env = Private::open();
    let job = env.job("old-1");
    let tasks = env
        .owner
        .create_subdirectory(std::path::Path::new("tasks"))
        .unwrap();
    let old = tasks.join("old-1.sh");
    let log = env.owner.path.join("runs/old-1.jsonl");
    fs::write(
        &old,
        format!(
            "#!/bin/sh\nJOB_ID='old-1'\nLOG_FILE={}\nexit \"$EXIT_CODE\"\n",
            quote(log.to_str().unwrap())
        ),
    )
    .unwrap();
    let line = table::cron_command(&old).unwrap();
    let external = format!("# shared external entry\n@daily {line}\n");
    let original =
        format!("{external}# FlyEnv Cron Start old-1\n0 * * * * {line}\n# FlyEnv Cron End old-1\n");
    fs::write(env.peer.join("user.tab"), &original).unwrap();
    env.set(&job);
    assert!(old.exists());
    assert!(env.tab().starts_with(&external));
    let active = env.current("old-1");
    fs::write(&active, "user replacement").unwrap();
    let current = env.tab();
    assert_eq!(
        env.scheduler
            .change(&env.owner, "old-1", None, || Ok(()))
            .unwrap_err()
            .code,
        "cronWrapper"
    );
    assert_eq!(env.tab(), current);
    assert_eq!(fs::read_to_string(&active).unwrap(), "user replacement");
}
#[test]
fn wrapper_skips_overlapping_runs_rejects_log_links_and_reports_missing_workdir() {
    let env = Private::open();
    let mut job = env.job("run");
    job.draft.command =
        "touch entered; while [ ! -f release ]; do sleep .05; done; printf finished".into();
    env.set(&job);
    let path = env.current("run");
    let launch = || {
        let mut cmd = Command::new(&path);
        cmd.env_clear()
            .env("HOME", &env.base)
            .env("PATH", "/usr/bin:/bin");
        cmd
    };
    let mut first = launch().spawn().unwrap();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(4);
    while !env.base.join("entered").exists() {
        assert!(std::time::Instant::now() < until);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let second = launch().output().unwrap();
    assert!(matches!(second.status.code(), Some(0 | 75)));
    fs::write(env.base.join("release"), "").unwrap();
    assert!(first.wait().unwrap().success());
    assert_eq!(
        crate::records::read(&env.owner, "run", 10).unwrap().len(),
        1
    );
    job.draft.work_dir = Some(env.base.join("missing"));
    env.set(&job);
    let result = Command::new(env.current("run"))
        .env_clear()
        .env("HOME", &env.base)
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    let row = crate::records::read(&env.owner, "run", 1)
        .unwrap()
        .pop()
        .unwrap();
    assert!(row.error.unwrap().contains("Work directory not found"));
    let log = env.owner.path.join("runs/run.jsonl");
    let other = env.base.join("unrelated");
    fs::write(&other, "keep").unwrap();
    fs::remove_file(&log).unwrap();
    std::os::unix::fs::symlink(&other, &log).unwrap();
    let result = Command::new(env.current("run"))
        .env_clear()
        .env("HOME", &env.base)
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert_eq!(fs::read_to_string(other).unwrap(), "keep");
}

#[test]
fn private_cron_route_wire_samples() {
    use flyenv_module_api::module::SoftwareModule;
    use serde_json::{Value, json};
    let env = Private::open();
    let cron = crate::Cron {
        owner: env.owner,
        scheduler: env.scheduler,
        files: Default::default(),
        active: Default::default(),
        active_license: Box::new(|| Ok(false)),
    };
    let methods = cron.operations();
    let call = |name: &str, args: &Value| -> Result<Value> {
        let encoded = methods
            .iter()
            .find(|op| op.name == name)
            .unwrap()
            .invoke(&args.to_string())?;
        Ok(serde_json::from_str(&encoded).unwrap())
    };
    fs::write(env.peer.join("user.tab"), "@daily echo unmanaged\n").unwrap();
    let jobs = call("jobs", &json!({})).unwrap();
    assert!(!env.peer.join("read-count").exists());
    let mut args = json!({"revision":jobs["revision"],"hostId":31,"draft":{"name":"registered","command":"printf registered","schedule":"*/5 * * * *","enabled":true,"workDir":env.base}});
    assert_eq!(call("saveJob", &args).err().unwrap().code, "scheduler");
    assert!(!env.peer.join("read-count").exists());
    args["applySystem"] = true.into();
    let saved = call("saveJob", &args).unwrap();
    let job = &saved["jobs"][0];
    let id = job["id"].as_str().unwrap();
    assert_eq!(job["systemRegistered"], true);
    let tasks = call("systemTasks", &json!({})).unwrap();
    assert_eq!(tasks["tasks"][0]["isFlyEnv"], false);
    assert_eq!(tasks["tasks"][1]["id"], format!("flyenv:{id}"));
    let removal = json!({"id":id,"revision":saved["revision"]});
    assert_eq!(call("removeJob", &removal).err().unwrap().code, "scheduler");
    let mut disabling = args.clone();
    disabling["id"] = job["id"].clone();
    disabling["revision"] = saved["revision"].clone();
    disabling["draft"]["enabled"] = false.into();
    let inactive = call("saveJob", &disabling).unwrap();
    assert_eq!(inactive["jobs"][0]["systemRegistered"], false);
    let after = call("systemTasks", &json!({})).unwrap();
    assert_eq!(after["tasks"].as_array().unwrap().len(), 1);
    assert_eq!(
        fs::read_to_string(env.peer.join("user.tab")).unwrap(),
        "@daily echo unmanaged\n"
    );
    assert_eq!(
        call("systemTasks", &json!({"path":"/external"}))
            .err()
            .unwrap()
            .code,
        "argument"
    );
    if let Some(path) = std::env::var_os("FLYENV_CRON_WIRE_SAMPLES") {
        fs::write(
            path,
            serde_json::to_vec(&json!({"systemTasks":{"args":{},"result":tasks}})).unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn new_job_license_limit_uses_original_all_global_and_site_counts_and_preserves_legacy_jobs() {
    use flyenv_module_api::module::SoftwareModule;
    use serde_json::{Value, json};
    let env = Private::open();
    let cron = crate::Cron {
        owner: env.owner,
        scheduler: env.scheduler,
        files: Default::default(),
        active: Default::default(),
        active_license: Box::new(|| Ok(false)),
    };
    let methods = cron.operations();
    let call = |name: &str, args: &Value| -> Result<Value> {
        let reply = methods
            .iter()
            .find(|op| op.name == name)
            .unwrap()
            .invoke(&args.to_string())?;
        Ok(serde_json::from_str(&reply).unwrap())
    };
    let draft = json!({"name":"private","command":"printf license-fixture","schedule":"*/5 * * * *","enabled":false,"workDir":env.base});
    let mut rev = call("jobs", &json!({})).unwrap()["revision"].clone();
    let mut add = |scope: Option<u64>| -> Result<Value> {
        let mut body = json!({"revision":rev,"draft":draft});
        if let Some(id) = scope {
            body["hostId"] = id.into();
        }
        let rows = call("saveJob", &body)?;
        rev = rows["revision"].clone();
        Ok(rows)
    };
    let first = add(Some(31)).unwrap()["jobs"][0]["id"].clone();
    assert_eq!(add(None).err().unwrap().code, "license");
    assert_eq!(add(Some(31)).err().unwrap().code, "license");
    add(Some(0)).unwrap();
    assert_eq!(add(Some(0)).err().unwrap().code, "license");
    add(Some(32)).unwrap();
    let file = cron.owner.path.join("cron-jobs.json");
    let mut legacy: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    let mut duplicate = legacy["31"][0].clone();
    duplicate["id"] = "kept-legacy".into();
    legacy["31"].as_array_mut().unwrap().push(duplicate);
    fs::write(&file, serde_json::to_vec(&legacy).unwrap()).unwrap();
    let scoped = call("jobs", &json!({"hostId":31})).unwrap();
    assert_eq!(scoped["jobs"].as_array().unwrap().len(), 2);
    let edited = call(
        "saveJob",
        &json!({"id":first,"revision":scoped["revision"],"draft":draft}),
    )
    .unwrap();
    assert_eq!(
        edited["jobs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|j| j["id"] == first)
            .unwrap()["hostId"],
        31
    );
    let target = json!({"id":"kept-legacy","revision":edited["revision"]});
    assert_eq!(
        call("runJob", &target).unwrap()["output"],
        "license-fixture"
    );
    assert_eq!(
        call("removeJob", &target).unwrap()["jobs"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert!(!env.peer.join("read-count").exists());
}
