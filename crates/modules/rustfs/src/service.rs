use super::{RustFsModule, discovery::Installed, settings::Settings};
use flyenv_core::{
    files,
    service::OwnedService,
    service_output::{Capture, Filter},
    web_panel::{owned_connection_at, reserve_listener},
};
use flyenv_module_api::{
    module::ServiceProvider,
    preferences::VersionPreferencesProvider,
    service::{Phase, ServiceAction, ServiceStatus},
};
use flyenv_platform::{
    command::check_active,
    process::{OwnedProcess, process_arguments},
};
use flyenv_shared::{Error, Result, lock};
use native_tls::TlsConnector;
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::SocketAddr,
    os::unix::fs::{FileExt, MetadataExt},
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

struct Plan {
    bin: PathBuf,
    install: Installed,
    data: PathBuf,
    directory_id: (u64, u64),
    settings: Settings,
    probe_tls: Option<TlsConnector>,
}

pub(super) struct Runtime {
    plan: Arc<Plan>,
    work: tempfile::TempDir,
    capture: Capture,
}

impl Runtime {
    fn pid(&self, owner: &OwnedService) -> Option<u32> {
        let root = self.work.path();
        let file = files::checked_private_file(&root.join("launched.pid"), root).ok()?;
        if file.metadata().ok()?.len() > 32 {
            return None;
        }
        let pid = fs::read_to_string(file).ok()?.trim().parse().ok()?;
        if !owner.owns_group_member(pid) {
            return None;
        }
        let (executable, args) = process_arguments(pid).ok()?;
        (executable == self.plan.bin.as_os_str()
            && args.get(1).is_some_and(|arg| arg == "server")
            && args.get(2).is_some_and(|arg| arg == "."))
        .then_some(pid)
    }
}

impl Plan {
    fn can_restore(&self, candidate: &Self) -> bool {
        self.install == candidate.install
            || (!self.data.starts_with(&candidate.data) && !candidate.data.starts_with(&self.data))
    }

    fn ready(&self, pid: u32) -> Result<()> {
        let endpoint = self.settings.api.connect;
        let connection = owned_connection_at(pid, endpoint)?;
        if self.settings.health {
            if let Some(tls) = &self.probe_tls {
                let stream = tls
                    .connect(&endpoint.ip().to_string(), connection)
                    .map_err(|_| {
                        Error::new("ready", "RustFS S3 TLS handshake has not succeeded")
                    })?;
                probe_ready(stream, endpoint)?;
            } else {
                probe_ready(connection, endpoint)?;
            }
        }
        if let Some(console) = self.settings.console {
            owned_connection_at(pid, console.connect)?;
        }
        Ok(())
    }
}

fn probe_ready(mut connection: impl Read + Write, endpoint: SocketAddr) -> Result<()> {
    write!(
        connection,
        "GET /health/ready HTTP/1.1\r\nHost: {endpoint}\r\nConnection: close\r\n\r\n"
    )?;
    let mut response = String::new();
    BufReader::new(connection)
        .take(256)
        .read_line(&mut response)?;
    if response.split_whitespace().nth(1) != Some("200") {
        return Err(Error::new(
            "ready",
            "RustFS S3 readiness check has not succeeded",
        ));
    }
    Ok(())
}

fn directory_id(path: &Path) -> Result<(u64, u64)> {
    let info = path.metadata()?;
    Ok((info.dev(), info.ino()))
}

impl RustFsModule {
    fn plan(&self, bin: &Path) -> Result<Plan> {
        let install = self.verified_installation(bin)?;
        let document = self.config_document()?;
        let settings = Settings::read(&document.text, bin)?;
        let probe_tls = if settings.health && settings.tls {
            // The anonymous readiness request reuses the exact socket already
            // tied to our child PID and must work with local self-signed TLS.
            Some(
                TlsConnector::builder()
                    .use_sni(false)
                    .danger_accept_invalid_hostnames(true)
                    .danger_accept_invalid_certs(true)
                    .build()
                    .map_err(|error| Error::new("ready", error))?,
            )
        } else {
            None
        };
        let chosen = self.read_storage(bin)?;
        let data = self.prepare_storage(bin, &chosen)?;
        let directory_id = directory_id(&data)?;
        // Check the persisted identity again after capturing the launch snapshot.
        if self.read_storage(bin)? != data {
            return Err(Error::new(
                "ownership",
                "The RustFS volume selection changed",
            ));
        }
        Ok(Plan {
            bin: bin.into(),
            install,
            data,
            directory_id,
            settings,
            probe_tls,
        })
    }

    fn require_current(&self, plan: &Plan) -> Result<()> {
        check_active()?;
        if self.verified_installation(&plan.bin)? != plan.install {
            return Err(Error::new(
                "selection",
                "The RustFS executable changed before launch",
            ));
        }
        if plan.data.canonicalize()? != plan.data || directory_id(&plan.data)? != plan.directory_id
        {
            return Err(Error::new(
                "ownership",
                "The selected RustFS data directory changed",
            ));
        }
        Ok(())
    }

    fn launch(&self, plan: Arc<Plan>, action: &mut ServiceAction) -> Result<ServiceStatus> {
        self.require_current(&plan)?;
        lock(&self.service)?.require_intent(*action)?;
        let base = self.owner.create_subdirectory(Path::new("runtime"))?;
        let work = tempfile::Builder::new()
            .prefix("rustfs-")
            .tempdir_in(base)?;
        let receipt = work.path().join("launched.pid");
        let (out_path, err_path) = (
            self.launch_log(&plan.install.version, "out"),
            self.launch_log(&plan.install.version, "error"),
        );
        let (capture, stdout, stderr) = Capture::open(
            &self.owner.path,
            &out_path,
            &err_path,
            Filter {
                secrets: plan.settings.secrets(),
                fields: &[
                    "rustfs_access_key",
                    "rustfs_secret_key",
                    "rustfs_kms_vault_token",
                    "rustfs_kms_local_master_key",
                    "rustfs_rpc_secret",
                    "rustfs_license",
                    "authorization:",
                    "credential=",
                ],
                omission: b"[RustFS diagnostic omitted]\n",
            },
        )?;
        let diagnostics = files::append_log_handle(&err_path, &self.owner.path)?;
        let start = diagnostics.metadata()?.len();

        let mut command = Command::new(&plan.bin);
        command
            .env_clear()
            .current_dir(&plan.data)
            .env("HOME", work.path())
            .env("TMPDIR", work.path())
            .env("PATH", "/usr/bin:/bin")
            .envs(&plan.settings.env)
            // RustFS splits volume arguments on spaces even when passed
            // directly. The selected directory is already the actual cwd.
            .args(["server", "."]);
        {
            let mut owner = lock(&self.service)?;
            owner.require_intent(*action)?;
            self.require_current(&plan)?;
            let child = OwnedProcess::start_group(command, stdout, stderr, &receipt)?;
            owner.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = action {
                *generation = owner.observe("RustFS")?.generation;
            }
            owner.attach(child);
            *lock(&self.runtime)? = Some(Runtime {
                plan: plan.clone(),
                work,
                capture,
            });
        }
        match self.wait_ready(&plan, *action) {
            Ok(status) => Ok(status),
            Err(mut error) => {
                let stopped = self.stop_service(ServiceAction::Stop);
                if matches!(error.code, "start" | "ready") {
                    append_diagnostic(&mut error, &diagnostics, start);
                }
                match stopped {
                    Ok(_) => Err(error),
                    Err(stop) => Err(Error::new(
                        stop.code,
                        format!("{} ({})", error.message, stop.message),
                    )),
                }
            }
        }
    }

    fn wait_ready(&self, plan: &Plan, action: ServiceAction) -> Result<ServiceStatus> {
        let deadline = Instant::now() + Duration::from_secs(45);
        while Instant::now() < deadline {
            check_active().map_err(|error| Error::new("closing", error))?;
            let status = self.status()?;
            if status.state != Phase::Starting {
                return Err(Error::new(
                    "start",
                    status
                        .error
                        .unwrap_or_else(|| "RustFS exited during startup".into()),
                ));
            }
            if let Some(error) = status.error {
                return Err(Error::new("start", error));
            }
            let pid = {
                let owner = lock(&self.service)?;
                owner.require_intent(action)?;
                lock(&self.runtime)?
                    .as_ref()
                    .and_then(|runtime| runtime.pid(&owner))
            };
            if let Some(pid) = pid
                && plan.ready(pid).is_ok()
            {
                let mut owner = lock(&self.service)?;
                owner.require_intent(action)?;
                if owner.owns_group_member(pid) && owner.observe("RustFS")?.state == Phase::Starting
                {
                    owner.ready(pid);
                    return Ok(owner.observe("RustFS")?);
                }
            }
            thread::sleep(Duration::from_millis(65));
        }
        Err(Error::new(
            "ready",
            "RustFS did not confirm its configured local endpoints. See Error Log.",
        ))
    }

    pub(super) fn stop_service(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            let status = owner.observe("RustFS")?;
            if status.state != Phase::Stopping {
                let runtime = lock(&self.runtime)?;
                let pid = status.pid.or_else(|| runtime.as_ref()?.pid(&owner));
                if let Some(pid) = pid {
                    owner.ready(pid);
                }
                let signaled = match owner.begin_graceful_stop() {
                    Ok(value) => value,
                    Err(error) if pid.is_some_and(|pid| owner.owns_group_member(pid)) => {
                        return Err(error.into());
                    }
                    Err(_) => false,
                };
                if !signaled {
                    owner.request_stop(|_| {
                        Err(Error::new("ownership", "RustFS process is no longer owned"))
                    })?;
                }
            }
        }
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= deadline {
                return Err(Error::new(
                    "stopping",
                    "Waiting for RustFS to finish shutting down",
                ));
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    pub(super) fn web_url(&self) -> Result<Option<String>> {
        let _operation = self
            .operation
            .try_lock()
            .map_err(|_| Error::new("busy", "RustFS service operation in progress"))?;
        let status = self.status()?;
        let Some(pid) = status.pid.filter(|_| status.state == Phase::Running) else {
            return Ok(None);
        };
        let plan = lock(&self.runtime)?
            .as_ref()
            .map(|runtime| runtime.plan.clone())
            .ok_or_else(|| Error::new("ownership", "Missing RustFS runtime"))?;
        let Some(console) = plan.settings.console else {
            return Ok(None);
        };
        let _socket = owned_connection_at(pid, console.connect)?;
        if !lock(&self.service)?.owns_group_member(pid) {
            return Ok(None);
        }
        let scheme = if plan.settings.tls { "https" } else { "http" };
        Ok(Some(format!("{scheme}://{}/", console.connect)))
    }
}

impl ServiceProvider for RustFsModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let mut status = owner.observe("RustFS")?;
        let mut runtime = lock(&self.runtime)?;
        if !owner.has_child() {
            if let Some(exited) = runtime.take()
                && let Err(error) = exited.capture.finish()
            {
                status.error = Some(error.message);
            }
        } else if let Some(running) = runtime.as_ref()
            && let Err(error) = running.capture.check()
        {
            status.error = Some(error.message);
        }
        Ok(status)
    }

    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _op = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop_service(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed RustFS"))?;
        let before = self.status()?;
        let active = lock(&self.service)?.has_child();
        let switching = active && before.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new("inUse", "A different RustFS version is running"));
        }
        if !switching
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "RustFS selection changed"));
        }
        if active
            && !switching
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(before);
        }
        let files = lock(&self.files)?;
        let plan = Arc::new(self.plan(bin)?);
        let previous = lock(&self.runtime)?
            .as_ref()
            .map(|runtime| runtime.plan.clone());
        let mut reservations = Vec::new();
        for target in plan.settings.listeners() {
            let peers = before.pid.into_iter().flat_map(|pid| {
                previous
                    .iter()
                    .flat_map(|prior| prior.settings.listeners())
                    .map(move |old| (pid, old.bind, old.connect))
            });
            reservations.extend(
                reserve_listener(target.bind, target.connect, peers).map_err(|error| {
                    Error::new(
                        "listen",
                        format!("RustFS cannot listen on {}: {error}", target.bind),
                    )
                })?,
            );
        }
        Capture::preflight(
            &self.owner.path,
            &[
                &self.launch_log(&plan.install.version, "out"),
                &self.launch_log(&plan.install.version, "error"),
            ],
        )?;
        drop(files);
        self.require_current(&plan)?;
        if active {
            self.stop_service(action)?;
        }
        drop(reservations);
        let recovery = previous.filter(|previous| previous.can_restore(&plan));
        let mut intent = action;
        let failure = match self.launch(plan, &mut intent) {
            Ok(status) => return Ok(status),
            Err(error) => error,
        };
        if matches!(failure.code, "closing" | "superseded") {
            return Err(failure);
        }
        let can_restore = !lock(&self.service)?.has_child();
        if let Some(previous) = recovery.filter(|_| can_restore) {
            match self.launch(previous, &mut intent) {
                Ok(status) => {
                    return Err(Error::new(
                        failure.code,
                        format!(
                            "{}. Restored prior RustFS (PID {}).",
                            failure.message,
                            status.pid.unwrap_or_default()
                        ),
                    ));
                }
                Err(error) if matches!(error.code, "closing" | "superseded") => return Err(error),
                Err(error) => {
                    let message = format!(
                        "{}. Restoring prior RustFS failed: {}.",
                        failure.message, error.message
                    );
                    lock(&self.service)?.failed(message.clone());
                    return Err(Error::new("recovery", message));
                }
            }
        }
        if can_restore {
            lock(&self.service)?.failed(failure.message.clone());
        }
        Err(failure)
    }
}

fn append_diagnostic(error: &mut Error, log: &fs::File, start: u64) {
    let mut bytes = [0; 2048];
    if let Ok(metadata) = log.metadata() {
        let offset = start.max(metadata.len().saturating_sub(bytes.len() as u64));
        if let Ok(length) = log.read_at(&mut bytes, offset) {
            let bytes = &bytes[..length];
            let tail = if offset > start {
                bytes
                    .splitn(2, |&byte| byte == b'\n')
                    .nth(1)
                    .unwrap_or_default()
            } else {
                bytes
            };
            let tail = String::from_utf8_lossy(tail);
            if !tail.trim().is_empty() {
                error.message.push('\n');
                error.message.push_str(tail.trim());
            }
        }
    }
}
