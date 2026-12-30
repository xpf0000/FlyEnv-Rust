use super::{ZincSearchModule, discovery::Installed, releases::ZincRelease, settings::Settings};
use flyenv_core::{
    download::managed_zip::Publisher,
    files,
    service::OwnedService,
    web_panel::{owned_connection_at, reserve_http_listener},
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
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    os::unix::fs::FileExt,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

struct Plan {
    bin: PathBuf,
    config: PathBuf,
    install: Installed,
    settings: Settings,
}

pub(super) struct Runtime {
    plan: Arc<Plan>,
    directory: tempfile::TempDir,
}

impl Runtime {
    fn pid(&self, owner: &OwnedService) -> Option<u32> {
        let root = self.directory.path();
        let receipt = files::checked_private_file(&root.join("launched.pid"), root).ok()?;
        if receipt.metadata().ok()?.len() > 32 {
            return None;
        }
        let pid = fs::read_to_string(receipt).ok()?.trim().parse().ok()?;
        if !owner.owns_group_member(pid) {
            return None;
        }
        let (path, _) = process_arguments(pid).ok()?;
        (path == self.plan.bin.as_os_str()).then_some(pid)
    }
}

impl Plan {
    fn can_replace_failed(&self, candidate: &Self) -> bool {
        self.install == candidate.install
            || (!self.settings.data.starts_with(&candidate.settings.data)
                && !candidate.settings.data.starts_with(&self.settings.data))
    }

    fn healthy(&self, pid: u32) -> Result<()> {
        let address = self.settings.connect;
        let mut tcp = owned_connection_at(pid, address)?;
        if !self.settings.tls {
            write!(
                tcp,
                "GET /healthz HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n"
            )?;
            let mut line = String::new();
            BufReader::new(tcp).take(256).read_line(&mut line)?;
            if line.split_whitespace().nth(1) != Some("200") {
                return Err(Error::new(
                    "ready",
                    "ZincSearch did not confirm HTTP health",
                ));
            }
        }
        Ok(())
    }
}

impl ZincSearchModule {
    fn plan(&self, bin: &Path) -> Result<Plan> {
        let install = self.verified_installation(bin)?;
        let config = self.config_document()?;
        let settings = Settings::read(&config.text, &self.files_root()?)?;
        Ok(Plan {
            bin: bin.into(),
            install,
            config: config.path,
            settings,
        })
    }

    fn ensure_data(&self, settings: &Settings) -> Result<PathBuf> {
        let packages = self.owner.path.join(ZincRelease::DIRECTORY);
        if settings.data.starts_with(&packages)
            || settings.data.ancestors().any(|parent| {
                parent
                    .canonicalize()
                    .ok()
                    .is_some_and(|path| path.starts_with(&packages))
            })
        {
            return Err(Error::new(
                "ownership",
                "Store ZincSearch indexes outside its installation directory",
            ));
        }
        let root = self.files_root()?;
        if settings.data == root.join("data") {
            return flyenv_shared::managed::create_subdirectory_in(&root, Path::new("data"));
        }
        fs::create_dir_all(&settings.data)?;
        let directory = settings.data.canonicalize()?;
        if directory.starts_with(packages) {
            return Err(Error::new(
                "ownership",
                "Store ZincSearch indexes outside its installation directory",
            ));
        }
        Ok(directory)
    }

    fn launch(&self, plan: Arc<Plan>, action: &mut ServiceAction) -> Result<ServiceStatus> {
        check_active()?;
        lock(&self.service)?.require_intent(*action)?;
        if self.verified_installation(&plan.bin)? != plan.install {
            return Err(Error::new(
                "selection",
                "The ZincSearch executable changed before launch",
            ));
        }
        let data = self.ensure_data(&plan.settings)?;
        let base = self.owner.create_subdirectory(Path::new("runtime"))?;
        let work = tempfile::Builder::new()
            .prefix("zincsearch-")
            .tempdir_in(base)?;
        let (out, err) = self.open_logs(&plan.install.version)?;
        let diagnostics = err.try_clone()?;
        let start = diagnostics.metadata()?.len();
        let mut command = Command::new(&plan.bin);
        command
            .env_clear()
            .current_dir(work.path())
            .env("HOME", work.path())
            .env("TMPDIR", work.path())
            .env("PATH", "/usr/bin:/bin")
            .envs(&plan.settings.environment)
            .env("ZINC_DATA_PATH", &data);
        let receipt = work.path().join("launched.pid");
        {
            let mut owned = lock(&self.service)?;
            owned.require_intent(*action)?;
            let child = OwnedProcess::start_group(command, out, err, &receipt)?;
            owned.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = action {
                *generation = owned.observe("ZincSearch")?.generation;
            }
            owned.attach(child);
            *lock(&self.runtime)? = Some(Runtime {
                plan: plan.clone(),
                directory: work,
            });
        }

        match self.wait_ready(&plan, *action) {
            Ok(status) => Ok(status),
            Err(error) => {
                let stop = self.stop_service(ServiceAction::Stop);
                let error = startup_diagnostic(error, &diagnostics, start, &plan.settings);
                match stop {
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
        // ServiceStart keeps early exits in the current launch attempt for two
        // seconds, including a process that briefly opens a listening socket.
        let launched = Instant::now();
        let deadline = launched + Duration::from_secs(30);
        loop {
            let status = self.status()?;
            if status.state != Phase::Starting {
                return Err(Error::new(
                    "start",
                    status.error.unwrap_or_else(|| {
                        "ZincSearch exited during startup. See Error Log.".into()
                    }),
                ));
            }
            check_active().map_err(|error| Error::new("closing", error))?;
            let pid = {
                let owner = lock(&self.service)?;
                owner.require_intent(action)?;
                lock(&self.runtime)?
                    .as_ref()
                    .and_then(|runtime| runtime.pid(&owner))
            };
            if launched.elapsed() >= Duration::from_secs(2)
                && let Some(pid) = pid
                && plan.healthy(pid).is_ok()
            {
                let mut owner = lock(&self.service)?;
                owner.require_intent(action)?;
                if owner.owns_group_member(pid)
                    && owner.observe("ZincSearch")?.state == Phase::Starting
                {
                    owner.ready(pid);
                    return Ok(owner.observe("ZincSearch")?);
                }
            }
            if Instant::now() >= deadline {
                return Err(Error::new(
                    "ready",
                    "ZincSearch did not confirm its HTTP listener. See Error Log.",
                ));
            }
            thread::sleep(Duration::from_millis(70));
        }
    }

    pub(super) fn stop_service(&self, action: ServiceAction) -> Result<ServiceStatus> {
        self.stop_with_timeout(action, Duration::from_secs(10))
    }

    pub(super) fn stop_with_timeout(
        &self,
        action: ServiceAction,
        timeout: Duration,
    ) -> Result<ServiceStatus> {
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            let status = owner.observe("ZincSearch")?;
            if status.state != Phase::Stopping {
                let runtime = lock(&self.runtime)?;
                let pid = status.pid.or_else(|| runtime.as_ref()?.pid(&owner));
                if status.pid.is_none()
                    && let Some(pid) = pid
                {
                    owner.ready(pid);
                }
                let signaled = match owner.begin_interrupt_stop() {
                    Ok(value) => value,
                    Err(error) if pid.is_some_and(|pid| owner.owns_group_member(pid)) => {
                        return Err(error.into());
                    }
                    Err(_) => false,
                };
                if !signaled {
                    owner.request_stop(|_| {
                        Err(Error::new(
                            "ownership",
                            "ZincSearch process is no longer owned",
                        ))
                    })?;
                }
            }
        }
        let deadline = Instant::now() + timeout;
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= deadline {
                return Err(lock(&self.service)?
                    .stop_timeout("Waiting for ZincSearch to finish closing its indexes"));
            }
            thread::sleep(Duration::from_millis(45));
        }
    }

    pub(super) fn web_url(&self) -> Result<Option<String>> {
        let _operation = self
            .operation
            .try_lock()
            .map_err(|_| Error::new("busy", "ZincSearch service operation in progress"))?;
        let status = self.status()?;
        let Some(pid) = status.pid.filter(|_| status.state == Phase::Running) else {
            return Ok(None);
        };
        let plan = lock(&self.runtime)?
            .as_ref()
            .map(|runtime| runtime.plan.clone())
            .ok_or_else(|| Error::new("ownership", "Missing ZincSearch runtime"))?;
        let text = if plan.config.try_exists()? {
            let file = flyenv_core::user_config::read_server_config(
                &self.owner.path,
                super::document::ENV_FILE,
            )?;
            if file.path != plan.config {
                return Ok(None);
            }
            file.text
        } else {
            String::new()
        };
        let Some(address) = plan.settings.web_address(&text) else {
            return Ok(None);
        };
        let _socket = owned_connection_at(pid, address)?;
        if !lock(&self.service)?.owns_group_member(pid) {
            return Ok(None);
        }
        let scheme = if plan.settings.tls { "https" } else { "http" };
        Ok(Some(format!("{scheme}://{address}/")))
    }
}

impl ServiceProvider for ZincSearchModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let status = owner.observe("ZincSearch")?;
        if !owner.has_child() {
            lock(&self.runtime)?.take();
        }
        Ok(status)
    }

    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _op = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop_service(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed ZincSearch"))?;
        let before = self.status()?;
        let active = lock(&self.service)?.has_child();
        let switching = active && before.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new(
                "inUse",
                "A different ZincSearch version is running",
            ));
        }
        if !switching
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "ZincSearch selection changed"));
        }
        if active
            && !switching
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(before);
        }
        let files = lock(&self.files)?;
        let mut plan = self.plan(bin)?;
        let previous = lock(&self.runtime)?
            .as_ref()
            .map(|runtime| runtime.plan.clone());
        let bind = plan.settings.bind;
        let reserved = reserve_http_listener(
            bind,
            plan.settings.connect,
            before
                .pid
                .zip(previous.as_ref())
                .map(|(pid, prior)| (pid, prior.settings.bind, prior.settings.connect)),
        )
        .map_err(|error| {
            Error::new(
                "listen",
                format!("ZincSearch cannot listen on {bind}: {error}"),
            )
        })?;
        plan.settings.data = self.ensure_data(&plan.settings)?;
        self.open_logs(&plan.install.version)?;
        drop(files);
        check_active()?;
        if self.verified_installation(bin)? != plan.install {
            return Err(Error::new(
                "selection",
                "The ZincSearch executable changed before launch",
            ));
        }
        if active {
            self.stop_service(action)?;
        }
        drop(reserved);
        // A different release may have changed a shared index before it failed.
        let recovery = previous.filter(|previous| previous.can_replace_failed(&plan));
        let mut intent = action;
        let failure = match self.launch(Arc::new(plan), &mut intent) {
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
                            "{}. Restored prior ZincSearch (PID {}).",
                            failure.message,
                            status.pid.unwrap_or_default()
                        ),
                    ));
                }
                Err(error) if matches!(error.code, "closing" | "superseded") => return Err(error),
                Err(error) => {
                    let message = format!(
                        "{}. Restoring prior ZincSearch failed: {}.",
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

fn startup_diagnostic(
    mut error: Error,
    stderr: &fs::File,
    start: u64,
    settings: &Settings,
) -> Error {
    if !matches!(error.code, "start" | "ready") {
        return error;
    }
    let mut bytes = [0; 2048];
    let Some((offset, count)) = stderr.metadata().ok().and_then(|stat| {
        let offset = start.max(stat.len().saturating_sub(bytes.len() as u64));
        stderr
            .read_at(&mut bytes, offset)
            .ok()
            .map(|count| (offset, count))
    }) else {
        return error;
    };
    let detail = &bytes[..count];
    let detail = if offset > start {
        detail
            .splitn(2, |&byte| byte == b'\n')
            .nth(1)
            .unwrap_or_default()
    } else {
        detail
    };
    let sensitive = |key: &str| {
        key.ends_with("_USER")
            || ["PASSWORD", "SECRET", "TOKEN", "API_KEY"]
                .iter()
                .any(|field| key.contains(field))
    };
    let output = String::from_utf8_lossy(detail);
    let credentials = settings
        .environment
        .iter()
        .filter(|(key, _)| sensitive(key))
        .collect::<Vec<_>>();
    for line in output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
    {
        if credentials
            .iter()
            .any(|(key, _)| line.contains(key.as_str()))
        {
            continue;
        }
        let mut line = line.to_owned();
        for (_, value) in &credentials {
            if !value.is_empty() {
                line = line.replace(value.as_str(), "[redacted]");
            }
        }
        error.message.push('\n');
        error.message.push_str(&line);
    }
    error
}
