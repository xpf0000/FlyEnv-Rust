use super::plan::Plan;
use super::*;
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::{command::check_active, process::OwnedProcess};
use std::{
    net::{Ipv4Addr, TcpListener},
    process::Command,
    thread,
    time::{Duration, Instant},
};

impl QdrantModule {
    pub(super) fn verify_active_owner(
        &self,
        action: ServiceAction,
        bin: Option<&Path>,
    ) -> Result<()> {
        if action == ServiceAction::Stop && bin.is_none() {
            return Ok(());
        }
        let status = self.status()?;
        if status.state != Phase::Running {
            return Ok(());
        }
        let Some(plan) = lock(&self.runtime)?.clone() else {
            return Ok(());
        };
        if action == ServiceAction::Stop && bin != Some(plan.bin.as_path()) {
            return Err(Error::new(
                "superseded",
                "Another Qdrant installation owns the running member",
            ));
        }
        plan.require_current(self)?;
        let will_retire = matches!(
            action,
            ServiceAction::Restart | ServiceAction::RestartSaved { .. }
        ) || (action == ServiceAction::Start && bin != Some(plan.bin.as_path()));
        if will_retire {
            let pid_file = self.owner.path.join("qdrant.pid");
            flyenv_core::files::checked_private_file(&pid_file, &self.owner.path)?;
            if fs::read_to_string(pid_file)?.trim().parse::<u32>().ok() != status.pid {
                return Err(Error::new("ownership", "The Qdrant PID file changed"));
            }
            self.check_directory(&plan.bin)?;
            self.open_logs(&plan.install.version)?;
        }
        Ok(())
    }
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut service = lock(&self.service)?;
            service.check_before_stop(action)?;
            if !service.begin_interrupt_stop()? {
                service.request_stop(|_| {
                    Err(Error::new("platform", "Qdrant requires Unix supervision"))
                })?;
            }
        }
        self.wait_stopped(Duration::from_secs(10))
    }
    fn wait_stopped(&self, timeout: Duration) -> Result<ServiceStatus> {
        let until = Instant::now() + timeout;
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "stopping",
                    "Waiting for the Qdrant server to exit",
                ));
            }
            thread::sleep(Duration::from_millis(35));
        }
    }
    fn start(&self, plan: Arc<Plan>, action: &mut ServiceAction) -> Result<ServiceStatus> {
        require_active()?;
        lock(&self.service)?.require_intent(*action)?;
        plan.require_current(self)?;
        let fresh = self.prepare_storage(&plan.bin)?;
        let result = self.launch(&plan, action, fresh.as_ref());
        if result.is_err() && lock(&self.service)?.has_child() {
            self.stop(ServiceAction::Stop)?;
        }
        // The server may finish initializing Raft before binding either socket.
        // Accept only a complete store in the exact directories this attempt
        // started with. Partial or replaced stores remain unregistered.
        if result.is_err()
            && fresh.is_some()
            && plan.work.path().join("launched.pid").is_file()
            && !lock(&self.service)?.has_child()
            && installation_dir(&plan.bin)?
                .join("storage/raft_state.json")
                .is_file()
        {
            self.remember_data(&plan.bin, fresh.as_ref())?;
        }
        result
    }
    fn launch(
        &self,
        plan: &Arc<Plan>,
        action: &mut ServiceAction,
        fresh: Option<&storage::FreshStore>,
    ) -> Result<ServiceStatus> {
        let home = self.owner.create_subdirectory(Path::new("home"))?;
        let work = plan.work.path();
        let receipt = work.join("launched.pid");
        let pid_file = self.owner.path.join("qdrant.pid");
        if pid_file.is_symlink() || pid_file.try_exists()? {
            return Err(Error::new(
                "ownership",
                "Resolve the existing Qdrant PID file before starting",
            ));
        }
        if receipt.try_exists()? {
            fs::remove_file(&receipt)?;
        }
        let mut cmd = Command::new(&plan.bin);
        cmd.env_clear()
            .current_dir(
                plan.bin
                    .parent()
                    .ok_or_else(|| Error::new("selection", "Missing Qdrant bin directory"))?,
            )
            .env("HOME", home)
            .env("TMPDIR", work)
            .env("PATH", "/usr/bin:/bin")
            .env("QDRANT__SERVICE__STATIC_CONTENT_DIR", &plan.web);
        let (out, mut err) = self.open_logs(&plan.install.version)?;
        if let Some(problem) = &plan.warning {
            use std::io::Write;
            writeln!(err, "Qdrant Web UI is unavailable: {problem}")?;
        }
        let start = err.metadata()?.len();
        let stderr = err.try_clone()?;
        {
            let mut service = lock(&self.service)?;
            service.require_intent(*action)?;
            require_active()?;
            plan.require_launch(self)?;
            let child = OwnedProcess::start_group(cmd, out, err, &receipt)?;
            service.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = action {
                *generation = service.observe("Qdrant")?.generation;
            }
            service.attach(child);
            *lock(&self.runtime)? = Some(plan.clone());
        }
        let until = Instant::now() + Duration::from_secs(30);
        loop {
            require_active()?;
            lock(&self.service)?.require_intent(*action)?;
            let status = self.status()?;
            if status.state != Phase::Starting {
                return Err(startup_error(&stderr, start, &status, &plan.settings));
            }
            if let Ok(raw) = fs::read_to_string(&receipt)
                && let Ok(pid) = raw.trim().parse::<u32>()
                && pid > 1
                && lock(&self.service)?.owns_group_member(pid)
                && plan.ready(pid).is_ok()
            {
                self.remember_data(&plan.bin, fresh)?;
                require_active()?;
                let mut owner = lock(&self.service)?;
                owner.require_intent(*action)?;
                if owner.observe("Qdrant")?.state == Phase::Starting && owner.owns_group_member(pid)
                {
                    use std::io::Write;
                    let mut tmp = tempfile::NamedTempFile::new_in(&self.owner.path)?;
                    writeln!(tmp, "{pid}")?;
                    tmp.persist_noclobber(&pid_file).map_err(|e| e.error)?;
                    owner.ready(pid);
                    return Ok(owner.observe("Qdrant")?);
                }
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "ready",
                    "Qdrant did not confirm its assigned listeners and HTTP readiness",
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
}
impl ServiceProvider for QdrantModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let mut state = owner.observe("Qdrant")?;
        let mut runtime = lock(&self.runtime)?;
        if !owner.has_child() {
            if let Some(plan) = runtime.take() {
                let p = self.owner.path.join("qdrant.pid");
                if p.try_exists()? || p.is_symlink() {
                    flyenv_core::files::checked_private_file(&p, &self.owner.path)?;
                    if fs::read_to_string(&p)?.trim()
                        == fs::read_to_string(plan.work.path().join("launched.pid"))?.trim()
                    {
                        fs::remove_file(p)?;
                    }
                }
            }
        } else if state.state == Phase::Running
            && let Some(plan) = runtime.as_ref()
            && self.verified_installation(&plan.bin).ok().as_ref() != Some(&plan.install)
        {
            state.error = Some(format!(
                "The running Qdrant {} member no longer matches the installation at {}. Stop its owned process before starting another version.",
                plan.install.version,
                plan.bin.display()
            ));
        }
        Ok(state)
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        // Reject known ownership and reopen failures before changing the intent generation.
        self.verify_active_owner(action, bin)?;
        let _op = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        self.verify_active_owner(action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed Qdrant"))?;
        let old = self.status()?;
        let active = lock(&self.service)?.has_child();
        let _file = lock(&self.files)?;
        let switching = active && old.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new("inUse", "A different Qdrant version is running"));
        }
        // A named startup group can own a different version than the saved selection.
        if !active
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "Qdrant selection changed"));
        }
        self.verified_installation(bin)?;
        if active
            && !switching
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(old);
        }
        let plan = Arc::new(Plan::prepare(self, bin)?);
        let settings = &plan.settings;
        let current = lock(&self.runtime)?.clone();
        // Shared ports are still occupied by the old member. Check a changed
        // bind address separately before retiring a healthy server.
        if let Some(old) = current.as_ref()
            && let Some(host) = settings.host
            && old.settings.host != Some(host)
        {
            TcpListener::bind((host, 0))
                .map_err(|e| Error::new("listen", format!("Cannot bind Qdrant to {host}: {e}")))?;
        }
        let tcp = settings
            .tcp
            .iter()
            .copied()
            .filter(|port| {
                current
                    .as_ref()
                    .is_none_or(|p| !p.settings.tcp.contains(port))
            })
            .map(|port| {
                TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map_err(|e| {
                    Error::new("listen", format!("Cannot bind TCP 127.0.0.1:{port}: {e}"))
                })
            })
            .collect::<Result<Vec<_>>>()?;
        self.open_logs(&plan.install.version)?;
        // Asset preparation can outlive a configuration edit or package refresh.
        // Recheck both targets before relinquishing the current member.
        require_active()?;
        plan.require_launch(self)?;
        self.check_directory(&plan.bin)?;
        if switching && let Some(old) = current.as_ref() {
            old.require_launch(self)?;
            self.check_directory(&old.bin)?;
        }
        if active {
            self.stop(action)?;
        }
        let previous = current;
        drop(tcp);
        let mut intent = action;
        let failure = match self.start(plan, &mut intent) {
            Ok(status) => return Ok(status),
            Err(e) => e,
        };
        require_active()?;
        if matches!(failure.code, "superseded" | "closing") {
            return Err(failure);
        }
        if let Some(old) = previous {
            match self.start(old, &mut intent) {
                Ok(status) => {
                    return Err(Error::new(
                        failure.code,
                        format!(
                            "{}. Restored prior Qdrant member (PID {}).",
                            failure.message,
                            status.pid.unwrap_or_default()
                        ),
                    ));
                }
                Err(error) => {
                    require_active()?;
                    if matches!(error.code, "superseded" | "closing") {
                        return Err(error);
                    }
                    let message = format!(
                        "{}. Restoring prior Qdrant member failed: {}",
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

// A cancelled application must never enter recovery, even if a file check
// returned an interrupted I/O error while validating the candidate.
fn require_active() -> Result<()> {
    check_active().map_err(|e| Error::new("closing", e))
}

fn startup_error(
    stderr: &fs::File,
    start: u64,
    state: &ServiceStatus,
    settings: &settings::Settings,
) -> Error {
    use std::os::unix::fs::FileExt;
    let mut message = state
        .error
        .clone()
        .unwrap_or_else(|| "Qdrant exited during startup".into());
    let mut bytes = [0u8; 2048];
    if let Ok(meta) = stderr.metadata()
        && let Ok(len) = stderr.read_at(&mut bytes, start.max(meta.len().saturating_sub(2048)))
    {
        let mut detail = String::from_utf8_lossy(&bytes[..len]).into_owned();
        for secret in &settings.secrets {
            detail = detail.replace(secret, "[redacted]");
        }
        if !detail.trim().is_empty() {
            message.push('\n');
            message.push_str(detail.trim());
        }
    }
    Error::new("start", message)
}
