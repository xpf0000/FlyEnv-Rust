use super::plan::Plan;
use super::*;
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::{command::check_active, process::OwnedProcess};
use std::{
    net::{Ipv4Addr, TcpListener, UdpSocket},
    process::Command,
    thread,
    time::{Duration, Instant},
};

impl ConsulModule {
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
                "Another Consul installation owns the running member",
            ));
        }
        plan.require_current(self)?;
        let will_retire = matches!(
            action,
            ServiceAction::Restart | ServiceAction::RestartSaved { .. }
        ) || (action == ServiceAction::Start && bin != Some(plan.bin.as_path()));
        if will_retire {
            self.check_directory(&plan.data, plan.install.major())?;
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
                    Err(Error::new("platform", "Consul requires Unix supervision"))
                })?;
            }
        }
        self.wait_stopped(Duration::from_secs(60))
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
                    "Waiting for the Consul server to exit",
                ));
            }
            thread::sleep(Duration::from_millis(35));
        }
    }
    fn start(&self, plan: Arc<Plan>, action: &mut ServiceAction) -> Result<ServiceStatus> {
        require_active()?;
        lock(&self.service)?.require_intent(*action)?;
        plan.require_current(self)?;
        let claim = self.claim(&plan.data, plan.install.major())?;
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
        let pid_file = self.owner.path.join("consul.pid");
        if pid_file.is_symlink() || pid_file.try_exists()? {
            return Err(Error::new(
                "ownership",
                "Resolve the existing Consul PID file before starting",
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
                    .ok_or_else(|| Error::new("selection", "Missing Consul bin directory"))?,
            )
            .env("HOME", home)
            .env("TMPDIR", work)
            .env("PATH", "/usr/bin:/bin")
            .arg("agent")
            .arg(format!(
                "-config-file={}",
                work.join("consul.json").display()
            ))
            .arg(format!("-data-dir={}", plan.data.display()))
            .arg(format!(
                "-log-file={}",
                self.owner.path.join("consul.log").display()
            ))
            .arg("-bind=127.0.0.1")
            .arg(format!("-pid-file={}", pid_file.display()));
        let (out, err) = self.open_logs(&plan.install.version)?;
        let current_output = [
            (out.try_clone()?, out.metadata()?.len()),
            (err.try_clone()?, err.metadata()?.len()),
        ];
        {
            let mut service = lock(&self.service)?;
            service.require_intent(*action)?;
            require_active()?;
            plan.require_current(self)?;
            let child = OwnedProcess::start_group(cmd, out, err, &receipt)?;
            service.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = action {
                *generation = service.observe("Consul")?.generation;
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
                return Err(startup_error(&current_output, &status));
            }
            if let Ok(raw) = fs::read_to_string(&receipt)
                && let Ok(pid) = raw.trim().parse::<u32>()
                && pid > 1
                && lock(&self.service)?.owns_group_member(pid)
                && flyenv_core::files::checked_private_file(&pid_file, &self.owner.path).is_ok()
                && fs::read_to_string(&pid_file).is_ok_and(|v| v.trim() == pid.to_string())
                && plan.ready(pid).is_ok()
            {
                self.remember_node(&plan.data, plan.install.major())?;
                let mut owner = lock(&self.service)?;
                owner.require_intent(*action)?;
                if owner.observe("Consul")?.state == Phase::Starting && owner.owns_group_member(pid)
                {
                    owner.ready(pid);
                    return Ok(owner.observe("Consul")?);
                }
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "ready",
                    "Consul did not confirm its assigned listeners and local leader",
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
}
impl CheckProvider for ConsulModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _file = lock(&self.files)?;
        let plan = Plan::prepare(self, bin)?;
        Ok(format!(
            "Consul {} · HTTP 127.0.0.1:{} · Server 127.0.0.1:{}",
            plan.install.version, plan.settings.http, plan.settings.server
        ))
    }
}
impl ServiceProvider for ConsulModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let mut state = owner.observe("Consul")?;
        let mut runtime = lock(&self.runtime)?;
        if !owner.has_child() {
            runtime.take();
        } else if state.state == Phase::Running
            && let Some(plan) = runtime.as_ref()
            && self.verified_installation(&plan.bin).ok().as_ref() != Some(&plan.install)
        {
            state.error = Some(format!(
                "The running Consul {} member no longer matches the installation at {}. Stop its owned process before starting another version.",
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
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed Consul"))?;
        let old = self.status()?;
        let active = lock(&self.service)?.has_child();
        let _file = lock(&self.files)?;
        let switching = active && old.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new("inUse", "A different Consul version is running"));
        }
        // A named startup group can own a different version than the saved selection.
        if !active
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "Consul selection changed"));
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
        let udp = settings
            .udp
            .iter()
            .copied()
            .filter(|port| {
                current
                    .as_ref()
                    .is_none_or(|p| !p.settings.udp.contains(port))
            })
            .map(|port| {
                UdpSocket::bind((Ipv4Addr::LOCALHOST, port)).map_err(|e| {
                    Error::new("listen", format!("Cannot bind UDP 127.0.0.1:{port}: {e}"))
                })
            })
            .collect::<Result<Vec<_>>>()?;
        self.open_logs(&plan.install.version)?;
        if active {
            self.stop(action)?;
        }
        let previous = current;
        drop((tcp, udp));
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
                            "{}. Restored prior Consul member (PID {}).",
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
                        "{}. Restoring prior Consul member failed: {}",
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

fn startup_error(streams: &[(fs::File, u64)], state: &ServiceStatus) -> Error {
    use std::os::unix::fs::FileExt;
    let mut message = state
        .error
        .clone()
        .unwrap_or_else(|| "Consul exited during startup".into());
    for (file, start) in streams {
        if let Ok(meta) = file.metadata() {
            let mut bytes = [0u8; 2048];
            if let Ok(len) = file.read_at(&mut bytes, (*start).max(meta.len().saturating_sub(2048)))
            {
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Checks the original 16 second SIGINT delay with an owned process"]
    fn delayed_interrupt_retains_pid_until_exit() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let module = ConsulModule::new(
            &root,
            Arc::new(VersionCache::new(root.clone())),
            Arc::default(),
        )
        .unwrap();
        let receipt = root.join("receipt");
        let bin = Path::new("/usr/bin/python3");
        let mut cmd = Command::new(bin);
        cmd.env_clear()
            .env("HOME", &root)
            .env("TMPDIR", &root)
            .current_dir(&root)
            .args([
                "-B",
                "-c",
                r#"import os,signal,sys,time
def stop(*_):
    time.sleep(16)
    sys.exit(1)
signal.signal(signal.SIGINT,stop)
with open('ready','w') as f: f.write(str(os.getpid()))
time.sleep(35)"#,
            ]);
        let child = OwnedProcess::start_group(
            cmd,
            fs::File::create(root.join("out")).unwrap(),
            fs::File::create(root.join("err")).unwrap(),
            &receipt,
        )
        .unwrap();
        let until = Instant::now() + Duration::from_secs(10);
        let pid = loop {
            if let Some(pid) = fs::read_to_string(root.join("ready"))
                .ok()
                .and_then(|s| s.parse().ok())
            {
                break pid;
            }
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(35));
        };
        assert!(child.owns_group_member(pid));
        let start = Instant::now();
        {
            let mut owner = lock(&module.service).unwrap();
            owner.starting(bin);
            owner.attach(child);
            owner.ready(pid);
            assert!(owner.begin_interrupt_stop().unwrap());
        }
        assert_eq!(
            module
                .wait_stopped(Duration::from_millis(70))
                .unwrap_err()
                .code,
            "stopping"
        );
        let waiting = module.status().unwrap();
        assert_eq!(waiting.pid, Some(pid));
        assert_eq!(waiting.state, Phase::Stopping);
        let done = module.control(ServiceAction::Stop, None).unwrap();
        assert!(start.elapsed() >= Duration::from_secs(16));
        assert_eq!(done.state, Phase::Stopped);
        assert_eq!(done.pid, None);
    }
}
