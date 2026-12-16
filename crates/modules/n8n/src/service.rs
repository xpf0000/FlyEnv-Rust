use super::*;
use crate::bootstrap::Bootstrap;
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::{command::check_active, process::OwnedProcess};
use std::{
    fs,
    process::Command,
    thread,
    time::{Duration, Instant},
};

pub(super) struct Plan {
    bin: PathBuf,
    version: String,
    pub dir: PathBuf,
    pub values: BTreeMap<String, String>,
    profile: Profile,
    login: flyenv_platform::macos_login::Variables,
    work: tempfile::TempDir,
}
impl N8n {
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut service = lock(&self.service)?;
            service.check_before_stop(action)?;
            lock(&self.bootstrap)?.take();
            if !service.begin_graceful_stop()? {
                service.request_stop(|_| {
                    Err(Error::new("platform", "n8n requires Unix supervision"))
                })?;
            }
        }
        let until = Instant::now() + Duration::from_secs(8);
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= until {
                return Err(Error::new("stopping", "Waiting for the n8n server to exit"));
            }
            thread::sleep(Duration::from_millis(35));
        }
    }
    pub(super) fn web_url(&self) -> Result<Option<String>> {
        if self.status()?.state != Phase::Running {
            return Ok(None);
        }
        env::dashboard(&self.read()?.text).map(Some)
    }
    fn start(&self, plan: Arc<Plan>, action: &mut ServiceAction) -> Result<ServiceStatus> {
        if self.verified_version(&plan.bin)? != plan.version {
            return Err(conflict());
        }
        let receipt = plan.work.path().join("launched.pid");
        if receipt.try_exists()? {
            fs::remove_file(&receipt)?;
        }
        let mut cmd = Command::new(&plan.bin);
        cmd.env_clear()
            .current_dir(plan.bin.parent().ok_or_else(invalid)?)
            .envs(&plan.login)
            .envs(&plan.values)
            .arg("start");
        if plan.profile.fixture {
            cmd.env("HOME", &plan.profile.home)
                .env("TMPDIR", plan.work.path())
                .env("PATH", &plan.profile.search)
                .env("CFFIXED_USER_HOME", &plan.profile.home);
        }
        let output = self.output(&format!("start-out:{}", plan.version))?;
        let errors = self.output(&format!("start-error:{}", plan.version))?;
        let notes = output.try_clone()?;
        {
            let mut service = lock(&self.service)?;
            service.require_intent(*action)?;
            check_active()?;
            let child = OwnedProcess::start_group(cmd, output, errors, &receipt)?;
            service.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = action {
                *generation = service.observe("n8n")?.generation;
            }
            service.attach(child);
            *lock(&self.runtime)? = Some(plan.clone());
        }
        let ready = Instant::now() + Duration::from_secs(3);
        let until = ready + Duration::from_secs(2);
        loop {
            check_active()?;
            lock(&self.service)?.require_intent(*action)?;
            let status = self.status()?;
            if status.state != Phase::Starting {
                return Err(Error::new(
                    "start",
                    status
                        .error
                        .unwrap_or_else(|| "n8n exited during startup; see its log".into()),
                ));
            }
            if Instant::now() >= ready
                && let Ok(raw) = fs::read_to_string(&receipt)
                && let Ok(pid) = raw.trim().parse::<u32>()
                && pid > 1
            {
                let mut owner = lock(&self.service)?;
                owner.require_intent(*action)?;
                if owner.owns_group_member(pid) && owner.observe("n8n")?.state == Phase::Starting {
                    owner.ready(pid);
                    *lock(&self.bootstrap)? = Bootstrap::launch(&plan, pid, notes);
                    return Ok(owner.observe("n8n")?);
                }
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "ready",
                    "n8n process ownership could not be confirmed",
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
}
impl ServiceProvider for N8n {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let state = owner.observe("n8n")?;
        if !owner.has_child() {
            lock(&self.bootstrap)?.take();
            lock(&self.runtime)?.take();
        }
        Ok(state)
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _op = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed n8n"))?;
        let old = self.status()?;
        let active = lock(&self.service)?.has_child();
        let _file = lock(&self.files)?;
        let switching = active && old.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new("inUse", "A different n8n version is running"));
        }
        if !switching
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "n8n selection changed"));
        }
        self.ensure_npm_idle()?;
        let version = self.verified_version(bin)?;
        if active
            && !switching
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(old);
        }
        let file = self.document()?;
        let mut values = env::settings(&file.text)?;
        let profile = self.profile(false)?;
        let login = if profile.fixture {
            if [
                "HOME",
                "TMPDIR",
                "PATH",
                "CFFIXED_USER_HOME",
                "DB_SQLITE_DATABASE",
            ]
            .iter()
            .any(|key| values.contains_key(*key))
            {
                return Err(Error::new(
                    "permission",
                    "Isolated service paths cannot be overridden",
                ));
            }
            Default::default()
        } else {
            flyenv_platform::macos_login::read(std::env::vars_os().collect())?.0
        };
        let dir = values
            .get("N8N_USER_FOLDER")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| profile.home.join(".n8n"));
        profile.validate(&dir)?;
        // FlyEnv selects the database directory. n8n appends .n8n to
        // N8N_USER_FOLDER, including when that last component already exists.
        if dir.ends_with(".n8n") && values.contains_key("N8N_USER_FOLDER") {
            let parent = dir.parent().ok_or_else(invalid)?;
            profile.validate(parent)?;
            values.insert(
                "N8N_USER_FOLDER".into(),
                parent.to_str().ok_or_else(invalid)?.into(),
            );
        }
        let plan = Arc::new(Plan {
            bin: bin.into(),
            version,
            values,
            profile,
            login,
            dir,
            work: tempfile::Builder::new()
                .prefix("n8n-")
                .tempdir_in(self.owner.create_subdirectory(Path::new("runtime"))?)?,
        });
        let previous = lock(&self.runtime)?.take();
        if active && let Err(error) = self.stop(action) {
            if lock(&self.service)?.has_child() {
                *lock(&self.runtime)? = previous;
            }
            return Err(error);
        }

        let mut intent = action;
        let failure = match self.start(plan, &mut intent) {
            Ok(status) => return Ok(status),
            Err(e) => e,
        };
        if lock(&self.service)?.has_child() {
            self.stop(ServiceAction::Stop)?;
        }
        if matches!(failure.code, "superseded" | "closing") {
            return Err(failure);
        }
        if let Some(old) = previous {
            match self.start(old, &mut intent) {
                Ok(status) => {
                    return Err(Error::new(
                        failure.code,
                        format!(
                            "{}. Restored prior n8n process (PID {}).",
                            failure.message,
                            status.pid.unwrap_or_default()
                        ),
                    ));
                }
                Err(error) => {
                    if lock(&self.service)?.has_child() {
                        self.stop(ServiceAction::Stop)?;
                    }
                    if matches!(error.code, "superseded" | "closing") {
                        return Err(error);
                    }
                    let message = format!(
                        "{}. Restoring prior n8n process failed: {}",
                        failure.message, error.message
                    );
                    lock(&self.service)?.failed(message.clone());
                    return Err(Error::new("recovery", message));
                }
            }
        }
        lock(&self.service)?.failed(failure.message.clone());
        Err(failure)
    }
}
