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

impl EtcdModule {
    pub(super) fn verify_active_owner(
        &self,
        action: ServiceAction,
        bin: Option<&Path>,
    ) -> Result<()> {
        if action == ServiceAction::Stop && bin.is_none() {
            return Ok(());
        }
        if self.status()?.state != Phase::Running {
            return Ok(());
        }
        let Some(plan) = lock(&self.runtime)?.clone() else {
            return Ok(());
        };
        if action == ServiceAction::Stop && bin != Some(plan.bin.as_path()) {
            return Err(Error::new(
                "superseded",
                "Another etcd installation owns the running member",
            ));
        }
        plan.require_current(self)?;
        let will_retire = matches!(
            action,
            ServiceAction::Restart | ServiceAction::RestartSaved { .. }
        ) || (action == ServiceAction::Start && bin != Some(plan.bin.as_path()));
        if will_retire {
            plan.paths(&self.owner, super::plan::ProfileAccess::Reopen)?;
            self.open_logs(&plan.version)?;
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
            if !service.begin_graceful_stop()? {
                service.request_stop(|_| {
                    Err(Error::new("platform", "Etcd requires Unix supervision"))
                })?;
            }
        }
        let until = Instant::now() + Duration::from_secs(10);
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= until {
                return Err(
                    lock(&self.service)?.stop_timeout("Waiting for the Etcd server to exit")
                );
            }
            thread::sleep(Duration::from_millis(35));
        }
    }
    fn start(&self, plan: Arc<Plan>, action: &mut ServiceAction) -> Result<ServiceStatus> {
        plan.require_current(self)?;
        let claim = plan.paths(&self.owner, super::plan::ProfileAccess::Launch)?;
        let result = self.launch(plan, action);
        if result.is_err() {
            if lock(&self.service)?.has_child() {
                self.stop(ServiceAction::Stop)?;
            }
            if let Some(claim) = claim {
                claim.relinquish()?;
            }
        }
        result
    }
    fn launch(&self, plan: Arc<Plan>, action: &mut ServiceAction) -> Result<ServiceStatus> {
        let home = self.owner.create_subdirectory(Path::new("home"))?;
        let work = plan.work.path();
        let receipt = work.join("launched.pid");
        let records = flyenv_core::service::DesktopPidFiles::service(&self.owner.path)?;
        if receipt.try_exists()? {
            fs::remove_file(&receipt)?;
        }
        let mut cmd = Command::new(&plan.bin);
        cmd.env_clear().current_dir(
            plan.bin
                .parent()
                .ok_or_else(|| Error::new("selection", "Missing etcd bin directory"))?,
        );
        flyenv_platform::process::service_environment(&mut cmd, &home, work)
            .arg("--config-file")
            .arg(work.join("etcd.yaml"));
        let (out, err) = self.open_logs(&plan.version)?;
        let current_output = [
            (out.try_clone()?, out.metadata()?.len()),
            (err.try_clone()?, err.metadata()?.len()),
        ];
        {
            let mut service = lock(&self.service)?;
            service.require_intent(*action)?;
            check_active()?;
            plan.before_spawn()?;
            plan.require_current(self)?;
            let child = OwnedProcess::start_group(cmd, out, err, &receipt)?;
            service.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = action {
                *generation = service.observe("Etcd")?.generation;
            }
            service.attach_with_pid_files(child, records);
            *lock(&self.runtime)? = Some(plan.clone());
        }
        let launched = Instant::now();
        let until = launched + Duration::from_secs(30);
        loop {
            check_active()?;
            lock(&self.service)?.require_intent(*action)?;
            let status = self.status()?;
            if status.state != Phase::Starting {
                return Err(startup_error(&current_output, &status));
            }
            if launched.elapsed() >= Duration::from_millis(2000)
                && let Ok(raw) = fs::read_to_string(&receipt)
                && let Ok(pid) = raw.trim().parse::<u32>()
                && pid > 1
                && lock(&self.service)?.owns_group_member(pid)
                && plan.ready(pid).is_ok()
            {
                // Bind a new member only once both owned listeners are ready.
                plan.paths(&self.owner, super::plan::ProfileAccess::Reopen)?;
                let mut owner = lock(&self.service)?;
                owner.require_intent(*action)?;
                if owner.observe("Etcd")?.state == Phase::Starting && owner.owns_group_member(pid) {
                    check_active()?;
                    plan.bind(self)?;
                    owner.ready(pid);
                    return Ok(owner.observe("Etcd")?);
                }
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "ready",
                    "Etcd did not confirm its healthy client and peer listeners",
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
}
impl CheckProvider for EtcdModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _file = lock(&self.files)?;
        let plan = Plan::prepare(self, bin)?;
        Ok(format!(
            "Etcd {} · API 127.0.0.1:{} · Peering 127.0.0.1:{}",
            plan.version, plan.settings.api, plan.settings.peer
        ))
    }
}
impl ServiceProvider for EtcdModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let mut state = owner.observe("Etcd")?;
        let mut runtime = lock(&self.runtime)?;
        if !owner.has_child() {
            runtime.take();
        } else if state.state == Phase::Running
            && let Some(plan) = runtime.as_ref()
            && !lock(&self.verified)?
                .get(&plan.bin)
                .is_some_and(|installed| plan.matches(installed))
        {
            state.error = Some(format!(
                "The running etcd {} member no longer matches the installation at {}. Stop its owned process before starting another version.",
                plan.version,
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
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed Etcd"))?;
        let old = self.status()?;
        let active = lock(&self.service)?.has_child();
        let _file = lock(&self.files)?;
        let switching = active && old.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new("inUse", "A different Etcd version is running"));
        }
        if !switching
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "Etcd selection changed"));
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
        let current = lock(&self.runtime)?
            .as_ref()
            .map(|p| [p.settings.api, p.settings.peer]);
        let reservations = [settings.api, settings.peer]
            .into_iter()
            .filter(|port| current.is_none_or(|ports| !ports.contains(port)))
            .map(|port| {
                TcpListener::bind((Ipv4Addr::LOCALHOST, port))
                    .map_err(|e| Error::new("listen", format!("Cannot bind 127.0.0.1:{port}: {e}")))
            })
            .collect::<Result<Vec<_>>>()?;
        self.open_logs(&plan.version)?;
        let previous = lock(&self.runtime)?.take();
        if active && let Err(error) = self.stop(action) {
            if lock(&self.service)?.has_child() {
                *lock(&self.runtime)? = previous;
            }
            return Err(error);
        }
        drop(reservations);
        let mut intent = action;
        let failure = match self.start(plan, &mut intent) {
            Ok(status) => return Ok(status),
            Err(e) => e,
        };
        if matches!(failure.code, "superseded" | "closing") {
            return Err(failure);
        }
        if let Some(old) = previous {
            match self.start(old, &mut intent) {
                Ok(status) => {
                    return Err(Error::new(
                        failure.code,
                        format!(
                            "{}. Restored prior etcd member (PID {}).",
                            failure.message,
                            status.pid.unwrap_or_default()
                        ),
                    ));
                }
                Err(error) => {
                    if matches!(error.code, "superseded" | "closing") {
                        return Err(error);
                    }
                    let message = format!(
                        "{}. Restoring prior etcd member failed: {}",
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

fn startup_error(streams: &[(fs::File, u64)], state: &ServiceStatus) -> Error {
    use flyenv_platform::process::read_log_at;
    let mut message = state
        .error
        .clone()
        .unwrap_or_else(|| "etcd exited during startup".into());
    for (file, start) in streams {
        if let Ok(meta) = file.metadata() {
            let mut bytes = [0u8; 2048];
            if let Ok(len) = read_log_at(
                file,
                &mut bytes,
                (*start).max(meta.len().saturating_sub(2048)),
            ) {
                let text = String::from_utf8_lossy(&bytes[..len]);
                if !text.trim().is_empty() {
                    message.push('\n');
                    message.push_str(text.trim());
                }
            }
        }
    }
    Error::new("start", message)
}
