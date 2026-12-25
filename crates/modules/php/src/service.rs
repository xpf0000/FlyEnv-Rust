use super::document::Paths;
use super::*;
use flyenv_core::{
    files,
    service::{OwnedService, Phase, ServiceStatus},
};
use flyenv_module_api::service::ServiceAction;
use flyenv_platform::{command, process::OwnedProcess};
use flyenv_shared::Error;
use std::{
    fs::{self, File},
    io::Write,
    process::Command,
    thread,
    time::{Duration, Instant},
};

#[cfg(target_os = "macos")]
mod upgrade;

#[derive(Default)]
pub(super) struct Instance {
    state: Mutex<OwnedService>,
    operation: Mutex<()>,
    pool_file: Mutex<Option<tempfile::NamedTempFile>>,
}
impl Instance {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.state)?;
        let s = owner.observe("PHP-FPM")?;
        if !owner.has_child() {
            lock(&self.pool_file)?.take();
        }
        Ok(s)
    }
    fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        let mut owner = lock(&self.state)?;
        owner.check_before_stop(action)?;
        owner.request_stop(|_| Err(Error::new("platform", "PHP-FPM requires Unix")))?;
        drop(owner);
        self.wait_for_stop()
    }
    fn wait_for_stop(&self) -> Result<ServiceStatus> {
        let until = Instant::now() + Duration::from_secs(8);
        loop {
            let s = self.status()?;
            // A disappearing FPM master can precede the supervisor exit observation.
            if s.state != Phase::Stopping && s.pid.is_none() {
                return Ok(s);
            }
            if Instant::now() >= until {
                return Err(Error::new("stopping", "Waiting for PHP-FPM to exit"));
            }
            thread::sleep(Duration::from_millis(25));
        }
    }
}
fn pid(path: &Path) -> Option<u32> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}
impl Paths {
    fn command(&self, effective: &Path) -> Command {
        let mut cmd = Command::new(&self.bin);
        cmd.arg("-p")
            .arg(self.dir.join("var"))
            .arg("-y")
            .arg(effective)
            .arg("-g")
            .arg(self.pid())
            .arg("-F")
            .arg("-c")
            .arg(&self.ini)
            .current_dir(&self.dir)
            .env("PHP_INI_SCAN_DIR", self.dir.join("ini-scan"));
        cmd
    }
    fn ready_file(&self, root: &Path) -> Result<tempfile::NamedTempFile> {
        let source = files::read_config(&self.fpm, root)?;
        self.checked_pool(&source.text)
    }
    pub(super) fn checked_pool(&self, text: &str) -> Result<tempfile::NamedTempFile> {
        let mut local = tempfile::NamedTempFile::new_in(&self.dir)?;
        local.write_all(self.effective_pool(text)?.as_bytes())?;
        let out =
            command::command_output(self.command(local.path()).arg("-t"), Duration::from_secs(5))?;
        if !out.status.success() {
            return Err(Error::new(
                "config",
                format!(
                    "PHP-FPM rejected the configuration ({}); see its error log",
                    out.status
                ),
            ));
        }
        Ok(local)
    }
}
impl PhpModule {
    fn instance(&self, bin: &Path) -> Result<Arc<Instance>> {
        Ok(lock(&self.instances)?
            .entry(bin.to_owned())
            .or_default()
            .clone())
    }
    pub(super) fn statuses(&self) -> Result<Vec<ServiceStatus>> {
        let states = lock(&self.instances)?.clone();
        states
            .into_iter()
            .map(|(bin, owner)| {
                let mut state = owner.status()?;
                state.bin.get_or_insert(bin);
                Ok(state)
            })
            .collect()
    }
    /// Keep the same operation -> files lock order as start. A concurrent
    /// start must fail or recheck the installation after its removal.
    #[cfg(target_os = "macos")]
    pub(super) fn with_stopped_installation<T>(
        &self,
        bin: &Path,
        verify: impl Fn() -> Result<()>,
        remove: impl FnOnce() -> Result<T>,
    ) -> Result<T> {
        let owner = self.instance(bin)?;
        let _operation = lock(&owner.operation)?;
        let _files = lock(&self.files)?;
        verify()?;
        owner.stop(ServiceAction::Stop)?;
        remove()
    }
    pub(super) fn stop_all(&self) -> Result<()> {
        let owners = lock(&self.instances)?.clone();
        let mut failure = None;
        for (_, owner) in owners {
            let _guard = lock(&owner.operation)?;
            if let Err(e) = owner.stop(ServiceAction::Stop) {
                failure.get_or_insert(e);
            }
        }
        failure.map_or(Ok(()), Err)
    }
    fn start(&self, bin: &Path, owner: &Instance, action: ServiceAction) -> Result<ServiceStatus> {
        let _files = lock(&self.files)?;
        let p = self.paths(bin)?;
        self.prepare(&p)?;
        let effective = p
            .ready_file(&self.owner.path)
            .map_err(|e| Error::new(e.code, format!("Checking the pool: {}", e.message)))?;
        if matches!(
            action,
            ServiceAction::Restart | ServiceAction::RestartSaved { .. }
        ) {
            owner
                .stop(action)
                .map_err(|e| Error::new(e.code, format!("Stopping PHP-FPM: {}", e.message)))?;
        }
        if lock(&owner.state)?.has_child() {
            return Err(Error::new(
                "running",
                "This PHP-FPM installation is already running",
            ));
        }
        let pidfile = p.pid();
        if p.socket.symlink_metadata().is_ok() || pidfile.symlink_metadata().is_ok() {
            return Err(Error::new(
                "inUse",
                "This PHP-FPM socket or PID record is occupied",
            ));
        }
        let receipt = tempfile::NamedTempFile::new_in(&p.dir)?;
        let log = File::options().create(true).append(true).open(&p.log)?;
        let mut state = lock(&owner.state)?;
        state.require_intent(action)?;
        state.starting(bin);
        // FPM's foreground master supervises its workers and drains them on TERM.
        // The shared service supervisor keeps the direct exec PID and a private stop pipe.
        let command = p.command(effective.path());
        let mut args = vec![
            std::ffi::OsString::from(format!(
                "PHP_INI_SCAN_DIR={}",
                p.dir.join("ini-scan").display()
            )),
            p.bin.as_os_str().to_owned(),
        ];
        args.extend(command.get_args().map(|s| s.to_owned()));
        let child = OwnedProcess::start_with_config(
            Path::new("/usr/bin/env"),
            &args,
            &p.dir,
            log,
            flyenv_platform::process::StopSignal::Term,
            None,
            Some(receipt.path()),
        );
        match child {
            Ok(child) => state.attach(child),
            Err(error) => {
                state.failed(error.to_string());
                return Err(error.into());
            }
        }
        *lock(&owner.pool_file)? = Some(effective);
        drop(state);
        drop(_files);
        let deadline = Instant::now() + Duration::from_secs(8);
        let ready = (|| {
            loop {
                command::check_active()?;
                if owner.status()?.state == Phase::Error {
                    return Err(Error::new(
                        "service",
                        "PHP-FPM exited during startup; see its error log",
                    ));
                }
                if let Some(actual) = pid(receipt.path())
                    && pid(&pidfile) == Some(actual)
                    && super::fastcgi::ping(&p.socket).unwrap_or(false)
                {
                    return Ok(actual);
                }
                if Instant::now() >= deadline {
                    return Err(Error::new("timeout", "PHP-FPM FastCGI readiness timed out"));
                }
                thread::sleep(Duration::from_millis(25));
            }
        })();
        match ready {
            Ok(actual) => lock(&owner.state)?.ready(actual),
            Err(e) => {
                owner.stop(ServiceAction::Stop)?;
                lock(&owner.state)?.failed(e.message.clone());
                return Err(e);
            }
        }
        let status = owner.status()?;
        #[cfg(target_os = "macos")]
        if status.state == Phase::Running
            && let Some(publish) = &self.publish_nginx_include
        {
            publish(&p.socket).map_err(|error| {
                Error::new(
                    error.code,
                    format!(
                        "PHP-FPM started, but the Nginx PHP include could not be updated: {}",
                        error.message
                    ),
                )
            })?;
        }
        Ok(status)
    }
}
impl CheckProvider for PhpModule {
    fn check(&self, bin: &Path) -> Result<String> {
        let _guard = lock(&self.files)?;
        let p = self.paths(bin)?;
        self.prepare(&p)?;
        p.ready_file(&self.owner.path)?;
        Ok("PHP-FPM configuration test succeeded".into())
    }
}
impl ServiceProvider for PhpModule {
    #[cfg(target_os = "macos")]
    fn supports_upgrade_stop(&self) -> bool {
        true
    }
    #[cfg(target_os = "macos")]
    fn stop_for_upgrade(&self, bin: &Path, pid: u32, generation: u64) -> Result<()> {
        let owner = lock(&self.instances)?
            .get(bin)
            .cloned()
            .ok_or_else(upgrade::changed)?;
        owner.stop_for_upgrade(bin, pid, generation)
    }
    fn owned_statuses(&self) -> Result<Vec<ServiceStatus>> {
        self.statuses()
    }
    fn status(&self) -> Result<ServiceStatus> {
        let selected = self.get_preferences()?.selected;
        if selected.is_empty() {
            return Ok(ServiceStatus::default());
        }
        let owner = lock(&self.instances)?.get(Path::new(&selected)).cloned();
        owner
            .map(|i| i.status())
            .unwrap_or_else(|| Ok(ServiceStatus::default()))
    }
    fn control(&self, action: ServiceAction, explicit: Option<&Path>) -> Result<ServiceStatus> {
        let selected;
        let bin = match explicit {
            Some(bin) => bin,
            None => {
                selected = self.get_preferences()?.selected;
                Path::new(&selected)
            }
        };
        if bin.as_os_str().is_empty() {
            return Err(Error::new("selection", "Select a PHP-FPM installation"));
        }
        let owner = if action == ServiceAction::Stop {
            lock(&self.instances)?.get(bin).cloned().ok_or_else(|| {
                Error::new(
                    "superseded",
                    "No owned PHP-FPM instance for this installation",
                )
            })?
        } else {
            self.paths(bin)?;
            self.instance(bin)?
        };
        let _op = OwnedService::operation(&owner.state, &owner.operation, action, Some(bin))?;
        if action == ServiceAction::Stop {
            return owner.stop(action);
        }
        self.start(bin, &owner, action)
    }
}
