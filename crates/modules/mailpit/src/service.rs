use super::*;
use flyenv_core::web_panel::owned_connection_at;
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::{command::check_active, process::OwnedProcess};
use std::{
    fs::File,
    io::{BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpListener},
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

// A running child owns wildcard and specific addresses that overlap. A
// preflight bind there would fail against ourselves before a saved restart.
fn overlaps(a: SocketAddr, b: SocketAddr) -> bool {
    a.port() == b.port()
        && a.is_ipv4() == b.is_ipv4()
        && (a.ip() == b.ip() || a.ip().is_unspecified() || b.ip().is_unspecified())
}

fn launch_command(
    bin: &Path,
    root: &Path,
    home: &Path,
    work: &Path,
    checked: &settings::Settings,
) -> Command {
    let mut cmd = Command::new(bin);
    cmd.env_clear()
        .current_dir(root)
        .env("HOME", home)
        .env("TMPDIR", work)
        .env("PATH", "/usr/bin:/bin")
        .envs(&checked.env)
        .env("MP_LOG_FILE", &checked.log);
    if let Some(path) = &checked.db {
        cmd.env("MP_DATABASE", path);
    } else if checked.env.get("MP_DATABASE").is_none_or(String::is_empty) {
        cmd.env("MP_DATABASE", work.join("inbox.sqlite"));
    }
    cmd
}

impl Plan {
    fn connection(pid: u32, port: SocketAddr, tls: bool) -> Result<Box<dyn Probe>> {
        let socket = owned_connection_at(pid, settings::probe_address(port))?;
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
        let cmd = launch_command(&plan.bin, &self.owner.path, &home, work, checked);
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
        Ok(format!("Mailpit {version} · {} · SMTP {}", s.url(), s.smtp))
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
            .map(|p| p.settings.endpoints().collect::<Vec<_>>());
        let reservations = settings
            .endpoints()
            .filter(|port| {
                current
                    .as_ref()
                    .is_none_or(|ports| !ports.iter().any(|old| overlaps(*old, *port)))
            })
            .map(|port| {
                TcpListener::bind(port)
                    .map_err(|e| Error::new("listen", format!("Cannot bind {port}: {e}")))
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

#[test]
fn forwards_mailpit_environment_without_interpreting_engine_options() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path().canonicalize()?;
    let raw = "PATH=ignore
    # MP_LABEL=comment
    MP_LABEL=old
    MP_LABEL=a=b # literal
    MP_WEBROOT=preview
    MP_DATABASE=https://db.invalid:4001/
    MP_SMTP_RELAY_CONFIG=/external/relay settings.yml
    MP_SMTP_RELAY_ALL=true
    MP_WEBHOOK_URL=http://fixture.invalid/hook?a=b
    MP_ALLOW_UNTRUSTED_TLS=true
    MP_FUTURE_FLAG
    MP_SMTP_DISABLE_RDNS=false";
    let config = settings::Settings::parse(&root, raw)?;
    assert_eq!(config.url(), "http://127.0.0.1:8025/preview/");
    assert_eq!(config.ui.to_string(), "0.0.0.0:8025");
    let cmd = launch_command(Path::new("mailpit"), &root, &root, &root, &config);
    let env: std::collections::HashMap<_, _> = cmd
        .get_envs()
        .map(|(k, v)| (k.to_str().unwrap(), v.unwrap().to_str().unwrap()))
        .collect();
    assert_eq!(env["PATH"], "/usr/bin:/bin");
    assert_eq!(env["MP_LABEL"], "a=b # literal");
    assert_eq!(env["MP_FUTURE_FLAG"], "");
    for line in raw.lines().map(str::trim).skip(5) {
        if let Some((k, v)) = line.split_once('=') {
            assert_eq!(env[k], v);
        }
    }
    Ok(())
}

#[test]
fn preflight_only_skips_the_current_listener_range() {
    let any = "0.0.0.0:8025".parse().unwrap();
    let local = "127.0.0.1:8025".parse().unwrap();
    assert!(overlaps(any, local) && overlaps(local, any) && overlaps(local, local));
    for other in ["127.0.0.2:8025", "[::]:8025", "0.0.0.0:1025"] {
        assert!(!overlaps(local, other.parse().unwrap()));
    }
}
