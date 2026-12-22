use super::*;
use flyenv_core::web_panel::owned_connection;
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::{command::check_active, process::OwnedProcess};
use std::{
    fs::File,
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, TcpListener},
    process::Command,
    thread,
    time::{Duration, Instant},
};

pub(super) struct Plan {
    bin: PathBuf,
    pub settings: settings::Settings,
    work: tempfile::TempDir,
}
trait Probe: Read + Write {}
impl<T: Read + Write> Probe for T {}

impl Plan {
    fn connection(pid: u32, port: u16, tls: bool) -> Result<Box<dyn Probe>> {
        let socket = owned_connection(pid, port)?;
        if !tls {
            return Ok(Box::new(socket));
        }
        // Readiness only, no credentials or messages. The socket is already
        // attributed to our child. Local test certificates may be self-signed.
        let tls = native_tls::TlsConnector::builder()
            .use_sni(false)
            .danger_accept_invalid_certs(true)
            .danger_accept_invalid_hostnames(true)
            .build()
            .map_err(|e| Error::new("ready", e))?;
        Ok(Box::new(
            tls.connect("localhost", socket)
                .map_err(|e| Error::new("ready", e))?,
        ))
    }

    fn ready(&self, pid: u32) -> Result<()> {
        let mut http = Self::connection(pid, self.settings.ui, self.settings.tls("UI"))?;
        write!(
            http,
            "GET {}readyz HTTP/1.0\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
            self.settings.webroot
        )?;
        let mut response = String::new();
        BufReader::new(http).read_line(&mut response)?;
        if response.split_whitespace().nth(1) != Some("200") {
            return Err(Error::new("ready", "Mailpit Web UI has not become ready"));
        }
        let mut smtp = BufReader::new(Self::connection(
            pid,
            self.settings.smtp,
            self.settings
                .env
                .get("MP_SMTP_REQUIRE_TLS")
                .is_some_and(|v| v == "true"),
        )?);
        response.clear();
        smtp.read_line(&mut response)?;
        if !response.starts_with("220 ") {
            return Err(Error::new("ready", "Mailpit SMTP greeting unavailable"));
        }
        smtp.get_mut().write_all(b"EHLO localhost\r\n")?;
        response.clear();
        smtp.read_line(&mut response)?;
        if !response.starts_with("250-") && !response.starts_with("250 ") {
            return Err(Error::new("ready", "Mailpit SMTP EHLO failed"));
        }
        if let Some(port) = self.settings.pop3 {
            let mut pop = BufReader::new(Self::connection(pid, port, self.settings.tls("POP3"))?);
            response.clear();
            pop.read_line(&mut response)?;
            if !response.starts_with("+OK") {
                return Err(Error::new("ready", "Mailpit POP3 greeting unavailable"));
            }
        }
        Ok(())
    }
}
impl MailpitModule {
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut service = lock(&self.service)?;
            service.check_before_stop(action)?;
            service.request_stop(|_| {
                Err(Error::new("platform", "Mailpit requires Unix supervision"))
            })?;
        }
        let until = Instant::now() + Duration::from_secs(8);
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "stopping",
                    "Waiting for the Mailpit server to exit",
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
        let plan = lock(&self.runtime)?;
        let plan = plan
            .as_ref()
            .ok_or_else(|| Error::new("ownership", "Mailpit runtime is missing"))?;
        plan.ready(pid)?;
        Ok(Some(plan.settings.url()))
    }
    fn start(&self, plan: Arc<Plan>, action: &mut ServiceAction) -> Result<ServiceStatus> {
        self.verified_version(&plan.bin)?;
        plan.settings.recheck(&self.owner.path)?;
        let checked = &plan.settings;
        let home = self.owner.create_subdirectory(Path::new("home"))?;
        let work = plan.work.path();
        let receipt = work.join("launched.pid");
        if receipt.try_exists()? {
            fs::remove_file(&receipt)?;
        }
        let mut cmd = Command::new(&plan.bin);
        cmd.env_clear()
            .current_dir(&self.owner.path)
            .env("HOME", home)
            .env("TMPDIR", work)
            .env("PATH", "/usr/bin:/bin")
            .envs(&checked.env)
            .env("MP_LOG_FILE", &checked.log)
            .env(
                "MP_DATABASE",
                checked.db.as_deref().unwrap_or(&work.join("inbox.sqlite")),
            );
        let diag = File::options()
            .create(true)
            .append(true)
            .open(work.join("startup.log"))?;
        {
            let mut service = lock(&self.service)?;
            service.require_intent(*action)?;
            check_active()?;
            let child = OwnedProcess::start_group(cmd, diag.try_clone()?, diag, &receipt)?;
            service.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = action {
                *generation = service.observe("Mailpit")?.generation;
            }
            service.attach(child);
            *lock(&self.runtime)? = Some(plan.clone());
        }
        let until = Instant::now() + Duration::from_secs(8);
        loop {
            check_active()?;
            lock(&self.service)?.require_intent(*action)?;
            let status = self.status()?;
            if status.state != Phase::Starting {
                return Err(Error::new(
                    "start",
                    status
                        .error
                        .unwrap_or_else(|| "Mailpit exited during startup; see its log".into()),
                ));
            }
            if let Ok(raw) = fs::read_to_string(&receipt)
                && let Ok(pid) = raw.trim().parse::<u32>()
                && pid > 1
                && plan.ready(pid).is_ok()
            {
                let mut owner = lock(&self.service)?;
                owner.require_intent(*action)?;
                if owner.observe("Mailpit")?.state == Phase::Starting {
                    owner.ready(pid);
                    return Ok(owner.observe("Mailpit")?);
                }
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "ready",
                    "Mailpit did not confirm its Web UI and SMTP listeners",
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
}
impl CheckProvider for MailpitModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _file = lock(&self.files)?;
        let version = self.verified_version(bin)?;
        let s = self.settings()?;
        Ok(format!(
            "Mailpit {version} · {} · SMTP 127.0.0.1:{}",
            s.url(),
            s.smtp
        ))
    }
}
impl ServiceProvider for MailpitModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let state = owner.observe("Mailpit")?;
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
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed Mailpit"))?;
        let old = self.status()?;
        let active = lock(&self.service)?.has_child();
        let _file = lock(&self.files)?;
        let switching = active && old.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new(
                "inUse",
                "A different Mailpit version is running",
            ));
        }
        if !switching
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "Mailpit selection changed"));
        }
        self.verified_version(bin)?;
        if active
            && !switching
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(old);
        }
        let settings = self.settings()?;
        let current = lock(&self.runtime)?
            .as_ref()
            .map(|p| p.settings.ports().collect::<Vec<_>>());
        let reservations = settings
            .ports()
            .filter(|port| current.as_ref().is_none_or(|ports| !ports.contains(port)))
            .map(|port| {
                TcpListener::bind((Ipv4Addr::LOCALHOST, port))
                    .map_err(|e| Error::new("listen", format!("Cannot bind 127.0.0.1:{port}: {e}")))
            })
            .collect::<Result<Vec<_>>>()?;
        let plan = Arc::new(Plan {
            bin: bin.into(),
            settings,
            work: tempfile::Builder::new()
                .prefix("inbox-")
                .tempdir_in(self.owner.create_subdirectory(Path::new("runtime"))?)?,
        });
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
        if lock(&self.service)?.has_child() {
            self.stop(ServiceAction::Stop)?;
        }
        if matches!(failure.code, "superseded" | "closing") {
            return Err(failure);
        }
        if let Some(old) = previous {
            match self.start(old, &mut intent) {
                Ok(status) => {
                    return Err(Error::new(
                        failure.code,
                        format!(
                            "{}. Restored prior Mailpit inbox (PID {}).",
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
                        "{}. Restoring prior Mailpit inbox failed: {}",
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
