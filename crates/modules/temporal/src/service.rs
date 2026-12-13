use super::{
    Cli, Distribution, TemporalModule,
    runtime_config::{self, Listeners},
};
use flyenv_core::{
    download::managed_zip::{Packages, Publisher},
    files,
    service::OwnedService,
    web_panel::{owned_connection, require_ipv4_listener},
};
use flyenv_module_api::{
    module::ServiceProvider,
    service::{Phase, ServiceAction, ServiceStatus},
};
use flyenv_platform::{
    command::{check_active, command_output},
    discovery::version_components,
    process::OwnedProcess,
};
use flyenv_shared::{Error, Result, lock};
use std::{
    fs, io,
    net::{Ipv4Addr, TcpListener},
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Arc, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

struct Launch {
    bin: PathBuf,
    version: String,
    config: PathBuf,
    revision: String,
    args: Vec<std::ffi::OsString>,
    listeners: Listeners,
}

pub(super) struct Runtime {
    listeners: Listeners,
    _work: tempfile::TempDir,
}

pub(super) struct Bootstrap {
    cancelled: Arc<AtomicBool>,
    handle: JoinHandle<()>,
}

impl Bootstrap {
    fn stop(self) {
        self.cancelled.store(true, Ordering::Release);
        self.handle.thread().unpark();
        let _ = self.handle.join();
    }
}

impl<D: Distribution> TemporalModule<D> {
    fn launch_plan(&self, bin: &Path, current: &ServiceStatus) -> Result<Launch> {
        let selected = self.verified_installation(bin)?;
        let config = self.service_config(&selected.version)?;
        let doc = files::read_config(&config, &self.owner.path)?;
        let (args, listeners) = if D::DEV_SERVER {
            let (args, listeners) = runtime_config::cli_arguments(&doc.text, &self.owner.path)?;
            (args.into_iter().map(Into::into).collect(), listeners)
        } else {
            let listeners = runtime_config::server_listeners(&doc.text, &self.owner.path)?;
            (
                vec![
                    "--config-file".into(),
                    config.as_os_str().to_owned(),
                    "start".into(),
                ],
                listeners,
            )
        };
        let previous = lock(&self.runtime)?.as_ref().map(|r| r.listeners.clone());
        for port in listeners.assigned() {
            let belongs_to_current = current.pid.is_some_and(|pid| {
                previous
                    .as_ref()
                    .is_some_and(|active| active.assigned().any(|value| value == port))
                    && owned_connection(pid, port).is_ok()
            });
            if !belongs_to_current {
                TcpListener::bind((Ipv4Addr::LOCALHOST, port))
                    .map_err(|err| Error::new("port", format!("{} port {port}: {err}", D::NAME)))?;
            }
        }
        Ok(Launch {
            bin: bin.into(),
            version: selected.version,
            config,
            revision: doc.revision,
            args,
            listeners,
        })
    }

    fn start_service(
        &self,
        plan: Launch,
        mut action: ServiceAction,
        files_guard: MutexGuard<'_, ()>,
    ) -> Result<ServiceStatus> {
        files::checked_private_file(&plan.config, &self.owner.path)?;
        if files::read_config(&plan.config, &self.owner.path)?.revision != plan.revision {
            return Err(Error::new(
                "conflict",
                "Temporal configuration changed before launch",
            ));
        }
        self.verified_installation(&plan.bin)?;
        let home = self.owner.create_subdirectory(Path::new("home"))?;
        let work_dir = self.owner.create_subdirectory(Path::new("runtime"))?;
        let work = tempfile::Builder::new()
            .prefix("launch-")
            .tempdir_in(work_dir)?;
        let receipt = work.path().join("launched.pid");
        let out = self.open_service_log(&plan.version, "out")?;
        let err = self.open_service_log(&plan.version, "error")?;
        let mut command = Command::new(&plan.bin);
        command
            .env_clear()
            .env("HOME", &home)
            .env("TMPDIR", work.path())
            .env("PATH", "/usr/bin:/bin")
            .current_dir(&self.owner.path)
            .args(&plan.args);
        {
            let mut service = lock(&self.service)?;
            service.require_intent(action)?;
            check_active()?;
            let child = OwnedProcess::start_group(command, out, err, &receipt)?;
            service.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = &mut action {
                *generation = service.observe(D::NAME)?.generation;
            }
            service.attach(child);
            *lock(&self.runtime)? = Some(Runtime {
                listeners: plan.listeners.clone(),
                _work: work,
            });
        }
        drop(files_guard);

        match self.wait_ready(&receipt, &plan.listeners, action) {
            Ok(status) => {
                if !D::DEV_SERVER {
                    self.bootstrap_namespace(&status, &plan, home);
                }
                Ok(status)
            }
            Err(err) => {
                self.stop_service(ServiceAction::Stop)?;
                lock(&self.service)?.failed(err.message.clone());
                Err(err)
            }
        }
    }

    fn wait_ready(
        &self,
        receipt: &Path,
        listeners: &Listeners,
        action: ServiceAction,
    ) -> Result<ServiceStatus> {
        let deadline = Instant::now() + Duration::from_secs(45);
        while Instant::now() < deadline {
            check_active()?;
            let status = self.status()?;
            lock(&self.service)?.require_intent(action)?;
            if status.state != Phase::Starting {
                return Err(Error::new(
                    "start",
                    status
                        .error
                        .as_deref()
                        .unwrap_or("Temporal stopped before opening its ports"),
                ));
            }
            if let Ok(text) = fs::read_to_string(receipt)
                && let Ok(pid) = text.trim().parse::<u32>()
                && lock(&self.service)?.owns_group_member(pid)
                && listeners
                    .required()
                    .all(|port| owned_connection(pid, port).is_ok())
            {
                let mut service = lock(&self.service)?;
                service.require_intent(action)?;
                if service.owns_group_member(pid) {
                    service.ready(pid);
                    return Ok(service.observe(D::NAME)?);
                }
            }
            thread::sleep(Duration::from_millis(100));
        }
        Err(Error::new(
            "start",
            "Temporal did not open its configured ports. Review the startup logs.",
        ))
    }

    pub(super) fn stop_service(&self, action: ServiceAction) -> Result<ServiceStatus> {
        if let Some(attempt) = lock(&self.namespace)?.take() {
            attempt.stop();
        }
        {
            let mut service = lock(&self.service)?;
            service.check_before_stop(action)?;
            if !service.begin_interrupt_stop()? {
                service.request_stop(|_| {
                    Err(Error::new(
                        "ownership",
                        "Temporal has no owned foreground process",
                    ))
                })?;
            }
        }
        let deadline = Instant::now() + Duration::from_secs(45);
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= deadline {
                return Err(Error::new("stopping", "Temporal is still shutting down"));
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    pub(super) fn dev_web_url(&self) -> Result<Option<String>> {
        let status = self.status()?;
        let Some(pid) = status.pid.filter(|_| status.state == Phase::Running) else {
            return Ok(None);
        };
        let Some(port) = lock(&self.runtime)?
            .as_ref()
            .and_then(|runtime| runtime.listeners.ui)
        else {
            return Ok(None);
        };
        let _socket = owned_connection(pid, port)?;
        let current = self.status()?;
        if (current.pid, current.generation) != (Some(pid), status.generation) {
            return Ok(None);
        }
        Ok(Some(format!("http://127.0.0.1:{port}/")))
    }

    pub(super) fn open_panel(&self) -> Result<String> {
        let status = self.status()?;
        let Some(pid) = status.pid.filter(|_| status.state == Phase::Running) else {
            return Err(Error::new(
                "stopped",
                "Start Temporal before opening its Web UI",
            ));
        };
        {
            let _files = lock(&self.files)?;
            self.ui_config()?;
        }
        let panel = self
            .panel
            .as_ref()
            .ok_or_else(|| Error::new("unsupported_capability", "Temporal Web UI"))?;
        panel.open(&self.owner.path, || {
            // The panel calls this under its own state lock. A parent control
            // may already hold the operation guard and still be stopping it.
            let _operation = self.operation.try_lock().map_err(|_| {
                Error::new(
                    "superseded",
                    "Temporal is switching or stopping its service",
                )
            })?;
            let current = self.status()?;
            if current.state != Phase::Running
                || (current.pid, current.generation) != (Some(pid), status.generation)
            {
                return Err(Error::new(
                    "superseded",
                    "Temporal stopped while opening its Web UI",
                ));
            }
            Ok(())
        })
    }

    fn bootstrap_namespace(&self, status: &ServiceStatus, plan: &Launch, home: PathBuf) {
        let Some(pid) = status.pid else { return };
        let Some(parent) = self.owner.path.parent() else {
            return;
        };
        let Ok(Some(bin)) = managed_cli(&parent.join("temporal-cli")) else {
            return;
        };
        let Ok(mut slot) = self.namespace.lock() else {
            return;
        };
        let cancelled = Arc::new(AtomicBool::new(false));
        let abort = cancelled.clone();
        let service = self.service.clone();
        let operation = self.operation.clone();
        let generation = status.generation;
        let grpc = plan.listeners.grpc;
        let root = self.owner.path.clone();
        let log = self.service_log_path(&plan.version, "out");
        let address = format!("127.0.0.1:{grpc}");
        let launch = thread::Builder::new().name("temporal-namespace".into()).spawn(move || {
            for _ in 0..3 {
                thread::park_timeout(Duration::from_secs(3));
                if abort.load(Ordering::Acquire) { return; }
                let Ok(_operation) = operation.try_lock() else { continue };
                let current = lock(&service).and_then(|mut state| state.observe("Temporal").map_err(Into::into));
                if !current.is_ok_and(|state| state.state == Phase::Running && state.pid == Some(pid) && state.generation == generation) {
                    return;
                }
                if require_ipv4_listener(pid, grpc).is_err()
                    || !Packages::<Cli>::owned_bin(&root.with_file_name("temporal-cli").join(Cli::DIRECTORY), &bin)
                {
                    continue;
                }
                let mut command = Command::new(&bin);
                command.current_dir(&root).env_clear()
                    .env("HOME", &home).env("TMPDIR", &home).env("PATH", "/usr/bin:/bin")
                    .args(["operator", "namespace", "create", "--namespace", "default", "--address", &address]);
                if command_output(&mut command, Duration::from_secs(4)).is_ok_and(|output| {
                    output.status.success()
                        || String::from_utf8_lossy(&output.stderr).to_ascii_lowercase().contains("already exist")
                }) {
                    let _ = files::append_log_line(&log, &root, "Temporal default namespace is ready");
                    return;
                }
            }
            if !abort.load(Ordering::Acquire) {
                let _ = files::append_log_line(&log, &root,
                    "Temporal default namespace was not created automatically. Run: temporal operator namespace create --namespace default");
            }
        });
        if let Ok(handle) = launch {
            *slot = Some(Bootstrap { cancelled, handle });
        }
    }
}

fn managed_cli(root: &Path) -> Result<Option<PathBuf>> {
    let packages = root.join(Cli::DIRECTORY);
    let entries = match fs::read_dir(&packages) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.into()),
    };
    let mut installs: Vec<_> = entries
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let name = entry.file_name();
            let version = version_components(name.to_str()?.strip_prefix("temporal-")?)?;
            let bin = entry.path().join(Cli::BIN);
            Packages::<Cli>::owned_bin(&packages, &bin).then_some((version, bin))
        })
        .collect();
    installs.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    Ok(installs.pop().map(|(_, bin)| bin))
}

impl<D: Distribution> ServiceProvider for TemporalModule<D> {
    fn status(&self) -> Result<ServiceStatus> {
        let mut service = lock(&self.service)?;
        let status = service.observe(D::NAME)?;
        if !service.has_child() {
            *lock(&self.runtime)? = None;
        }
        Ok(status)
    }

    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _operation = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        let before = self.status()?;
        if action == ServiceAction::Stop {
            self.stop_panel()?;
            return self.stop_service(action);
        }
        let bin = bin
            .ok_or_else(|| Error::new("selection", format!("Select a {} installation", D::NAME)))?;
        if action == ServiceAction::Start
            && before.state == Phase::Running
            && before.bin.as_deref() == Some(bin)
        {
            self.verified_installation(bin)?;
            return Ok(before);
        }
        // Serialize writes through planning, stopping and spawning. Never wait
        // for process readiness while holding the document lock.
        let files_guard = lock(&self.files)?;
        let plan = self.launch_plan(bin, &before)?;
        self.stop_panel()?;
        if lock(&self.service)?.has_child() {
            self.stop_service(action)?;
        }
        self.start_service(plan, action, files_guard)
    }
}
