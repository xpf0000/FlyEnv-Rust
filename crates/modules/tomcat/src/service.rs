use super::*;
#[cfg(unix)]
use flyenv_core::web_panel::require_ipv4_listener;
use flyenv_module_api::service::{Phase, ServiceStatus};
use flyenv_platform::command::check_active;
#[cfg(windows)]
use flyenv_platform::discovery::windows::external_path;
#[cfg(not(target_os = "linux"))]
use flyenv_platform::process::OwnedProcess;
use flyenv_shared::Error;
#[cfg(unix)]
use std::{os::unix::fs::symlink, process::Command};
#[cfg(windows)]
fn system_path(path: &Path) -> Result<String> {
    let path = path
        .to_str()
        .ok_or_else(|| Error::new("path", "Expected a Windows Tomcat directory"))?;
    Ok(external_path(path))
}
use std::{
    fs,
    net::{Ipv4Addr, TcpListener},
    thread,
    time::{Duration, Instant},
};

pub(super) struct Launch {
    pub(super) repair: Mutex<Option<site::Repair>>,
    pub(super) retired: Mutex<Vec<site::RetiredLeaf>>,
    bin: PathBuf,
    install: discovery::Distribution,
    java: discovery::Java,
    pub(super) profile: PathBuf,
    identity: base::Identity,
    runtime: Runtime,
    ports: server_xml::Listeners,
}

// A selected base may be moved or replaced while Catalina is running.
// Never let TempDir recursively remove a replacement at the old pathname.
struct Runtime {
    path: PathBuf,
    identity: (u64, u64),
}

impl Runtime {
    fn create(parent: &Path) -> Result<Self> {
        let path = tempfile::Builder::new()
            .prefix("run-")
            .tempdir_in(parent)?
            .keep();
        let identity = base::directory(&path)?;
        Ok(Self { path, identity })
    }

    fn verified(&self) -> Result<&Path> {
        if base::directory(&self.path)? != self.identity {
            return Err(Error::new("ownership", "Tomcat runtime directory changed"));
        }
        Ok(&self.path)
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        if let Ok(path) = self.verified() {
            #[cfg(windows)]
            for name in ["logs", "webapps"] {
                // Remove only the junction, never descend into the selected base.
                let entry = path.join(name);
                if let Err(error) = fs::remove_dir(&entry)
                    && error.kind() != std::io::ErrorKind::NotFound
                {
                    return;
                }
            }
            if let Err(error) = fs::remove_dir_all(path) {
                eprintln!("Failed to remove Tomcat runtime: {error}");
            }
        }
    }
}

impl Launch {
    #[cfg(unix)]
    pub(super) fn matches_install(&self, bin: &Path) -> bool {
        self.bin == bin && self.install.matches()
    }

    fn ports(&self) -> impl Iterator<Item = u16> + '_ {
        self.ports
            .http
            .iter()
            .chain(&self.ports.https)
            .copied()
            .chain(self.ports.shutdown)
    }

    fn log(&self) -> PathBuf {
        self.profile.join("logs/catalina.out")
    }

    fn ready(&self, owner: &OwnedService, pid: u32) -> Result<()> {
        for port in self.ports() {
            listener(owner, pid, port)?;
        }
        Ok(())
    }
}

impl TomcatModule {
    fn plan(&self, bin: &Path, publish: bool) -> Result<Launch> {
        let install = self.distribution(bin)?;
        let profile = self.base(&install)?;
        let identity = base::Identity::capture(&profile)?;
        let scan = ScanControl::default();
        let java = self.java(&scan.start()?, &Default::default())?;
        let runtime = Runtime::create(&profile.join("temp"))?;
        let run = runtime.verified()?;
        self.snapshot_config(&profile, run)?;
        let mut repair = None;
        if let Some(source) = &self.sites {
            let logs = self.owner.path.join("site-logs");
            let mut publication = None;
            let mut prepare = |sites: &[site::Site], commit: bool| {
                for site in sites {
                    self.owner
                        .create_subdirectory(&Path::new("site-logs").join(site.id.to_string()))?;
                }
                let changes = site::prepare(&profile, run, &logs, sites)?;
                identity.verify()?;
                if commit {
                    publication.insert(changes).apply(&profile)?;
                }
                Ok(())
            };
            let result = if publish {
                source.deploy(&mut prepare)
            } else {
                prepare(&source.read()?.items, false).map(|_| None)
            };
            if let Err(error) = result {
                if let Some(mut changes) = publication {
                    changes.rollback(&profile)?;
                }
                return Err(error);
            }
            repair = result?.map(|(revision, id)| site::Repair::new(revision, id));
        }
        for name in ["bin", "temp", "work"] {
            fs::create_dir(run.join(name))?;
        }
        // Catalina falls back to the installed setenv.sh when the private base
        // has none. An owned script keeps that default isolated.
        #[cfg(unix)]
        fs::write(
            run.join("bin/setenv.sh"),
            b"# FlyEnv's private launcher environment\n",
        )?;
        #[cfg(windows)]
        fs::write(
            run.join("bin/setenv.bat"),
            b"@rem Private Catalina environment\r\n",
        )?;
        for name in ["logs", "webapps"] {
            #[cfg(windows)]
            flyenv_platform::windows_link::create(
                &run.join(name),
                &system_path(&profile.join(name))?,
            )?;
            #[cfg(unix)]
            symlink(profile.join(name), run.join(name))?;
        }
        let ports = server_xml::listeners(&fs::read_to_string(run.join("conf/server.xml"))?)?;
        server_xml::validate_web_xml(&fs::read_to_string(run.join("conf/web.xml"))?)?;
        Ok(Launch {
            repair: Mutex::new(repair),
            retired: Default::default(),
            bin: bin.into(),
            install,
            java,
            identity,
            profile,
            runtime,
            ports,
        })
    }

    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            #[cfg(target_os = "macos")]
            let signalled = owner.retry_graceful_stop()?;
            #[cfg(windows)]
            owner.stop_owned_job()?;
            #[cfg(all(unix, not(target_os = "macos")))]
            let signalled = owner.begin_graceful_stop()?;
            #[cfg(unix)]
            if !signalled {
                owner.request_stop(|_| {
                    Err(Error::new("platform", "Tomcat requires Unix supervision"))
                })?;
            }
        }
        let end = Instant::now() + Duration::from_secs(16);
        loop {
            let state = self.status()?;
            if state.state != Phase::Stopping {
                return Ok(state);
            }
            if Instant::now() >= end {
                return Err(Error::new("stopping", "Waiting for the Tomcat JVM to stop"));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }

    fn launch(
        &self,
        plan: Arc<Launch>,
        action: &mut ServiceAction,
        reserved: Vec<TcpListener>,
    ) -> Result<ServiceStatus> {
        plan.identity.verify()?;
        if !plan.install.matches() {
            return Err(Error::new(
                "ownership",
                "The Tomcat installation or base changed",
            ));
        }
        plan.java.verify()?;
        if plan.profile.starts_with(&self.owner.path)
            && self.private_base(&plan.install)? != plan.profile
        {
            return Err(Error::new("ownership", "Private Tomcat base changed"));
        }
        let run = plan.runtime.verified()?;
        #[cfg(unix)]
        let receipt = run.join("launched.pid");
        #[cfg(unix)]
        if receipt.try_exists()? {
            fs::remove_file(&receipt)?;
        }
        let log = plan.log();
        let (output, stdout, stderr) = service_output::Capture::open(
            &plan.profile,
            &log,
            &log,
            service_output::Filter {
                secrets: vec![],
                fields: &[],
                omission: b"[Tomcat diagnostic omitted]\n",
            },
        )?;
        #[cfg(windows)]
        let command = {
            use std::os::windows::process::CommandExt;
            let system = flyenv_platform::windows_helper::system_directory()?;
            let mut command = flyenv_platform::discovery::windows::probe(&system.join("cmd.exe"));
            // The foreground batch shares the startup.bat launcher logic. No
            // edit to the installed setclasspath.bat and no detached console.
            command
                .current_dir(system_path(&plan.install.home.join("bin"))?)
                .env("JAVA_HOME", system_path(&plan.java.home)?)
                .env("JRE_HOME", system_path(&plan.java.home)?)
                .env("CATALINA_HOME", system_path(&plan.install.home)?)
                .env("CATALINA_BASE", system_path(run)?)
                .env("CATALINA_OPTS", "-Djava.net.preferIPv4Stack=true")
                .raw_arg(r#"/d /s /v:off /c "set /p FLYENV_START= && call .\catalina.bat run""#);
            command
        };
        #[cfg(unix)]
        let command = {
            let mut command = Command::new(&plan.bin);
            command
                .arg("run")
                .env_clear()
                .env("PATH", "/usr/bin:/bin")
                .env("LC_ALL", "C")
                .env("JAVA_HOME", &plan.java.home)
                .env("CATALINA_HOME", &plan.install.home)
                .env("CATALINA_BASE", run)
                .env("CATALINA_OPTS", "-Djava.net.preferIPv4Stack=true")
                .env("HOME", run)
                .current_dir(run);
            command
        };
        {
            let mut owner = lock(&self.service)?;
            owner.require_intent(*action)?;
            check_active()?;
            drop(reserved);
            #[cfg(target_os = "linux")]
            let child = {
                use flyenv_platform::helper::low_port::{self, Engine};
                low_port::start(
                    Engine::Tomcat,
                    plan.ports(),
                    &command,
                    &stdout,
                    &stderr,
                    &receipt,
                )?
            };
            #[cfg(windows)]
            let child = OwnedProcess::start_waiting_batch(command, stdout, stderr)?;
            #[cfg(all(unix, not(target_os = "linux")))]
            let child = OwnedProcess::start_group(command, stdout, stderr, &receipt)?;
            owner.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = action {
                *generation = owner.observe("Tomcat")?.generation;
            }
            owner.attach(child);
            *lock(&self.active)? = Some(plan.clone());
            *lock(&self.output)? = Some(output);
        }
        let until = Instant::now() + Duration::from_secs(if cfg!(windows) { 43 } else { 25 });
        loop {
            check_active()?;
            lock(&self.service)?.require_intent(*action)?;
            let state = self.status()?;
            if state.state != Phase::Starting {
                return Err(Error::new(
                    "start",
                    state
                        .error
                        .unwrap_or_else(|| "The Tomcat JVM exited; see Catalina Output".into()),
                ));
            }
            #[cfg(windows)]
            let running_pid = {
                let owner = lock(&self.service)?;
                plan.ports
                    .http
                    .first()
                    .and_then(|port| owner.windows_listener(*port).ok().flatten())
            };
            #[cfg(unix)]
            let running_pid = fs::read_to_string(&receipt)
                .unwrap_or_default()
                .trim()
                .parse::<u32>()
                .ok();
            if let Some(pid) = running_pid
                && pid > 1
            {
                let mut owner = lock(&self.service)?;
                owner.require_intent(*action)?;
                #[cfg(unix)]
                let owned = owner.owns_group_member(pid);
                #[cfg(windows)]
                let owned =
                    plan.ports.http.first().is_some_and(|port| {
                        owner.windows_listener(*port).ok().flatten() == Some(pid)
                    });
                if owned
                    && plan.ready(&owner, pid).is_ok()
                    && owner.observe("Tomcat")?.state == Phase::Starting
                {
                    owner.ready(pid);
                    let state = owner.observe("Tomcat")?;
                    if let Some(repair) = lock(&plan.repair)?.as_mut() {
                        repair.bind_once(state.generation);
                    }
                    return Ok(state);
                }
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "ready",
                    "Tomcat did not confirm its owned HTTP listeners; see Catalina Output",
                ));
            }
            thread::sleep(Duration::from_millis(75));
        }
    }
}

fn listener(owner: &OwnedService, pid: u32, port: u16) -> Result<()> {
    #[cfg(target_os = "linux")]
    if let Some(verified) = owner.supervised_loopback_listener(pid, port) {
        return if verified {
            Ok(())
        } else {
            Err(Error::new(
                "listen",
                "Tomcat does not own the loopback listener",
            ))
        };
    }
    #[cfg(windows)]
    if owner.windows_listener(port)? == Some(pid) {
        return Ok(());
    } else {
        return Err(Error::new(
            "listen",
            "Tomcat does not own the loopback listener",
        ));
    }
    #[cfg(target_os = "macos")]
    let _ = owner;
    #[cfg(unix)]
    require_ipv4_listener(pid, port)
}

fn reserve(
    owner: &OwnedService,
    ports: impl Iterator<Item = u16>,
    previous: Option<(&Launch, u32)>,
) -> Result<Vec<TcpListener>> {
    let mut reserved = Vec::new();
    for port in ports {
        if previous.is_some_and(|(plan, pid)| {
            plan.ports().any(|existing| existing == port) && listener(owner, pid, port).is_ok()
        }) {
            continue;
        }
        match TcpListener::bind((Ipv4Addr::LOCALHOST, port)) {
            Ok(socket) => reserved.push(socket),
            #[cfg(target_os = "linux")]
            Err(e) if flyenv_platform::helper::low_port::denied(port, &e) => continue,
            Err(err) => {
                return Err(Error::new(
                    "listen",
                    format!("Cannot bind 127.0.0.1:{port}: {err}"),
                ));
            }
        }
    }
    Ok(reserved)
}

impl CheckProvider for TomcatModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _files = lock(&self.files)?;
        let plan = self.plan(bin, false)?;
        Ok(format!(
            "Apache Tomcat {} · Java {} · {}",
            plan.install.version,
            plan.java.version,
            plan.profile.display()
        ))
    }
}

impl ServiceProvider for TomcatModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let state = owner.observe("Tomcat")?;
        if !owner.has_child() {
            lock(&self.active)?.take();
            if let Some(output) = lock(&self.output)?.take()
                && let Err(error) = output.finish()
            {
                owner.failed(error.message);
                return Ok(owner.observe("Tomcat")?);
            }
        }
        Ok(state)
    }

    fn control(&self, mut action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _operation = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Choose an installed Tomcat"))?;
        let old = self.status()?;
        let previous = lock(&self.active)?.clone();
        let switching = previous.is_some() && old.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new(
                "inUse",
                "A different Tomcat installation is running",
            ));
        }
        // The Site editor follows the live installation even if the user is
        // browsing another version. OwnedService already checked both the
        // running binary and generation for RestartSaved.
        if !switching
            && !matches!(
                action,
                ServiceAction::StartVersion | ServiceAction::RestartSaved { .. }
            )
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "Tomcat selection changed"));
        }
        if !switching
            && previous.is_some()
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(old);
        }
        let plan = {
            let _files = lock(&self.files)?;
            Arc::new(self.plan(bin, true)?)
        };
        let reserved = reserve(
            &*lock(&self.service)?,
            plan.ports(),
            previous.as_deref().zip(old.pid),
        )?;
        service_output::Capture::preflight(&plan.profile, &[&plan.log()])?;
        if previous.is_some() {
            self.stop(action)?;
        }
        match self.launch(plan.clone(), &mut action, reserved) {
            Ok(state) => Ok(state),
            Err(cause) => {
                if lock(&self.service)?.has_child() {
                    self.stop(ServiceAction::Stop)?;
                }
                if cause.code == "superseded" || check_active().is_err() {
                    return Err(cause);
                }
                if let Some(old_plan) = previous {
                    lock(&self.service)?.require_intent(action)?;
                    let reservation = reserve(&*lock(&self.service)?, old_plan.ports(), None);
                    let recovered =
                        reservation.and_then(|ports| self.launch(old_plan, &mut action, ports));
                    if recovered.is_ok() {
                        return Err(Error::new(
                            cause.code,
                            format!("{}\nRestored the previous Tomcat runtime.", cause.message),
                        ));
                    }
                    self.stop(ServiceAction::Stop)?;
                    let message = format!(
                        "{}\nCould not restore the previous Tomcat runtime.",
                        cause.message
                    );
                    lock(&self.service)?.failed(message.clone());
                    return Err(Error::new(cause.code, message));
                }
                lock(&self.service)?.failed(cause.message.clone());
                Err(cause)
            }
        }
    }
}
