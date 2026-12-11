use super::*;
pub(super) use crate::launch::Plan;
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::command::check_active;
use std::{
    net::{Ipv4Addr, TcpListener},
    thread,
    time::{Duration, Instant},
};
fn stop_broker(service: &mut OwnedService) -> Result<()> {
    if !service.begin_graceful_stop()? {
        service
            .request_stop(|_| Err(Error::new("platform", "RabbitMQ requires Unix supervision")))?;
    }
    Ok(())
}

impl RabbitMQModule {
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut service = lock(&self.service)?;
            service.check_before_stop(action)?;
            stop_broker(&mut service)?;
        }
        let until = Instant::now() + Duration::from_secs(30);
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "stopping",
                    "Waiting for the RabbitMQ server to exit",
                ));
            }
            thread::sleep(Duration::from_millis(35));
        }
    }
    pub(super) fn web_url(&self) -> Result<Option<String>> {
        let _guard = lock(&self.operation)?;
        let state = self.status()?;
        let Some(pid) = state.pid.filter(|_| state.state == Phase::Running) else {
            return Ok(None);
        };
        let plan = lock(&self.runtime)?
            .clone()
            .ok_or_else(|| Error::new("ownership", "RabbitMQ runtime is missing"))?;
        if Path::new(&self.get_preferences()?.selected) != plan.install.bin {
            return Ok(None);
        }
        let registry = lock(&self.epmd)?;
        plan.ready(
            pid,
            registry
                .as_ref()
                .ok_or_else(|| Error::new("ownership", "Private EPMD is absent"))?
                .pid,
        )?;
        Ok(Some(format!("http://127.0.0.1:{}/", plan.settings.web)))
    }
    fn start(&self, plan: Arc<Plan>, action: &mut ServiceAction) -> Result<ServiceStatus> {
        self.installation(&plan.install.bin)?;
        let registry_pid;
        {
            let mut service = lock(&self.service)?;
            service.require_intent(*action)?;
            check_active()?;
            let (epmd, child) = plan.launch(&self.owner.path)?;
            registry_pid = epmd.pid;
            service.starting(&plan.install.bin);
            if let ServiceAction::RestartSaved { generation } = action {
                *generation = service.observe("RabbitMQ")?.generation;
            }
            service.attach(child);
            *lock(&self.epmd)? = Some(epmd);
            *lock(&self.runtime)? = Some(plan.clone());
        }
        let until = Instant::now() + Duration::from_secs(45);
        loop {
            check_active()?;
            lock(&self.service)?.require_intent(*action)?;
            let status = self.status()?;
            if status.state != Phase::Starting {
                return Err(Error::new(
                    "start",
                    status
                        .error
                        .unwrap_or_else(|| "RabbitMQ exited during startup; see its log".into()),
                ));
            }
            if let Some(pid) = plan.broker_pid()
                && lock(&self.service)?.owns_group_member(pid)
                && plan.ready(pid, registry_pid).is_ok()
            {
                let mut owner = lock(&self.service)?;
                owner.require_intent(*action)?;
                if owner.observe("RabbitMQ")?.state == Phase::Starting {
                    owner.ready(pid);
                    return Ok(owner.observe("RabbitMQ")?);
                }
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "ready",
                    "RabbitMQ did not confirm its four loopback listeners; inspect its startup logs",
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
}
impl CheckProvider for RabbitMQModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _file = lock(&self.files)?;
        let install = self.installation(bin)?;
        let plan = Plan::prepare(self, install)?;
        Ok(format!(
            "RabbitMQ {} · {} · AMQP 127.0.0.1:{} · management 127.0.0.1:{}",
            plan.install.version, plan.settings.name, plan.settings.amqp, plan.settings.web
        ))
    }
}
impl ServiceProvider for RabbitMQModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let mut state = owner.observe("RabbitMQ")?;
        let mut registry = lock(&self.epmd)?;
        if let Some(companion) = registry.as_mut() {
            if owner.has_child() && state.state != Phase::Stopping && !companion.alive()? {
                // This registration belongs to the current broker. Keep the cause while
                // BEAM flushes its store, including across independent status requests.
                companion.exited_before_broker = true;
                stop_broker(&mut owner)?;
                state = owner.observe("RabbitMQ")?;
            }
            if companion.exited_before_broker {
                let reason = "Private RabbitMQ EPMD exited";
                if owner.has_child() {
                    state.error = Some(reason.into());
                } else {
                    owner.failed(reason.into());
                    state = owner.observe("RabbitMQ")?;
                }
            }
        }
        if !owner.has_child() {
            if let Some(mut companion) = registry.take() {
                companion.stop()?;
            }
            lock(&self.runtime)?.take();
        }
        Ok(state)
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _op = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed RabbitMQ"))?;
        let old = self.status()?;
        if old.state == Phase::Stopping {
            return Err(Error::new(
                "stopping",
                "Waiting for the RabbitMQ broker to finish stopping",
            ));
        }
        let active = lock(&self.service)?.has_child();
        let _file = lock(&self.files)?;
        let switching = active && old.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new(
                "inUse",
                "A different RabbitMQ version is running",
            ));
        }
        if !switching
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "RabbitMQ selection changed"));
        }
        let install = self.installation(bin)?;
        if active
            && !switching
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(old);
        }
        let plan = Arc::new(Plan::prepare(self, install)?);
        let current = lock(&self.runtime)?.as_ref().map(|p| p.settings.ports());
        let reservations = plan
            .settings
            .ports()
            .into_iter()
            .filter(|port| current.is_none_or(|ports| !ports.contains(port)))
            .map(|port| {
                TcpListener::bind((Ipv4Addr::LOCALHOST, port))
                    .map_err(|e| Error::new("listen", format!("Cannot bind 127.0.0.1:{port}: {e}")))
            })
            .collect::<Result<Vec<_>>>()?;
        let previous = lock(&self.runtime)?.clone();
        if active && let Err(error) = self.stop(action) {
            if lock(&self.service)?.has_child() {
                *lock(&self.runtime)? = previous;
            }
            return Err(error);
        }
        drop(reservations);
        let mut intent = action;
        let failure = match self.start(plan.clone(), &mut intent) {
            Ok(status) => return Ok(status),
            Err(e) => e,
        };
        if lock(&self.service)?.has_child() {
            self.stop(ServiceAction::Stop)?;
        }
        // Preserve the failed launcher's diagnostic before rollback reopens same-version logs.
        let failure = if failure.code == "start" {
            use std::io::{Read, Seek, SeekFrom};
            let path = &plan.docs.err;
            let diagnostic = (|| -> std::io::Result<String> {
                let mut f = fs::File::open(path)?;
                let offset = f.metadata()?.len().saturating_sub(2048);
                f.seek(SeekFrom::Start(offset))?;
                let mut content = Vec::new();
                f.take(2048).read_to_end(&mut content)?;
                Ok(String::from_utf8_lossy(&content)
                    .lines()
                    .filter(|line| {
                        !["cookie", "password", "token"]
                            .iter()
                            .any(|word| line.to_ascii_lowercase().contains(word))
                    })
                    .collect::<Vec<_>>()
                    .join("\n"))
            })()
            .unwrap_or_default();
            if diagnostic.trim().is_empty() {
                failure
            } else {
                Error::new(
                    failure.code,
                    format!("{}: {}", failure.message, diagnostic.trim()),
                )
            }
        } else {
            failure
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
                            "{}. Restored prior RabbitMQ node (PID {}).",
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
                        "{}. Restoring prior RabbitMQ node failed: {}",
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
