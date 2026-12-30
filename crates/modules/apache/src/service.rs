use super::{runtime::Runtime, *};
use flyenv_core::{files, service::OwnedService};
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::command::check_active;
#[cfg(not(target_os = "linux"))]
use flyenv_platform::process::OwnedProcess;
use flyenv_shared::Error;
use std::{
    fs,
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    os::unix::fs::FileExt,
    thread,
    time::{Duration, Instant},
};

impl ApacheModule {
    fn runtime_for(&self, bin: &Path) -> Result<Runtime> {
        let path = self.config_path(bin)?;
        let config = files::read_config(&path, &self.owner.path)?;
        self.prepare(bin, &document::runtime_settings(&config.text)?)
    }
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            owner.request_stop(|_| Err(Error::new("platform", "Apache needs Unix supervision")))?;
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let state = self.status()?;
            if state.state != Phase::Stopping {
                return Ok(state);
            }
            if Instant::now() >= deadline {
                return Err(Error::new("stopping", "Waiting for Apache workers to exit"));
            }
            thread::sleep(Duration::from_millis(35));
        }
    }
    fn start(&self, runtime: Runtime, action: ServiceAction) -> Result<ServiceStatus> {
        self.verified_bin(&runtime.bin)?;
        let mut probe = tempfile::Builder::new()
            .prefix("flyenv-ready-")
            .tempfile_in(self.owner.path.join("www"))?;
        let name = probe
            .path()
            .file_name()
            .ok_or_else(|| Error::new("path", "Invalid managed path"))?
            .to_string_lossy()
            .into_owned();
        probe.write_all(name.as_bytes())?;
        let port = runtime.port;
        let receipt = runtime.directory.path().join("launched.pid");
        let pidfile = runtime.directory.path().join("httpd.pid");
        let log_path = self.log_path("error")?;
        document::initialize(&log_path, b"")?;
        let log = files::append_log_handle(&log_path, &self.owner.path)?;
        let from = log.metadata()?.len();
        let mut cmd = runtime.command();
        cmd.args(["-D", "FOREGROUND"]);
        {
            let mut owner = lock(&self.service)?;
            owner.require_intent(action)?;
            check_active()?;
            #[cfg(target_os = "linux")]
            let process = {
                use flyenv_platform::helper::low_port::{self, Engine};
                low_port::start(
                    Engine::Apache,
                    runtime.listeners.iter().copied(),
                    &cmd,
                    &log,
                    &log,
                    &receipt,
                )?
            };
            #[cfg(not(target_os = "linux"))]
            let process =
                OwnedProcess::start_group(cmd, log.try_clone()?, log.try_clone()?, &receipt)?;
            owner.starting(&runtime.bin);
            owner.attach(process);
            *lock(&self.runtime)? = Some(runtime);
        }
        let until = Instant::now() + Duration::from_secs(6);
        loop {
            check_active()?;
            let state = self.status()?;
            if state.state != Phase::Starting {
                return Err(launch_error(
                    &log,
                    from,
                    state
                        .error
                        .unwrap_or_else(|| "Apache exited before serving HTTP".into()),
                ));
            }
            let pid = fs::read_to_string(&pidfile)
                .ok()
                .and_then(|s| s.trim().parse::<u32>().ok());
            if let Some(pid) = pid.filter(|p| *p > 1)
                && fs::read_to_string(&receipt).is_ok_and(|s| s.trim() == pid.to_string())
                && responds(port, &name)
            {
                let mut owner = lock(&self.service)?;
                if owner.observe("Apache")?.state == Phase::Starting {
                    owner.ready(pid);
                    return Ok(owner.observe("Apache")?);
                }
            }
            if Instant::now() >= until {
                return Err(launch_error(
                    &log,
                    from,
                    "Apache did not serve the private readiness document. See the error log."
                        .into(),
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
}

// The launch descriptor survives rename. Never reopen the path after an
// early exit, or append output belonging to a previous generation.
fn launch_error(log: &fs::File, from: u64, mut message: String) -> Error {
    let mut bytes = [0u8; 2048];
    if let Ok(meta) = log.metadata() {
        let offset = from.max(meta.len().saturating_sub(bytes.len() as u64));
        if let Ok(n) = log.read_at(&mut bytes, offset) {
            let skip = bytes[..n]
                .iter()
                .take(3)
                .take_while(|b| **b & 0xc0 == 0x80)
                .count();
            let tail = String::from_utf8_lossy(&bytes[skip..n]);
            if !tail.trim().is_empty() {
                message.push('\n');
                message.push_str(tail.trim());
            }
        }
    }
    Error::new("start", message)
}

fn responds(port: u16, token: &str) -> bool {
    let query = || -> std::io::Result<bool> {
        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        let timeout = Duration::from_millis(180);
        let mut socket = TcpStream::connect_timeout(&addr, timeout)?;
        socket.set_read_timeout(Some(timeout))?;
        socket.set_write_timeout(Some(timeout))?;
        write!(
            socket,
            "GET /{token} HTTP/1.0\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
        )?;
        let mut buf = Vec::new();
        socket.take(8192).read_to_end(&mut buf)?;
        let text = String::from_utf8_lossy(&buf);
        Ok(text.split_once("\r\n\r\n").is_some_and(|(headers, body)| {
            headers
                .lines()
                .next()
                .is_some_and(|line| line.split_whitespace().nth(1) == Some("200"))
                && body == token
        }))
    };
    query().unwrap_or(false)
}

impl CheckProvider for ApacheModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _guard = lock(&self.files)?;
        self.runtime_for(bin)?.validate()
    }
}
impl ServiceProvider for ApacheModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let state = owner.observe("Apache")?;
        if !owner.has_child() {
            lock(&self.runtime)?.take();
        }
        Ok(state)
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        self.control_bound(action, bin, false)
    }
}
impl ApacheModule {
    pub(super) fn control_bound(
        &self,
        action: ServiceAction,
        bin: Option<&Path>,
        running_site_owner: bool,
    ) -> Result<ServiceStatus> {
        let _op = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        let old = self.status()?;
        let active = lock(&self.service)?.has_child();
        let different = active && bin.is_some_and(|b| Some(b) != old.bin.as_deref());
        let switching = different && action == ServiceAction::Start;
        if different && !switching {
            return Err(Error::new(
                "inUse",
                "A different Apache installation is running",
            ));
        }
        if action == ServiceAction::Stop {
            return self.stop(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Choose an installed Apache"))?;
        let _files = lock(&self.files)?;
        if !switching
            && !running_site_owner
            && action != ServiceAction::StartVersion
            && self.selected()? != bin
        {
            return Err(Error::new("superseded", "Apache selection changed"));
        }
        if active
            && !switching
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(old);
        }
        self.reset_config(bin)?;
        let runtime = self.runtime_for(bin)?;
        runtime.validate()?;
        // httpd -t checks syntax without binding. Reserve a new port while the old
        // instance still serves, then release it immediately before Apache binds.
        let owned = lock(&self.runtime)?
            .as_ref()
            .map(|r| r.listeners.clone())
            .unwrap_or_default();
        let mut reservation = Vec::new();
        for port in runtime.listeners.difference(&owned) {
            match TcpListener::bind((Ipv4Addr::LOCALHOST, *port)) {
                Ok(listener) => reservation.push(listener),
                #[cfg(target_os = "linux")]
                Err(e) if flyenv_platform::helper::low_port::denied(*port, &e) => continue,
                Err(error) => {
                    return Err(Error::new(
                        "listen",
                        format!("Cannot bind 127.0.0.1:{port}: {error}"),
                    ));
                }
            }
        }
        let previous = if switching || running_site_owner {
            lock(&self.runtime)?.take()
        } else {
            None
        };
        if active && let Err(error) = self.stop(action) {
            if previous.is_some() && lock(&self.service)?.has_child() {
                *lock(&self.runtime)? = previous;
            }
            return Err(error);
        }
        drop(reservation);
        match self.start(runtime, action) {
            Ok(state) => Ok(state),
            Err(e) => {
                if lock(&self.service)?.has_child() {
                    self.stop(ServiceAction::Stop)?;
                }
                if let Some(previous) = previous
                    && e.code != "superseded"
                {
                    if let Err(restore) = self.start(previous, ServiceAction::StartVersion) {
                        if lock(&self.service)?.has_child() {
                            self.stop(ServiceAction::Stop)?;
                        }
                        let message = format!(
                            "Apache failed to apply the change: {}. Restoring the previous service failed: {}",
                            e.message, restore.message
                        );
                        lock(&self.service)?.failed(message.clone());
                        return Err(Error::new("recovery", message));
                    }
                    return Err(e);
                }
                if e.code != "superseded" {
                    lock(&self.service)?.failed(e.message.clone());
                }
                Err(e)
            }
        }
    }
}
