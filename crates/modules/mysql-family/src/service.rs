use super::{document::Documents, *};
use flyenv_core::service::OwnedService;
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::command::{check_active, isolated_output};
use flyenv_shared::Error;
use std::{
    fs::{self, File},
    io::Write,
    net::TcpListener,
    thread,
    time::{Duration, Instant},
};

impl SqlModule {
    pub(super) fn validate_native(&self, doc: &Documents, text: &str) -> Result<()> {
        if text.len() > 8 * 1024 * 1024 {
            return Err(Error::new("size", "SQL configuration exceeds 8 MiB"));
        }
        let mut temp = tempfile::NamedTempFile::new_in(&self.owner.path)?;
        temp.write_all(text.as_bytes())?;
        let output = isolated_output(
            runtime::command(&doc.bin)
                .arg(format!("--defaults-file={}", temp.path().display()))
                .args(["--verbose", "--help"])
                .current_dir(self.sockets.path())
                .env("HOME", self.sockets.path())
                .env("LC_ALL", "C"),
            Duration::from_secs(8),
            || Ok(()),
        )?;
        if !output.status.success()
            || String::from_utf8_lossy(&output.stderr)
                .lines()
                .any(|l| l.contains("[ERROR]"))
        {
            return Err(Error::new(
                "config",
                "The selected SQL engine rejected this configuration",
            ));
        }
        Ok(())
    }
    fn checked_config(&self, doc: &Documents) -> Result<(u16, PathBuf, String)> {
        doc.require_managed(&self.owner.path)?;
        let text = self.config_file(doc)?.text;
        let (port, socket) = doc.endpoint(&text)?;
        self.validate_native(doc, &text)?;
        self.checked_optional(&doc.error)?;
        self.checked_optional(&doc.slow)?;
        Ok((port, socket, text))
    }
    fn bind_port(&self, port: u16) -> Result<()> {
        if lock(&self.active_endpoint)?.as_ref().map(|e| e.0) != Some(port) {
            TcpListener::bind(("127.0.0.1", port)).map_err(|e| {
                Error::new("port", format!("Cannot bind loopback port {port}: {e}"))
            })?;
        }
        Ok(())
    }
    pub(super) fn ensure_cold(&self, doc: &Documents) -> Result<()> {
        doc.require_managed(&self.owner.path)?;
        let path = doc.data.join(".flyenv-server.pid");
        if path.try_exists()? || path.is_symlink() {
            self.checked_optional(&path)?;
            let saved = fs::read_to_string(&path)?;
            let pid = saved
                .trim()
                .parse::<u32>()
                .ok()
                .filter(|p| *p > 1 && *p < i32::MAX as u32)
                .ok_or_else(|| Error::new("ownership", "Unknown SQL PID record"))?;
            // This call only checks existence. A recycled PID is conservatively treated as live.
            // SAFETY: positive PID, signal zero.
            let alive = unsafe { libc::kill(pid as i32, 0) } == 0;
            if alive || std::io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH) {
                return Err(Error::new(
                    "inUse",
                    "A live process occupies this SQL profile",
                ));
            }
        }
        socket::available(&doc.target.socket)
    }
    fn request_stop(&self, action: ServiceAction) -> Result<()> {
        let mut owner = lock(&self.service)?;
        owner.check_before_stop(action)?;
        owner.request_stop(|_| Err(Error::new("platform", "Unix SQL supervision required")))
    }
    fn wait_stopped(&self) -> Result<ServiceStatus> {
        let until = Instant::now() + Duration::from_secs(30);
        loop {
            let state = self.status()?;
            if state.state != Phase::Stopping {
                return Ok(state);
            }
            if Instant::now() >= until {
                return Err(Error::new("stopping", "Waiting for SQL shutdown"));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        self.request_stop(action)?;
        self.wait_stopped()
    }
    fn resolve(&self, action: ServiceAction, bin: &Path) -> Result<Documents> {
        if action == ServiceAction::StartVersion {
            self.documents(bin)
        } else {
            self.selected(Some(bin))
        }
    }
    pub(super) fn runtime(&self, action: ServiceAction, bin: &Path, target: &str) -> Result<()> {
        let guard = lock(&self.files)?;
        let mut doc = self.resolve(action, bin)?;
        if doc.target.kind != target {
            return Err(Error::new("superseded", "SQL configuration changed"));
        }
        let (port, socket, text) = self.checked_config(&doc)?;
        socket::available(&socket)?;
        self.bind_port(port)?;
        self.ensure_cold(&doc)?;
        self.prepare(&doc)?;
        // Bootstrap uses only the private endpoint. Recheck after initialization.
        socket::available(&socket)?;
        doc.target.socket = socket;
        let receipt = self.sockets.path().join("child.pid");
        if receipt.try_exists()? {
            fs::remove_file(&receipt)?;
        }
        let record = doc.data.join(".flyenv-server.pid");
        // Launch precisely the approved bytes even if an external editor replaces my-X.Y.cnf.
        let mut draft = tempfile::NamedTempFile::new_in(self.sockets.path())?;
        draft.write_all(text.as_bytes())?;
        let snapshot = self.sockets.path().join("runtime.cnf");
        draft.persist(&snapshot).map_err(|e| e.error)?;
        let mut args = self.server_args(&doc, &doc.data, &doc.error, &record, Some(&snapshot));
        args.push(format!("--slow-query-log-file={}", doc.slow.display()).into());
        let log = File::options().append(true).create(true).open(&doc.error)?;
        {
            let mut owner = lock(&self.service)?;
            owner.require_intent(action)?;
            owner.starting(bin);
            owner.attach(self.launch(&doc, &args, &doc.data, log, &receipt)?);
            *lock(&self.active_endpoint)? = Some((port, doc.target.socket.clone()));
        }
        drop(guard);
        let until = Instant::now() + Duration::from_secs(25);
        loop {
            check_active()?;
            if self.status()?.state == Phase::Error {
                return Err(Error::new(
                    "service",
                    "SQL server exited; see the selected error log",
                ));
            }
            if let Some(pid) = self.probe(&doc, &doc.data, &receipt, &record, port)? {
                lock(&self.service)?.ready(pid);
                return Ok(());
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "timeout",
                    "SQL server did not confirm its authenticated version, port and data directory",
                ));
            }
            thread::sleep(Duration::from_millis(70));
        }
    }
}
impl ServiceProvider for SqlModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let state = owner.observe(self.family.name())?;
        if !owner.has_child() {
            *lock(&self.active_endpoint)? = None;
        }
        Ok(state)
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _op = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Choose an installed SQL server"))?;
        let state = self.status()?;
        let active = lock(&self.service)?.has_child();
        let target = {
            let _guard = lock(&self.files)?;
            let doc = self.resolve(action, bin)?;
            if active {
                if state.bin.as_deref() == Some(bin)
                    && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
                {
                    return Ok(state);
                }
                if state.bin.as_deref() != Some(bin)
                    && matches!(
                        action,
                        ServiceAction::Restart | ServiceAction::RestartSaved { .. }
                    )
                {
                    return Err(Error::new(
                        "superseded",
                        "Another SQL version owns the active service",
                    ));
                }
                let (port, socket, _) = self.checked_config(&doc)?;
                if !lock(&self.active_endpoint)?
                    .as_ref()
                    .is_some_and(|e| e.1 == socket)
                {
                    socket::available(&socket)?;
                }
                self.bind_port(port)?;
                if let Some(other) = state.bin.as_deref().filter(|old| *old != bin) {
                    let old = self.documents(other)?;
                    if old.data != doc.data {
                        self.ensure_cold(&doc)?;
                        self.prepare(&doc)?;
                    }
                }
                self.request_stop(action)?;
            }
            doc.target.kind
        };
        if active {
            self.wait_stopped()?;
        }
        if let Err(e) = self.runtime(action, bin, &target) {
            if lock(&self.service)?.has_child() {
                self.stop(ServiceAction::Stop)?;
            }
            if e.code != "superseded" {
                lock(&self.service)?.failed(e.message.clone());
            }
            return Err(e);
        }
        self.status()
    }
}
impl CheckProvider for SqlModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _guard = lock(&self.files)?;
        let doc = self.selected(Some(bin))?;
        let (port, _, _) = self.checked_config(&doc)?;
        Ok(format!(
            "{} {} · 127.0.0.1:{port} · {}",
            self.family.name(),
            doc.version,
            doc.data.display()
        ))
    }
}
