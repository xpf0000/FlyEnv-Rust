use super::*;
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::{command::check_active, process::OwnedProcess};
use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr, TcpListener},
    process::Command,
    thread,
    time::{Duration, Instant},
};

pub(super) struct Plan {
    bin: PathBuf,
    settings: settings::Settings,
    version: String,
    cwd: PathBuf,
    revision: String,
    work: tempfile::TempDir,
    volume: Arc<fs::File>,
}
impl MinioModule {
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut service = lock(&self.service)?;
            service.check_before_stop(action)?;
            if !service.begin_interrupt_stop()? {
                service.request_stop(|_| {
                    Err(Error::new("platform", "MinIO requires Unix supervision"))
                })?;
            }
        }
        let until = Instant::now() + Duration::from_secs(20);
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "stopping",
                    "Waiting for the MinIO server to exit",
                ));
            }
            thread::sleep(Duration::from_millis(35));
        }
    }
    pub(super) fn web_url(&self) -> Result<Option<String>> {
        self.with_console(None, |port, settings| {
            let scheme = if settings.tls.is_some() {
                "https"
            } else {
                "http"
            };
            format!("{scheme}://127.0.0.1:{port}/")
        })
    }
    pub(super) fn with_console<T>(
        &self,
        expected_generation: Option<u64>,
        use_console: impl FnOnce(u16, &settings::Settings) -> T,
    ) -> Result<Option<T>> {
        let _guard = lock(&self.operation)?;
        let state = self.status()?;
        let Some(pid) = state.pid.filter(|_| state.state == Phase::Running) else {
            return Ok(None);
        };
        if expected_generation.is_some_and(|generation| generation != state.generation) {
            return Err(Error::new("superseded", "The MinIO Console changed"));
        }
        if !lock(&self.service)?.owns_group_member(pid) {
            return Err(Error::new("ownership", "MinIO process ownership changed"));
        }
        let plan = lock(&self.runtime)?
            .clone()
            .ok_or_else(|| Error::new("ownership", "MinIO runtime is missing"))?;
        let Some(port) = plan.settings.console else {
            return Ok(None);
        };
        if expected_generation.is_some() && !plan.settings.root_enabled() {
            return Err(Error::new("credential", "MinIO root access is disabled"));
        }
        readiness::ready(pid, &plan.settings)?;
        let current = self.status()?;
        if current.state != Phase::Running || current.generation != state.generation {
            return Err(Error::new("superseded", "The MinIO Console changed"));
        }
        Ok(Some(use_console(port, &plan.settings)))
    }
    fn start(&self, plan: Arc<Plan>, action: &mut ServiceAction) -> Result<ServiceStatus> {
        self.verified_version(&plan.bin)?;
        self.check_storage(&plan.cwd, &plan.version, true)?;
        let home = self.owner.create_subdirectory(Path::new("home"))?;
        let work = plan.work.path();
        let receipt = work.join("launched.pid");
        if receipt.try_exists()? {
            fs::remove_file(&receipt)?;
        }
        let certs = if let Some(dir) = &plan.settings.certs {
            dir.clone()
        } else {
            let dir = work.join("certs");
            fs::create_dir_all(&dir)?;
            dir
        };
        let mut cmd = Command::new(&plan.bin);
        cmd.env_clear()
            .current_dir(&plan.cwd)
            .env("HOME", home)
            .env("TMPDIR", work)
            .env("PATH", "/usr/bin:/bin")
            .env("MINIO_UPDATE", "off")
            .env(
                "MINIO_BROWSER",
                if plan.settings.console.is_some() {
                    "on"
                } else {
                    "off"
                },
            )
            .env("MINIO_ROOT_USER", &plan.settings.user)
            .env("MINIO_ROOT_PASSWORD", &plan.settings.password)
            .envs(&plan.settings.env)
            .arg("server")
            .arg(&plan.cwd)
            .arg("--certs-dir")
            .arg(certs)
            .arg("--address")
            .arg(format!("127.0.0.1:{}", plan.settings.api));
        if let Some(port) = plan.settings.console {
            cmd.arg("--console-address")
                .arg(format!("127.0.0.1:{port}"));
        }
        let (capture, stdout, stderr) = output::Capture::open(
            &self.owner.path,
            &self.log_name(&plan.version, "out"),
            &self.log_name(&plan.version, "error"),
            output::Filter {
                secrets: vec![plan.settings.user.clone(), plan.settings.password.clone()],
                fields: &[
                    "minio_root_user",
                    "minio_root_password",
                    "accesskey",
                    "secretkey",
                    "authorization:",
                    "credential=",
                ],
                omission: b"[MinIO diagnostic omitted]\n",
            },
        )?;
        {
            let mut service = lock(&self.service)?;
            service.require_intent(*action)?;
            check_active()?;
            let child = OwnedProcess::start_group(cmd, stdout, stderr, &receipt)?;
            service.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = action {
                *generation = service.observe("MinIO")?.generation;
            }
            service.attach(child);
            *lock(&self.runtime)? = Some(plan.clone());
            *lock(&self.output)? = Some(capture);
        }
        let until = Instant::now() + Duration::from_secs(20);
        loop {
            check_active()?;
            lock(&self.service)?.require_intent(*action)?;
            let status = self.status()?;
            if status.state != Phase::Starting {
                return Err(Error::new(
                    "start",
                    status
                        .error
                        .unwrap_or_else(|| "MinIO exited during startup; see its log".into()),
                ));
            }
            if let Ok(raw) = fs::read_to_string(&receipt)
                && let Ok(pid) = raw.trim().parse::<u32>()
                && pid > 1
                && lock(&self.service)?.owns_group_member(pid)
                && readiness::ready(pid, &plan.settings).is_ok()
            {
                let mut owner = lock(&self.service)?;
                owner.require_intent(*action)?;
                if owner.observe("MinIO")?.state == Phase::Starting {
                    owner.ready(pid);
                    return Ok(owner.observe("MinIO")?);
                }
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "ready",
                    "MinIO did not confirm its authenticated listener",
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
}
impl CheckProvider for MinioModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _file = lock(&self.files)?;
        let version = self.verified_version(bin)?;
        let settings = settings::Settings::parse(&self.file("minio.conf")?.text)?;
        let path = self.selected_path(bin)?;
        self.check_storage(&path, &version, false)?;
        Ok(format!(
            "MinIO {version} · S3 127.0.0.1:{} · {}",
            settings.api,
            path.display()
        ))
    }
}
impl ServiceProvider for MinioModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let state = owner.observe("MinIO")?;
        if !owner.has_child() {
            lock(&self.runtime)?.take();
            if let Some(capture) = lock(&self.output)?.take()
                && let Err(error) = capture.finish()
            {
                owner.failed(error.message);
                return Ok(owner.observe("MinIO")?);
            }
        } else if state.state != Phase::Stopping
            && lock(&self.output)?
                .as_ref()
                .is_some_and(|capture| capture.check().is_err())
        {
            if !owner.begin_interrupt_stop()? {
                owner.request_stop(|_| {
                    Err(Error::new("platform", "MinIO requires Unix supervision"))
                })?;
            }
            return Ok(owner.observe("MinIO")?);
        }
        Ok(state)
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _op = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed MinIO"))?;
        let old = self.status()?;
        let active = lock(&self.service)?.has_child();
        let _file = lock(&self.files)?;
        let switching = active && old.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new("inUse", "A different MinIO version is running"));
        }
        if !switching
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "MinIO selection changed"));
        }
        self.verified_version(bin)?;
        if active
            && !switching
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(old);
        }
        let version = self.verified_version(bin)?;
        let cwd = self.selected_path(bin)?;
        let file = self.file("minio.conf")?;
        let settings = settings::Settings::parse(&file.text)?;
        self.check_storage(&cwd, &version, false)?;
        output::Capture::preflight(
            &self.owner.path,
            &[
                &self.log_name(&version, "out"),
                &self.log_name(&version, "error"),
            ],
        )?;
        let current = lock(&self.runtime)?.clone();
        if matches!(action, ServiceAction::RestartSaved { .. })
            && old.state == Phase::Running
            && current
                .as_ref()
                .is_some_and(|p| p.bin == bin && p.revision == file.revision && p.cwd == cwd)
        {
            return Ok(old);
        }
        let mut reservation = vec![];
        for port in [Some(settings.api), settings.console].into_iter().flatten() {
            for ip in [
                IpAddr::V4(Ipv4Addr::LOCALHOST),
                IpAddr::V6(Ipv6Addr::LOCALHOST),
            ] {
                // Both verified releases bind ::1 for S3; the explicit Console address is IPv4 only.
                if ip.is_ipv6() && port != settings.api {
                    continue;
                }
                if current.as_ref().is_some_and(|p| {
                    p.settings.api == port || (ip.is_ipv4() && p.settings.console == Some(port))
                }) {
                    continue;
                }
                reservation.push(TcpListener::bind((ip, port)).map_err(|_| {
                    Error::new(
                        "listen",
                        format!("MinIO listener {ip} port {port} is unavailable"),
                    )
                })?);
            }
        }
        let work = tempfile::Builder::new()
            .prefix("server-")
            .tempdir_in(self.owner.create_subdirectory(Path::new("runtime"))?)?;
        let volume = if let Some(prior) = current.as_ref().filter(|p| p.cwd == cwd) {
            prior.volume.clone()
        } else {
            let dir = fs::File::open(&cwd)?;
            dir.try_lock()
                .map_err(|_| Error::new("inUse", "MinIO storage is in use"))?;
            Arc::new(dir)
        };
        let plan = Arc::new(Plan {
            volume,
            bin: bin.into(),
            settings,
            cwd,
            version,
            revision: file.revision,
            work,
        });
        let previous = lock(&self.runtime)?.take();
        if active && let Err(error) = self.stop(action) {
            if lock(&self.service)?.has_child() {
                *lock(&self.runtime)? = previous;
            }
            return Err(error);
        }
        drop(reservation);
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
                            "{}. Restored prior MinIO instance (PID {}).",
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
                        "{}. Restoring prior MinIO instance failed: {}",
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
