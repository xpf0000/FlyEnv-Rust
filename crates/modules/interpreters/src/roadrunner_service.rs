//! The version-scoped service exposed by MCPTools. The RoadRunner sidebar
//! continues to control user projects, which have different process owners.
use super::{InterpreterModule, ProjectRuntime, Runtime};
use flyenv_core::{
    files::{append_log_handle, checked_private_file},
    service::OwnedService,
};
use flyenv_module_api::{
    module::ServiceProvider,
    service::{Phase, ServiceAction, ServiceStatus},
};
use flyenv_platform::{command::check_active, process::OwnedProcess, version_cache::Fingerprint};
use flyenv_shared::{Error, Result, lock, managed::create_subdirectory_in};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Read, Seek, SeekFrom, Write},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

const INDEX: &str = "<html><body><h1>RoadRunner is running</h1></body></html>\n";
const TEMPLATE: &str = include_str!("roadrunner.yaml");

fn exit_message(status: std::process::ExitStatus) -> String {
    use std::os::unix::process::ExitStatusExt;
    // Darwin signal numbers, as reported by the original spawn exit event.
    const NAMES: [&str; 32] = [
        "none",
        "SIGHUP",
        "SIGINT",
        "SIGQUIT",
        "SIGILL",
        "SIGTRAP",
        "SIGABRT",
        "SIGEMT",
        "SIGFPE",
        "SIGKILL",
        "SIGBUS",
        "SIGSEGV",
        "SIGSYS",
        "SIGPIPE",
        "SIGALRM",
        "SIGTERM",
        "SIGURG",
        "SIGSTOP",
        "SIGTSTP",
        "SIGCONT",
        "SIGCHLD",
        "SIGTTIN",
        "SIGTTOU",
        "SIGIO",
        "SIGXCPU",
        "SIGXFSZ",
        "SIGVTALRM",
        "SIGPROF",
        "SIGWINCH",
        "SIGINFO",
        "SIGUSR1",
        "SIGUSR2",
    ];
    let code = status
        .code()
        .map_or_else(|| "null".to_owned(), |n| n.to_string());
    let signal = NAMES
        .get(status.signal().unwrap_or_default() as usize)
        .unwrap_or(&"unknown");
    format!("RoadRunner exited\nexit code: {code}, signal: {signal}")
}

fn initialize(root: &Path, name: &str, text: &str) -> Result<PathBuf> {
    if root.canonicalize()? != root {
        return Err(Error::new("ownership", root.display()));
    }
    let path = root.join(name);
    if !path.try_exists()? && !path.is_symlink() {
        flyenv_core::files::create_private_file(
            root,
            name,
            || Ok(check_active()?),
            |file| Ok(file.write_all(text.as_bytes())?),
        )?;
    }
    checked_private_file(&path, root)
}

// A user may replace a PID file while the process is alive. Ownership of a
// process never depends on it, and a stale record never authorizes a signal.
struct Marker {
    path: PathBuf,
    pid: u32,
    identity: Fingerprint,
}
enum MarkerLocation {
    Local,
    Global,
}

impl Marker {
    fn publish(dir: &Path, pid: u32, location: MarkerLocation) -> Result<Self> {
        let path = dir.join("roadrunner.pid");
        flyenv_core::files::create_private_file(
            dir,
            "roadrunner.pid",
            || Ok(check_active()?),
            |file| {
                write!(file, "{pid}")?;
                if matches!(location, MarkerLocation::Global) {
                    file.set_permissions(fs::Permissions::from_mode(0o755))?;
                }
                Ok(())
            },
        )?;
        let identity = Fingerprint::read(&checked_private_file(&path, dir)?)?;
        Ok(Self {
            path,
            pid,
            identity,
        })
    }
    fn retire(self) {
        if let Some(parent) = self.path.parent()
            && checked_private_file(&self.path, parent).is_ok()
            && Fingerprint::read(&self.path).ok() == Some(self.identity)
            && fs::read_to_string(&self.path).is_ok_and(|text| text == self.pid.to_string())
            && let Err(error) = fs::remove_file(self.path)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            tracing::error!(reason = %error, "Remove RoadRunner PID file failed");
        }
    }
}

struct Instance {
    service: OwnedService,
    pid: Option<u32>,
    generation: u64,
    _lease: Arc<()>,
}
#[derive(Default)]
struct Instances {
    live: BTreeMap<PathBuf, Instance>,
    markers: Vec<Marker>,
}

impl Instances {
    fn publish(&mut self, root: &Path, pid: u32) {
        for record in self.markers.drain(..) {
            record.retire();
        }
        // The two original pid files describe only the most recent launch.
        // Saving a pid is best effort after the process has been registered.
        let local = Marker::publish(root, pid, MarkerLocation::Local);
        let global = root
            .parent()
            .ok_or_else(|| Error::new("path", root.display()))
            .and_then(|base| create_subdirectory_in(base, Path::new("pid")))
            .and_then(|dir| Marker::publish(&dir, pid, MarkerLocation::Global));
        for (location, marker) in [("local", local), ("global", global)] {
            match marker {
                Ok(marker) => self.markers.push(marker),
                Err(error) => {
                    tracing::error!(location, reason = %error.message, "Save PID file failed")
                }
            }
        }
    }
    fn observe(&mut self, bin: &Path) -> Result<ServiceStatus> {
        let Some(item) = self.live.get_mut(bin) else {
            return Ok(ServiceStatus::default());
        };
        let previous = item.pid;
        let state = item.service.observe_with_exit(exit_message)?;
        if !item.service.has_child() {
            if self
                .markers
                .first()
                .is_some_and(|file| Some(file.pid) == previous)
            {
                for marker in self.markers.drain(..) {
                    marker.retire();
                }
            }
            self.live.remove(bin);
        }
        Ok(state)
    }
}

#[derive(Default)]
pub(super) struct Services {
    operation: Mutex<()>,
    instances: Arc<Mutex<Instances>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Stop {
    Requested,
    Cleanup,
}

impl Services {
    fn stop(&self, bin: &Path, mode: Stop) -> Result<ServiceStatus> {
        {
            let mut table = lock(&self.instances)?;
            let state = table.observe(bin)?;
            let Some(instance) = table.live.get_mut(bin) else {
                return Ok(state);
            };
            let service = &mut instance.service;
            if mode == Stop::Requested && instance.pid.is_some() {
                // A timed-out interrupt keeps the same child registered. Only
                // another explicit request may signal that verified PID again.
                let sent = if state.state == Phase::Stopping {
                    service.retry_interrupt_stop()?
                } else {
                    service.begin_interrupt_stop()?
                };
                if !sent {
                    return Err(Error::new("ownership", "Unverified RoadRunner process"));
                }
            } else {
                // Before a PID is verified and at host shutdown, retire the
                // supervisor we created. Never use the public pid file.
                service.request_stop(|_| {
                    Err(Error::new(
                        "platform",
                        "RoadRunner requires Unix supervision",
                    ))
                })?;
            }
        }
        let until =
            Instant::now() + Duration::from_secs(if mode == Stop::Requested { 10 } else { 6 });
        loop {
            let state = lock(&self.instances)?.observe(bin)?;
            if state.state != Phase::Stopping {
                return Ok(state);
            }
            if Instant::now() >= until {
                return Err(Error::new("stopping", "Waiting for RoadRunner to stop"));
            }
            thread::sleep(Duration::from_millis(30));
        }
    }

    pub(super) fn shutdown(&self) -> Result<()> {
        let _guard = lock(&self.operation)?;
        let bins = lock(&self.instances)?
            .live
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        let mut outcome = Ok(());
        for bin in bins {
            outcome = outcome.and(self.stop(&bin, Stop::Cleanup).map(|_| ()));
        }
        outcome
    }

    fn watch(&self, bin: &Path, generation: u64) -> Result<()> {
        let table = Arc::downgrade(&self.instances);
        let bin = bin.to_owned();
        thread::Builder::new()
            .name("roadrunner-exit".into())
            .spawn(move || {
                loop {
                    thread::sleep(Duration::from_millis(200));
                    let Some(table) = table.upgrade() else { break };
                    let Ok(mut instances) = table.lock() else {
                        break;
                    };
                    // A late poll from the previous generation must never
                    // consume the replacement process's early-exit status.
                    if instances.live.get(&bin).map(|row| row.generation) != Some(generation) {
                        break;
                    }
                    if !matches!(instances.observe(&bin), Ok(row) if row.pid.is_some()) {
                        break;
                    }
                }
            })?;
        Ok(())
    }

    fn start(&self, module: &InterpreterModule, bin: &Path) -> Result<ServiceStatus> {
        let archive = module
            .archive
            .as_ref()
            .ok_or_else(|| Error::new("selection", bin.display()))?;
        let lease = archive.lease(bin)?;
        let (version, _) = module.known(bin)?;
        let root = module.projects.root();
        if root.canonicalize()? != root {
            return Err(Error::new("ownership", root.display()));
        }
        let packages = root.join("packages");
        if bin.starts_with(&packages) && !archive.owns(&packages, bin) {
            return Err(Error::new("ownership", bin.display()));
        }
        // The Native project registry, env fields and packages live directly
        // under root. Only the isolated public folder may be served as ".".
        let public = create_subdirectory_in(root, Path::new("public"))?;
        initialize(&public, "index.html", INDEX)?;
        let config = initialize(root, ".rr.yaml", TEMPLATE)?;
        initialize(root, ".rr.yaml.default", TEMPLATE)?;
        let log = |label: &str| -> Result<File> {
            let name = format!("roadrunner-{version}-start-{label}.log");
            append_log_handle(&initialize(root, &name, "")?, root)
        };
        let stdout = log("out")?;
        let stderr = log("error")?;
        let offset = stderr.metadata()?.len();
        let diagnostic = stderr.try_clone()?;
        let mut command = Command::new(bin);
        command
            .arg("serve")
            .arg("-c")
            .arg(config)
            .arg("-w")
            .arg(public)
            .envs(std::env::vars_os())
            .current_dir(
                bin.parent()
                    .ok_or_else(|| Error::new("path", bin.display()))?,
            );
        module.known(bin)?;
        {
            let mut table = lock(&self.instances)?;
            let child = OwnedProcess::start_foreground_group(command, stdout, stderr)?;
            let mut service = OwnedService::default();
            service.starting(bin);
            let generation = service.observe("RoadRunner")?.generation;
            service.attach(child);
            table.live.insert(
                bin.to_owned(),
                Instance {
                    service,
                    pid: None,
                    generation,
                    _lease: lease,
                },
            );
        }
        let launched = self.await_launch(root, bin, diagnostic, offset);
        if launched.is_err() {
            self.stop(bin, Stop::Cleanup)?;
        }
        launched
    }

    fn await_launch(
        &self,
        root: &Path,
        bin: &Path,
        mut diagnostic: File,
        offset: u64,
    ) -> Result<ServiceStatus> {
        let until = Instant::now() + Duration::from_secs(2);
        loop {
            check_active()?;
            {
                let mut table = lock(&self.instances)?;
                let state = table.observe(bin)?;
                if state.state != Phase::Starting {
                    let mut detail = Vec::new();
                    if let Ok(metadata) = diagnostic.metadata() {
                        let start = offset.max(metadata.len().saturating_sub(8192));
                        if diagnostic.seek(SeekFrom::Start(start)).is_ok() {
                            let _ = diagnostic.take(8192).read_to_end(&mut detail);
                        }
                    }
                    let detail = String::from_utf8_lossy(&detail);
                    let why = state
                        .error
                        .as_deref()
                        .unwrap_or("RoadRunner exited before startup");
                    return Err(Error::new("start", format!("{why}\n{}", detail.trim())));
                }
                if Instant::now() >= until {
                    let item = table
                        .live
                        .get_mut(bin)
                        .ok_or_else(|| Error::new("ownership", bin.display()))?;
                    let pid = item
                        .service
                        .process_group()
                        .filter(|pid| *pid > 1 && item.service.owns_group_member(*pid))
                        .ok_or_else(|| Error::new("ownership", "Unverified RoadRunner process"))?;
                    item.service.ready(pid);
                    item.pid = Some(pid);
                    self.watch(bin, state.generation)?;
                    table.publish(root, pid);
                    return table.observe(bin);
                }
            }
            thread::sleep(Duration::from_millis(30));
        }
    }
}

impl ServiceProvider for InterpreterModule {
    fn restart_on_repeated_start(&self) -> bool {
        true
    }
    fn status(&self) -> Result<ServiceStatus> {
        Ok(self
            .owned_statuses()?
            .into_iter()
            .next()
            .unwrap_or_default())
    }
    fn owned_statuses(&self) -> Result<Vec<ServiceStatus>> {
        let mut table = lock(&self.standalone.instances)?;
        let bins = table.live.keys().cloned().collect::<Vec<_>>();
        bins.iter().map(|bin| table.observe(bin)).collect()
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        if self.runtime != Runtime::RoadRunner {
            return Err(Error::new(
                "unsupported_capability",
                "No independent runtime service",
            ));
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Expected a RoadRunner executable"))?;
        let _guard = lock(&self.standalone.operation)?;
        match action {
            ServiceAction::Stop => self.standalone.stop(bin, Stop::Requested),
            ServiceAction::StartVersion => {
                if lock(&self.standalone.instances)?.live.contains_key(bin) {
                    self.standalone.stop(bin, Stop::Requested)?;
                }
                self.standalone.start(self, bin)
            }
            _ => Err(Error::new(
                "unsupported_capability",
                "Use MCP lifecycle actions",
            )),
        }
    }
}
