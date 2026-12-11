use super::{
    runtime::{Plan, responds},
    *,
};
use flyenv_core::files;
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::{command::check_active, process::OwnedProcess};
use flyenv_shared::Error;
use std::{
    fs::{self, File},
    net::TcpListener,
    os::unix::fs::OpenOptionsExt,
    thread,
    time::{Duration, Instant},
};

impl CaddyModule {
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            owner.request_stop(|_| Err(Error::new("platform", "Caddy needs Unix supervision")))?;
        }
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            let state = self.status()?;
            if state.state != Phase::Stopping {
                return Ok(state);
            }
            if Instant::now() >= deadline {
                return Err(Error::new("stopping", "Waiting for Caddy to exit"));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }

    fn start(&self, plan: Plan, action: ServiceAction) -> Result<ServiceStatus> {
        self.verified_bin(&plan.bin)?;
        let receipt = plan.directory.path().join("launched.pid");
        let addresses = plan.addresses.clone();
        let probe = plan.probe.clone();
        let log_path = self.log_path("error")?;
        let log = File::options()
            .append(true)
            .create(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(&log_path)?;
        files::checked_private_file(&log_path, &self.owner.path)?;
        {
            let mut owner = lock(&self.service)?;
            owner.require_intent(action)?;
            check_active()?;
            let child = OwnedProcess::start_group(
                plan.command(self, "run"),
                log.try_clone()?,
                log,
                &receipt,
            )?;
            owner.starting(&plan.bin);
            owner.attach(child);
            *lock(&self.runtime)? = Some(plan);
        }

        let deadline = Instant::now() + Duration::from_secs(6);
        loop {
            check_active()?;
            let state = self.status()?;
            if state.state != Phase::Starting {
                return Err(Error::new(
                    "start",
                    state
                        .error
                        .unwrap_or_else(|| "Caddy exited before serving HTTP".into()),
                ));
            }
            if let Some(pid) = fs::read_to_string(&receipt)
                .ok()
                .and_then(|text| text.trim().parse::<u32>().ok())
                .filter(|pid| *pid > 1)
                && addresses.iter().all(|address| responds(*address, &probe))
            {
                let mut owner = lock(&self.service)?;
                if owner.observe("Caddy")?.state == Phase::Starting {
                    owner.ready(pid);
                    return Ok(owner.observe("Caddy")?);
                }
            }
            if Instant::now() >= deadline {
                return Err(Error::new(
                    "start",
                    "Caddy did not answer the private HTTP readiness request. See caddy.log.",
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
}

impl CheckProvider for CaddyModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _guard = lock(&self.files)?;
        let plan = Plan::new(self, bin, &self.config_file("Caddyfile")?.text)?;
        Ok(plan
            .addresses
            .into_iter()
            .map(|address| address.to_string())
            .collect::<Vec<_>>()
            .join(", "))
    }
}

impl ServiceProvider for CaddyModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let status = owner.observe("Caddy")?;
        if !owner.has_child() {
            lock(&self.runtime)?.take();
        }
        Ok(status)
    }

    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _operation = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed Caddy"))?;
        let old = self.status()?;
        let active = lock(&self.service)?.has_child();
        let _files = lock(&self.files)?;
        if action != ServiceAction::StartVersion && self.selected()? != bin {
            return Err(Error::new(
                "superseded",
                "Caddy installation selection changed",
            ));
        }
        if active
            && old.bin.as_deref() == Some(bin)
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(old);
        }
        let plan = Plan::new(self, bin, &self.config_file("Caddyfile")?.text)?;
        let current = lock(&self.runtime)?
            .as_ref()
            .map(|plan| plan.addresses.clone())
            .unwrap_or_default();
        // Adapt/validate check the exact config but do not bind. Reserve only
        // the new endpoints while the healthy previous instance is still up.
        let reservations = plan
            .addresses
            .difference(&current)
            .map(|address| {
                TcpListener::bind(address)
                    .map_err(|err| Error::new("listen", format!("Cannot bind {address}: {err}")))
            })
            .collect::<Result<Vec<_>>>()?;
        if active {
            self.stop(action)?;
        }
        drop(reservations);
        match self.start(plan, action) {
            Ok(state) => Ok(state),
            Err(error) => {
                if lock(&self.service)?.has_child() {
                    self.stop(ServiceAction::Stop)?;
                }
                if error.code != "superseded" {
                    lock(&self.service)?.failed(error.message.clone());
                }
                Err(error)
            }
        }
    }
}
