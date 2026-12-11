use super::{document::Documents, options::Options, *};
use flyenv_core::service::OwnedService;
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::{command::check_active, process::OwnedProcess};
use flyenv_shared::Error;
use std::{
    fs,
    io::{Read, Seek, SeekFrom, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    process::Command,
    thread,
    time::{Duration, Instant},
};

fn identity(port: u16, expected_pid: u32, version: &str) -> bool {
    let read = || -> std::io::Result<bool> {
        let timeout = Duration::from_millis(300);
        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        let mut socket = TcpStream::connect_timeout(&addr, timeout)?;
        socket.set_read_timeout(Some(timeout))?;
        socket.set_write_timeout(Some(timeout))?;
        socket.write_all(b"version\r\nstats\r\nquit\r\n")?;
        let mut bytes = Vec::new();
        socket.take(128 * 1024).read_to_end(&mut bytes)?;
        let Ok(text) = std::str::from_utf8(&bytes) else {
            return Ok(false);
        };
        let mut lines = text.lines();
        let banner = format!("VERSION {version}");
        let pid = format!("STAT pid {expected_pid}");
        Ok(lines.next() == Some(banner.as_str())
            && text.ends_with("END\r\n")
            && lines.any(|v| v == pid))
    };
    read().unwrap_or(false)
}
fn startup_error(mut stderr: fs::File, offset: u64, state: &ServiceStatus) -> Error {
    let mut text = String::new();
    if let Ok(meta) = stderr.metadata() {
        let start = offset.max(meta.len().saturating_sub(8192));
        if stderr.seek(SeekFrom::Start(start)).is_ok() {
            let _ = stderr.take(8192).read_to_string(&mut text);
        }
    }
    let why = state.error.as_deref().unwrap_or("Memcached startup failed");
    let detail = text.trim();
    if detail.is_empty() {
        Error::new("start", why)
    } else {
        Error::new("start", format!("{why}\n{detail}"))
    }
}
impl MemcachedModule {
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            owner.request_stop(|_| {
                Err(Error::new("platform", "Memcached needs Unix supervision"))
            })?;
        }
        let deadline = Instant::now() + Duration::from_secs(6);
        loop {
            let state = self.status()?;
            if state.state != Phase::Stopping {
                return Ok(state);
            }
            if Instant::now() >= deadline {
                return Err(Error::new("stopping", "Waiting for Memcached to stop"));
            }
            thread::sleep(Duration::from_millis(30));
        }
    }
    fn launch(
        &self,
        action: ServiceAction,
        bin: &Path,
        doc: &Documents,
        settings: Options,
        reservation: Option<TcpListener>,
    ) -> Result<ServiceStatus> {
        self.documents(bin)?;
        let pidfile = self.runtime.path().join("memcached.pid");
        let receipt = self.runtime.path().join("launched.pid");
        for path in [&pidfile, &receipt] {
            if path.try_exists()? || path.is_symlink() {
                fs::remove_file(path)?;
            }
        }
        let out = self.log_file(&doc.stdout)?;
        let err = self.log_file(&doc.stderr)?;
        let offset = err.metadata()?.len();
        let diagnostic = fs::File::open(&doc.stderr)?;
        let mut cmd = Command::new(bin);
        cmd.args(&settings.args)
            .arg("-P")
            .arg(&pidfile)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("LC_ALL", "C")
            .current_dir(self.runtime.path());
        {
            let mut owner = lock(&self.service)?;
            owner.require_intent(action)?;
            drop(reservation);
            let child = OwnedProcess::start_group(cmd, out, err, &receipt)?;
            owner.starting(bin);
            owner.attach(child);
            *lock(&self.active_port)? = Some(settings.port);
        }
        let until = Instant::now() + Duration::from_secs(6);
        loop {
            check_active()?;
            let state = self.status()?;
            if state.state != Phase::Starting {
                return Err(startup_error(diagnostic, offset, &state));
            }
            let pid = fs::read_to_string(&receipt)
                .ok()
                .and_then(|s| s.trim().parse::<u32>().ok())
                .filter(|p| *p > 1);
            if let Some(pid) = pid
                && (!pidfile.try_exists()?
                    || fs::read_to_string(&pidfile).is_ok_and(|v| v.trim() == pid.to_string()))
                && identity(settings.port, pid, &doc.target.version)
            {
                let mut owner = lock(&self.service)?;
                if owner.observe("Memcached")?.state == Phase::Starting {
                    owner.ready(pid);
                    return Ok(owner.observe("Memcached")?);
                }
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "timeout",
                    "Memcached failed to confirm its version and owned process ID",
                ));
            }
            thread::sleep(Duration::from_millis(45));
        }
    }
}
impl CheckProvider for MemcachedModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _guard = lock(&self.files)?;
        let doc = self.documents(bin)?;
        let options = options::parse(&self.config_file(&doc)?.text)?;
        Ok(format!(
            "Memcached {} · 127.0.0.1:{} · UDP 0",
            doc.target.version, options.port
        ))
    }
}
impl ServiceProvider for MemcachedModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let state = owner.observe("Memcached")?;
        if !owner.has_child() {
            *lock(&self.active_port)? = None;
        }
        Ok(state)
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _op = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        let old = self.status()?;
        if action == ServiceAction::Stop {
            return self.stop(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Choose an installed Memcached"))?;
        let _guard = lock(&self.files)?;
        if action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "Memcached selection changed"));
        }
        let doc = self.documents(bin)?;
        let active = lock(&self.service)?.has_child();
        if active {
            if old.bin.as_deref() != Some(bin) {
                return Err(Error::new(
                    "inUse",
                    "A different Memcached installation owns this service",
                ));
            }
            if matches!(action, ServiceAction::Start | ServiceAction::StartVersion) {
                return Ok(old);
            }
        }
        let settings = options::parse(&self.config_file(&doc)?.text)?;
        let port = settings.port;
        let reservation =
            if *lock(&self.active_port)? == Some(port) {
                None
            } else {
                Some(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map_err(|e| {
                    Error::new("listen", format!("Cannot bind 127.0.0.1:{port}: {e}"))
                })?)
            };
        // Check both diagnostic sinks before releasing the current instance.
        for path in [&doc.stdout, &doc.stderr] {
            self.log_file(path)?;
        }
        if active {
            self.stop(action)?;
        }
        match self.launch(action, bin, &doc, settings, reservation) {
            Ok(state) => Ok(state),
            Err(e) => {
                if lock(&self.service)?.has_child() {
                    self.stop(ServiceAction::Stop)?;
                }
                if e.code != "superseded" {
                    lock(&self.service)?.failed(e.message.clone());
                }
                Err(e)
            }
        }
    }
}
