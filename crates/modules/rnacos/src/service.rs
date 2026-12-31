use super::plan::Plan;
use super::*;
use flyenv_core::download::managed_zip::directory_entry_matches;
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::{command::check_active, process::OwnedProcess};
use std::{
    net::{Ipv4Addr, TcpListener},
    process::Command,
    thread,
    time::{Duration, Instant},
};

impl RnacosModule {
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
                "Another R-Nacos installation owns the running member",
            ));
        }
        plan.require_current(self)?;
        let will_retire = matches!(
            action,
            ServiceAction::Restart | ServiceAction::RestartSaved { .. }
        ) || (action == ServiceAction::Start && bin != Some(plan.bin.as_path()));
        if will_retire {
            let pid_file = self.owner.path.join("rnacos.pid");
            flyenv_core::service_files::checked_private_file(&pid_file, &self.owner.path)?;
            if !lock(&plan.pid_file)?
                .as_ref()
                .is_some_and(|f| directory_entry_matches(&pid_file, f).unwrap_or(false))
                || fs::read_to_string(pid_file)?.trim().parse::<u32>().ok() != status.pid
            {
                return Err(Error::new("ownership", "The R-Nacos PID file changed"));
            }
            self.check_directory()?;
            self.open_logs(&plan.install.version)?;
        }
        Ok(())
    }
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut service = lock(&self.service)?;
            service.check_before_stop(action)?;
            #[cfg(windows)]
            service.stop_owned_job()?;
            #[cfg(unix)]
            if !service.begin_interrupt_stop()? {
                service.request_stop(|_| {
                    Err(Error::new("platform", "R-Nacos requires Unix supervision"))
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
                return Err(
                    lock(&self.service)?.stop_timeout("Waiting for the R-Nacos server to exit")
                );
            }
            thread::sleep(Duration::from_millis(35));
        }
    }
    fn start(&self, plan: Arc<Plan>, action: &mut ServiceAction) -> Result<ServiceStatus> {
        require_active()?;
        lock(&self.service)?.require_intent(*action)?;
        plan.require_current(self)?;
        if plan.pending().is_none() {
            self.begin_data(&plan.data)?;
        }
        let result = self.launch(plan, action);
        if result.is_err() && lock(&self.service)?.has_child() {
            self.stop(ServiceAction::Stop)?;
        }
        result
    }
    fn launch(&self, plan: Arc<Plan>, action: &mut ServiceAction) -> Result<ServiceStatus> {
        let home = self.owner.create_subdirectory(Path::new("home"))?;
        let work = plan.work.path();
        let receipt = work.join("launched.pid");
        let records = flyenv_core::service::DesktopPidFiles::service(&self.owner.path)?;
        let pid_file = self.owner.path.join("rnacos.pid");
        if pid_file.is_symlink() || pid_file.try_exists()? {
            return Err(Error::new(
                "ownership",
                "Resolve the existing R-Nacos PID file before starting",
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
                    .ok_or_else(|| Error::new("selection", "Missing R-Nacos bin directory"))?,
            )
            .envs(&plan.settings.env);
        flyenv_platform::process::service_environment(&mut cmd, &home, work)
            .env("RNACOS_DATA_DIR", &plan.data)
            .arg("-e")
            .arg(work.join("rnacos.env"));
        let (out, err) = self.open_logs(&plan.install.version)?;
        let start = err.metadata()?.len();
        let stderr = err.try_clone()?;
        {
            let mut service = lock(&self.service)?;
            service.require_intent(*action)?;
            require_active()?;
            plan.require_current(self)?;
            plan.before_spawn(self)?;
            let child = OwnedProcess::start_group(cmd, out, err, &receipt)?;
            service.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = action {
                *generation = service.observe("R-Nacos")?.generation;
            }
            service.attach_with_pid_files(child, records);
            *lock(&self.runtime)? = Some(plan.clone());
        }
        let launched = Instant::now();
        let until = launched + Duration::from_secs(30);
        loop {
            require_active()?;
            lock(&self.service)?.require_intent(*action)?;
            let status = self.status()?;
            if status.state != Phase::Starting {
                return Err(startup_error(&stderr, start, &status, &plan.settings));
            }
            if launched.elapsed() >= Duration::from_millis(1500)
                && let Ok(raw) = fs::read_to_string(&receipt)
                && let Ok(pid) = raw.trim().parse::<u32>()
                && pid > 1
                && lock(&self.service)?.owns_group_member(pid)
                && plan.ready(pid).is_ok()
            {
                require_active()?;
                let mut owner = lock(&self.service)?;
                owner.require_intent(*action)?;
                if owner.observe("R-Nacos")?.state == Phase::Starting
                    && owner.owns_group_member(pid)
                {
                    use std::io::Write;
                    let mut tmp = tempfile::NamedTempFile::new_in(&self.owner.path)?;
                    writeln!(tmp, "{pid}")?;
                    // A concurrent creator must not leave a data receipt or lose
                    // their PID file, even if it contains this child's number.
                    *lock(&plan.pid_file)? =
                        Some(tmp.persist_noclobber(&pid_file).map_err(|e| e.error)?);
                    plan.bind_data(self)?;
                    owner.ready(pid);
                    return Ok(owner.observe("R-Nacos")?);
                }
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "ready",
                    "R-Nacos did not confirm its assigned listeners and HTTP readiness",
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
}
impl ServiceProvider for RnacosModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let mut state = owner.observe("R-Nacos")?;
        let mut runtime = lock(&self.runtime)?;
        if !owner.has_child() {
            if let Some(plan) = runtime.take() {
                // A failed launch can leave either an empty directory or a
                // complete store. Only checkpoint files observed after exit.
                let checkpoint = if plan.pending().is_some()
                    || fs::read_dir(&plan.data).is_ok_and(|mut d| d.next().is_none())
                {
                    Ok(())
                } else {
                    self.remember_data()
                };
                let p = self.owner.path.join("rnacos.pid");
                if let Some(owned) = lock(&plan.pid_file)?.take()
                    && p.try_exists()?
                    && directory_entry_matches(&p, &owned)?
                {
                    flyenv_core::service_files::checked_private_file(&p, &self.owner.path)?;
                    if fs::read_to_string(&p)?.trim()
                        == fs::read_to_string(plan.work.path().join("launched.pid"))?.trim()
                    {
                        fs::remove_file(p)?;
                    }
                }
                checkpoint?;
            }
        } else if state.state == Phase::Running
            && let Some(plan) = runtime.as_ref()
            && self.verified_installation(&plan.bin).ok().as_ref() != Some(&plan.install)
        {
            state.error = Some(format!(
                "The running R-Nacos {} member no longer matches the installation at {}. Stop its owned process before starting another version.",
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
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed R-Nacos"))?;
        let old = self.status()?;
        let active = lock(&self.service)?.has_child();
        let _file = lock(&self.files)?;
        let switching = active && old.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new(
                "inUse",
                "A different R-Nacos version is running",
            ));
        }
        // A named startup group can own a different version than the saved selection.
        if !active
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "R-Nacos selection changed"));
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
                            "{}. Restored prior R-Nacos member (PID {}).",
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
                        "{}. Restoring prior R-Nacos member failed: {}",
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
    use flyenv_platform::process::read_log_at;
    let mut message = state
        .error
        .clone()
        .unwrap_or_else(|| "R-Nacos exited during startup".into());
    let mut bytes = [0u8; 2048];
    if let Ok(meta) = stderr.metadata()
        && let Ok(len) = read_log_at(
            stderr,
            &mut bytes,
            start.max(meta.len().saturating_sub(2048)),
        )
    {
        let mut detail = String::from_utf8_lossy(&bytes[..len]).into_owned();
        for (key, value) in &settings.env {
            if !value.is_empty()
                && ["PASSWORD", "TOKEN", "SECRET", "KEY"]
                    .iter()
                    .any(|x| key.to_ascii_uppercase().contains(x))
            {
                detail = detail.replace(value, "[redacted]");
            }
        }
        if !detail.trim().is_empty() {
            message.push('\n');
            message.push_str(detail.trim());
        }
    }
    Error::new("start", message)
}
