use super::plan::{Index, Plan};
use super::*;
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::{command::check_active, process::OwnedProcess};
use std::{
    net::{Ipv4Addr, TcpListener},
    process::Command,
    thread,
    time::{Duration, Instant},
};

impl TypesenseModule {
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        self.stop_with_timeout(action, Duration::from_secs(10))
    }

    pub(super) fn stop_with_timeout(
        &self,
        action: ServiceAction,
        timeout: Duration,
    ) -> Result<ServiceStatus> {
        {
            let mut service = lock(&self.service)?;
            service.check_before_stop(action)?;
            if !service.begin_interrupt_stop()? {
                service.request_stop(|_| {
                    Err(Error::new(
                        "platform",
                        "Typesense requires Unix supervision",
                    ))
                })?;
            }
        }
        let until = Instant::now() + timeout;
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= until {
                return Err(
                    lock(&self.service)?.stop_timeout("Waiting for the Typesense server to exit")
                );
            }
            thread::sleep(Duration::from_millis(35));
        }
    }
    fn record_start(&self, version: &str, stage: &str) -> Result<()> {
        let root = self.files_root()?;
        flyenv_core::files::append_log_line(
            &root.join("log/startup.log"),
            &root,
            &format!("Typesense {version} · {stage}"),
        )
    }
    fn start(
        &self,
        plan: Arc<Plan>,
        preflight: Index,
        action: &mut ServiceAction,
    ) -> Result<ServiceStatus> {
        if self.verified_version(&plan.bin)? != plan.version {
            return Err(Error::new(
                "selection",
                "The Typesense executable changed; refresh installed versions",
            ));
        }
        // A stop or port reservation may separate preparation from startup.
        preflight.before_launch(&plan)?;
        let index = plan.paths(self)?;
        let claim = if matches!(index, Index::Empty) {
            Some(flyenv_core::release_claim::ReleaseClaim::create(
                &plan.settings.data,
                &plan.version,
            )?)
        } else {
            None
        };
        let result = self.launch(plan, action, &index);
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
    fn launch(
        &self,
        plan: Arc<Plan>,
        action: &mut ServiceAction,
        index: &Index,
    ) -> Result<ServiceStatus> {
        let home = self.owner.create_subdirectory(Path::new("home"))?;
        let work = plan.work.path();
        let receipt = work.join("launched.pid");
        if receipt.try_exists()? {
            fs::remove_file(&receipt)?;
        }
        let mut cmd = Command::new(&plan.bin);
        cmd.env_clear()
            .current_dir(
                plan.bin
                    .parent()
                    .ok_or_else(|| Error::new("selection", "Missing Typesense directory"))?,
            )
            .env("HOME", home)
            .env("TMPDIR", work)
            .env("PATH", "/usr/bin:/bin")
            .arg(format!("--config={}", work.join("typesense.ini").display()))
            .arg(format!("--log-dir={}", plan.root.join("log").display()));
        // A failing executable may print its entire INI. Child output stays on an
        // unlinked private handle; expose only stable lifecycle diagnostics.
        let diag = tempfile::tempfile_in(work)?;
        self.record_start(&plan.version, "launch")?;
        {
            let mut service = lock(&self.service)?;
            service.require_intent(*action)?;
            check_active().map_err(|e| Error::new("closing", e))?;
            index.before_launch(&plan)?;
            let child = OwnedProcess::start_group(cmd, diag.try_clone()?, diag, &receipt)?;
            service.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = action {
                *generation = service.observe("Typesense")?.generation;
            }
            service.attach(child);
            *lock(&self.runtime)? = Some(plan.clone());
        }
        // ServiceStart keeps early exits in the current launch attempt for two
        // seconds, including a process that briefly opens a listening socket.
        let launched = Instant::now();
        let until = launched + Duration::from_secs(30);
        loop {
            check_active().map_err(|e| Error::new("closing", e))?;
            lock(&self.service)?.require_intent(*action)?;
            let status = self.status()?;
            if status.state != Phase::Starting {
                return Err(Error::new(
                    "start",
                    status
                        .error
                        .unwrap_or_else(|| "Typesense exited during startup; see its log".into()),
                ));
            }
            if launched.elapsed() >= Duration::from_secs(2)
                && let Ok(raw) = fs::read_to_string(&receipt)
                && let Ok(pid) = raw.trim().parse::<u32>()
                && pid > 1
                && lock(&self.service)?.owns_group_member(pid)
                && plan.ready(pid).is_ok()
            {
                let mut owner = lock(&self.service)?;
                owner.require_intent(*action)?;
                if owner.observe("Typesense")?.state == Phase::Starting
                    && owner.owns_group_member(pid)
                {
                    check_active().map_err(|e| Error::new("closing", e))?;
                    self.record_start(&plan.version, "ready")?;
                    index.ready(&plan)?;
                    owner.ready(pid);
                    return Ok(owner.observe("Typesense")?);
                }
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "ready",
                    "Typesense did not confirm its authenticated API and peering listeners",
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
}
impl CheckProvider for TypesenseModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _file = lock(&self.files)?;
        let (plan, _) = Plan::prepare(self, bin)?;
        Ok(format!(
            "Typesense {} · API 127.0.0.1:{} · Peering 127.0.0.1:{}",
            plan.version, plan.settings.api, plan.settings.peer
        ))
    }
}
impl ServiceProvider for TypesenseModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let state = owner.observe("Typesense")?;
        if !owner.has_child() {
            lock(&self.runtime)?.take();
        }
        Ok(state)
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _op = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed Typesense"))?;
        let old = self.status()?;
        let active = lock(&self.service)?.has_child();
        let _file = lock(&self.files)?;
        let switching = active && old.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new(
                "inUse",
                "A different Typesense version is running",
            ));
        }
        if !switching
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "Typesense selection changed"));
        }
        self.verified_version(bin)?;
        if active
            && !switching
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(old);
        }
        let (plan, preflight) = Plan::prepare(self, bin)?;
        let plan = Arc::new(plan);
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
        // A replaced store must fail while the active process can still run.
        plan.check_binding()?;
        let previous = lock(&self.runtime)?.take();
        if active && let Err(error) = self.stop(action) {
            if lock(&self.service)?.has_child() {
                *lock(&self.runtime)? = previous;
            }
            return Err(error);
        }
        drop(reservations);
        let mut intent = action;
        let release = plan.version.clone();
        let failure = match self.start(plan, preflight, &mut intent) {
            Ok(status) => return Ok(status),
            Err(e) => e,
        };
        let _ = self.record_start(&release, failure.code);
        if matches!(failure.code, "superseded" | "closing") {
            return Err(failure);
        }
        if let Some(old) = previous {
            match self.start(old, Index::Known, &mut intent) {
                Ok(status) => {
                    return Err(Error::new(
                        failure.code,
                        format!(
                            "{}. Restored prior Typesense index (PID {}).",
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
                        "{}. Restoring prior Typesense index failed: {}",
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
