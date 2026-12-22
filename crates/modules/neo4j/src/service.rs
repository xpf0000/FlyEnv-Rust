use super::{
    Neo4jModule,
    documents::{DataDirectories, InstanceFiles},
    settings::{Configuration, Ports, validate_launcher_path},
};
use flyenv_core::{
    files,
    service::OwnedService,
    web_panel::{owned_connection_at, reserve_listener},
};
use flyenv_module_api::{
    module::ServiceProvider,
    service::{Phase, ServiceAction, ServiceStatus},
};
use flyenv_platform::{
    command::{check_active, command_output},
    process::{OwnedProcess, process_arguments},
};
use flyenv_shared::{Error, Result, lock};
use std::{
    collections::BTreeSet,
    env,
    ffi::{OsStr, OsString},
    fs,
    net::TcpListener,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::Command,
    sync::MutexGuard,
    thread,
    time::{Duration, Instant},
};

struct Launch {
    bin: PathBuf,
    installation: PathBuf,
    java: PathBuf,
    files: InstanceFiles,
    revision: String,
    ports: Ports,
    reserved: Vec<TcpListener>,
    managed_data: Option<PathBuf>,
}

pub(super) struct Runtime {
    files: InstanceFiles,
    jvm: JvmIdentity,
    ports: Ports,
    _work: tempfile::TempDir,
}

#[derive(Clone)]
struct JvmIdentity {
    java: PathBuf,
    canonical_java: PathBuf,
    installation: PathBuf,
    config: PathBuf,
}

impl JvmIdentity {
    fn matches(&self, executable: &OsStr, arguments: &[OsString]) -> bool {
        (executable == self.java || executable == self.canonical_java)
            && arguments.iter().any(|arg| {
                arg == "org.neo4j.server.CommunityEntryPoint"
                    || arg == "org.neo4j.server.Neo4jCommunity"
            })
            && option_path(arguments, "--home-dir", &self.installation)
            && option_path(arguments, "--config-dir", &self.config)
    }
}

impl Neo4jModule {
    fn plan(&self, bin: &Path, java: PathBuf, before: &ServiceStatus) -> Result<Launch> {
        let release = self.verified_installation(bin)?;
        let instance = self.instance_files(&release)?;
        let document = self.normalized_config(&instance)?;
        let config = Configuration::parse(&document.text)?;
        config.validate_run_directory(&instance.pid_file)?;
        validate_launcher_path(&release.root, &release.version)?;
        validate_launcher_path(&instance.config, &release.version)?;
        config.validate_data_paths(&release.version)?;
        let ports = Ports::read(&config)?;
        let mut assigned = BTreeSet::new();
        let mut reserved = Vec::new();
        let previous = lock(&self.runtime)?
            .as_ref()
            .map(|runtime| runtime.ports.clone());
        for listener in ports.enabled() {
            let port = listener.bind.port();
            if !assigned.insert(port) {
                return Err(Error::new(
                    "config",
                    format!("Neo4j port {port} is configured more than once"),
                ));
            }
            let peers = before.pid.into_iter().flat_map(|pid| {
                previous
                    .iter()
                    .flat_map(Ports::enabled)
                    .flat_map(move |old| old.local.iter().map(move |&peer| (pid, old.bind, peer)))
            });
            reserved.extend(
                reserve_listener(listener.bind, listener.local[0], peers)
                    .map_err(|err| Error::new("port", format!("Neo4j port {port}: {err}")))?,
            );
        }
        // Preserve an explicit upstream/custom directory. FlyEnv only creates
        // and pins the default per-installation graph store.
        let managed_data = config
            .value("server.directories.data")
            .map(PathBuf::from)
            .filter(|path| *path == instance.root.join("data"));
        Ok(Launch {
            managed_data,
            bin: bin.into(),
            installation: release.root,
            java,
            files: instance,
            revision: document.revision,
            ports,
            reserved,
        })
    }

    fn spawn(
        &self,
        mut launch: Launch,
        mut action: ServiceAction,
        mut files_guard: MutexGuard<'_, DataDirectories>,
    ) -> Result<ServiceStatus> {
        files::checked_private_file(&launch.files.config, &self.owner.path)?;
        if files::read_config(&launch.files.config, &self.owner.path)?.revision != launch.revision {
            return Err(Error::new(
                "conflict",
                "Neo4j configuration changed before launch",
            ));
        }
        self.verified_installation(&launch.bin)?;
        let home = self.owner.create_subdirectory(Path::new("home"))?;
        let runtime = self.owner.create_subdirectory(Path::new("runtime"))?;
        let work = tempfile::Builder::new()
            .prefix("neo4j-")
            .tempdir_in(runtime)?;
        let receipt = work.path().join("launcher.pid");
        let conf = launch
            .files
            .config
            .parent()
            .ok_or_else(|| Error::new("path", "Missing Neo4j configuration directory"))?;
        let java = launch.java.join("bin/java");
        let jvm = JvmIdentity {
            canonical_java: java.canonicalize()?,
            java,
            installation: launch.installation.clone(),
            config: conf.to_owned(),
        };
        let mut command = Command::new(&launch.bin);
        command
            .arg("console")
            .current_dir(&launch.installation)
            .env_clear()
            .env("HOME", home)
            .env("TMPDIR", work.path())
            .env("JAVA_HOME", &launch.java)
            .env("NEO4J_HOME", &launch.installation)
            .env("NEO4J_CONF", conf)
            .env("NEO4J_CONFIG_FILE_CHARSET", "UTF-8")
            .env("PATH", launch_path(&launch)?);
        if launch.files.pid_file.try_exists()? || launch.files.pid_file.is_symlink() {
            files::checked_private_file(&launch.files.pid_file, &self.owner.path)?;
        }
        let out = launch.files.open_log("start-out")?;
        let err = launch.files.open_log("start-error")?;
        {
            let mut owner = lock(&self.service)?;
            owner.require_intent(action)?;
            check_active()?;
            if let Some(data) = &launch.managed_data {
                files_guard.check(&self.owner, data)?;
            }
            launch.reserved.clear();
            let child = OwnedProcess::start_group(command, out, err, &receipt)?;
            owner.starting(&launch.bin);
            if let ServiceAction::RestartSaved { generation } = &mut action {
                *generation = owner.observe("Neo4j")?.generation;
            }
            owner.attach(child);
            *lock(&self.runtime)? = Some(Runtime {
                files: launch.files.clone(),
                jvm: jvm.clone(),
                ports: launch.ports.clone(),
                _work: work,
            });
        }
        drop(files_guard);

        match self.wait_ready(&launch.files, &jvm, &launch.ports, action) {
            Ok(status) => Ok(status),
            Err(err) => {
                self.stop_service(ServiceAction::Stop)?;
                lock(&self.service)?.failed(err.message.clone());
                Err(err)
            }
        }
    }

    fn wait_ready(
        &self,
        files: &InstanceFiles,
        jvm: &JvmIdentity,
        ports: &Ports,
        action: ServiceAction,
    ) -> Result<ServiceStatus> {
        let deadline = Instant::now() + Duration::from_secs(60);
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
                        .unwrap_or("Neo4j stopped during launch"),
                ));
            }
            let candidate = {
                let owner = lock(&self.service)?;
                find_jvm(&owner, jvm, read_pid(&files.pid_file, &self.owner.path))?
            };
            if let Some(pid) = candidate
                && ports.enabled().all(|listener| {
                    listener
                        .local
                        .iter()
                        .copied()
                        .any(|addr| owned_connection_at(pid, addr).is_ok())
                })
            {
                let mut owner = lock(&self.service)?;
                owner.require_intent(action)?;
                if owner.owns_group_member(pid) {
                    owner.ready(pid);
                    return Ok(owner.observe("Neo4j")?);
                }
            }
            thread::sleep(Duration::from_millis(120));
        }
        Err(Error::new(
            "start",
            "Neo4j did not open its configured listeners. Review the startup logs.",
        ))
    }

    pub(super) fn stop_service(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            let current = owner.observe("Neo4j")?;
            if current.state != Phase::Stopping {
                let runtime = lock(&self.runtime)?;
                let pid = if let Some(runtime) = runtime.as_ref() {
                    find_jvm(
                        &owner,
                        &runtime.jvm,
                        current
                            .pid
                            .or_else(|| read_pid(&runtime.files.pid_file, &self.owner.path)),
                    )?
                } else {
                    None
                };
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
                        Err(Error::new(
                            "ownership",
                            "No Neo4j foreground process is owned",
                        ))
                    })?;
                }
            }
        }
        let deadline = Instant::now() + Duration::from_secs(120);
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= deadline {
                return Err(Error::new("stopping", "Neo4j is still shutting down"));
            }
            thread::sleep(Duration::from_millis(80));
        }
    }

    pub(super) fn web_url(&self) -> Result<Option<String>> {
        let _operation = self
            .operation
            .try_lock()
            .map_err(|_| Error::new("busy", "Neo4j service operation in progress"))?;
        let status = self.status()?;
        let Some(pid) = status.pid.filter(|_| status.state == Phase::Running) else {
            return Ok(None);
        };
        let Some(listener) = lock(&self.runtime)?
            .as_ref()
            .and_then(|active| active.ports.http.clone())
        else {
            return Ok(None);
        };
        let address = listener
            .local
            .into_iter()
            .find(|&addr| owned_connection_at(pid, addr).is_ok())
            .ok_or_else(|| Error::new("ownership", "Neo4j HTTP ownership not confirmed"))?;
        if !lock(&self.service)?.owns_group_member(pid) {
            return Ok(None);
        }
        Ok(Some(format!("http://{address}/")))
    }
}

fn read_pid(file: &Path, root: &Path) -> Option<u32> {
    let file = files::checked_private_file(file, root).ok()?;
    (file.metadata().ok()?.len() <= 32).then_some(())?;
    fs::read_to_string(file).ok()?.trim().parse().ok()
}

fn option_path(arguments: &[OsString], option: &str, path: &Path) -> bool {
    arguments.iter().enumerate().any(|(index, value)| {
        if value == option {
            arguments
                .get(index + 1)
                .is_some_and(|actual| actual == path)
        } else {
            value
                .as_bytes()
                .strip_prefix(option.as_bytes())
                .and_then(|suffix| suffix.strip_prefix(b"="))
                .is_some_and(|actual| actual == path.as_os_str().as_bytes())
        }
    })
}

fn is_jvm(owner: &OwnedService, identity: &JvmIdentity, pid: u32) -> Result<bool> {
    if !owner.owns_group_member(pid) {
        return Ok(false);
    }
    match process_arguments(pid) {
        Ok((executable, arguments)) => Ok(identity.matches(&executable, &arguments)),
        Err(_) if !owner.owns_group_member(pid) => Ok(false),
        Err(err) => Err(Error::new("ownership", err)),
    }
}

fn find_jvm(
    owner: &OwnedService,
    identity: &JvmIdentity,
    recorded: Option<u32>,
) -> Result<Option<u32>> {
    if let Some(pid) = recorded
        && is_jvm(owner, identity, pid)?
    {
        return Ok(Some(pid));
    }
    let Some(group) = owner.process_group() else {
        return Ok(None);
    };
    let output = command_output(
        Command::new("/bin/ps").args(["-axo", "pid=,pgid="]),
        Duration::from_secs(2),
    )?;
    if !output.status.success() {
        return Err(Error::new(
            "ownership",
            "Could not inspect the owned Neo4j process group",
        ));
    }
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let mut columns = line.split_whitespace();
        let Some(pid) = columns.next().and_then(|pid| pid.parse().ok()) else {
            continue;
        };
        if columns.next().and_then(|value| value.parse().ok()) == Some(group)
            && Some(pid) != recorded
            && is_jvm(owner, identity, pid)?
        {
            return Ok(Some(pid));
        }
    }
    Ok(None)
}

fn launch_path(launch: &Launch) -> Result<std::ffi::OsString> {
    let search = env::var_os("PATH").unwrap_or_default();
    let mut known = BTreeSet::new();
    let paths = [launch.java.join("bin"), launch.installation.join("bin")]
        .into_iter()
        .chain(env::split_paths(&search))
        .chain(["/usr/local/bin", "/usr/bin", "/bin", "/usr/sbin", "/sbin"].map(PathBuf::from))
        .filter(|path| path.is_absolute() && known.insert(path.clone()));
    env::join_paths(paths).map_err(|err| Error::new("path", err))
}

impl ServiceProvider for Neo4jModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let status = owner.observe("Neo4j")?;
        if !owner.has_child() {
            *lock(&self.runtime)? = None;
        }
        Ok(status)
    }

    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _operation = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop_service(action);
        }
        let before = self.status()?;
        let bin = bin.ok_or_else(|| Error::new("selection", "Select a Neo4j installation"))?;
        let release = self.verified_installation(bin)?;
        if action == ServiceAction::Start
            && before.state == Phase::Running
            && before.bin.as_deref() == Some(bin)
        {
            return Ok(before);
        }
        let java = self.java_for_launch(bin, &release.version)?;
        self.verify_launcher(bin, &release, &java)?;
        let mut files_guard = lock(&self.files)?;
        let plan = self.plan(bin, java, &before)?;
        if let Some(data) = &plan.managed_data {
            files_guard.check(&self.owner, data)?;
        }
        if lock(&self.service)?.has_child() {
            self.stop_service(action)?;
        }
        self.spawn(plan, action, files_guard)
    }
}
