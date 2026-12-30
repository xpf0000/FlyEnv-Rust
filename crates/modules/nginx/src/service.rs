use super::sites::SiteAction;
use super::*;
use std::{
    io::{Read, Seek, SeekFrom},
    process::Command,
    thread,
    time::{Duration, Instant},
};

pub(crate) use flyenv_core::service::OwnedService as Service;
use flyenv_core::service::{Phase, ServiceStatus};
use flyenv_module_api::service::ServiceAction;
#[cfg(not(target_os = "linux"))]
use flyenv_platform::process::{OwnedProcess, StopSignal};
#[cfg(target_os = "linux")]
mod listen_ports;
#[cfg(all(unix, not(target_os = "macos")))]
use std::process::Stdio;

fn service_error(message: impl Into<String>) -> Error {
    let text = message.into();
    let code = if text.contains("Address already in use") || text.contains("10048") {
        "portInUse"
    } else if text.contains("Permission denied") || text.contains("Access is denied") {
        "permission"
    } else {
        "nginx"
    };
    Error::new(code, text)
}
fn tail(path: &Path, from: u64) -> Result<String> {
    let mut f = File::open(path)?;
    let len = f.metadata()?.len();
    f.seek(SeekFrom::Start(
        from.min(len).max(len.saturating_sub(32768)),
    ))?;
    let mut bytes = Vec::new();
    f.take(32768).read_to_end(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).trim().to_owned())
}

impl NginxModule {
    fn arguments(&self) -> Vec<std::ffi::OsString> {
        // Relative PID and log paths resolve under -p, including prefixes
        // containing spaces or non-ASCII characters. Always own the master.
        vec![
            "-p".into(),
            self.prefix().into(),
            "-e".into(),
            self.prefix().join("logs/error.log").into(),
            "-c".into(),
            self.config().into(),
            "-g".into(),
            "pid logs/nginx.pid; error_log logs/error.log; daemon off;".into(),
        ]
    }
    fn validate(&self, bin: &Path, action: SiteAction) -> Result<(String, BTreeSet<SocketAddr>)> {
        let sites = self.prepare_sites(action)?;
        for warning in sites.warnings {
            tracing::warn!("Managed site: {warning}");
        }
        self.checked_file(&self.config())?;
        for name in ["nginx.pid", "access.log", "error.log"] {
            let log = self.prefix().join("logs").join(name);
            if log.try_exists()? || log.is_symlink() {
                self.checked_log(&log)?;
            }
        }
        let out = flyenv_platform::command::command_output(
            Command::new(bin).args(self.arguments()).arg("-t"),
            std::time::Duration::from_secs(8),
        )?;
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stderr),
            String::from_utf8_lossy(&out.stdout)
        );
        // Some Linux builds bind listeners even during -t. A confirmed
        // successful parse followed solely by low-port EACCES must reach
        // the original startup path. A Check still returns the real -t result.
        #[cfg(target_os = "linux")]
        if action == SiteAction::Start && listen_ports::test_needs_binding(&text) {
            return Ok((text.trim().to_owned(), sites.ports));
        }
        if out.status.success() {
            Ok((text.trim().to_owned(), sites.ports))
        } else {
            Err(service_error(text))
        }
    }
    pub(crate) fn status(&self) -> Result<ServiceStatus> {
        Ok(lock(&self.service)?.observe("Nginx")?)
    }
    pub(crate) fn check_config(&self, executable: &Path) -> Result<String> {
        let _operation = self.service_operation()?;
        self.status()?;
        self.validate(&self.selected(executable)?, SiteAction::Check)
            .map(|(notice, _)| notice)
    }
    fn service_operation(&self) -> Result<std::sync::MutexGuard<'_, ()>> {
        self.operations
            .try_lock()
            .map_err(|_| Error::new("busy", "Service operation already in progress"))
    }
    pub(crate) fn control(
        &self,
        action: ServiceAction,
        executable: Option<&Path>,
    ) -> Result<ServiceStatus> {
        let _operation = Service::operation(&self.service, &self.operations, action, executable)?;
        self.status()?;
        if action == ServiceAction::Stop {
            return self.stop();
        }
        let executable = executable.ok_or_else(|| Error::new("argument", "bin"))?;
        let bin = self.selected(executable)?;
        // An Electron master may still own this prefix. Do not repair its
        // configuration or create logs before discovering that it is live.
        #[cfg(target_os = "macos")]
        if !lock(&self.service)?.has_child() {
            self.stale_pidfile()?;
        }
        // Check before stopping a running service on restart.
        let (_, site_ports) = self.validate(&bin, SiteAction::Start).inspect_err(|e| {
            if let Ok(mut s) = self.service.lock()
                && !s.has_child()
            {
                s.failed(e.message.clone());
            }
        })?;
        if matches!(
            action,
            ServiceAction::Restart | ServiceAction::RestartSaved { .. }
        ) {
            self.stop_if_current(action)?;
        }
        if lock(&self.service)?.has_child() {
            return Err(Error::new("running", "Stop the active version first"));
        }
        if let Err(error) = self.spawn(&bin, action) {
            if matches!(error.code, "superseded" | "closing") {
                return Err(error);
            }
            self.stop()?;
            let mut s = lock(&self.service)?;
            s.failed(error.message.clone());
            return Err(error);
        }
        *lock(&self.live_site_ports)? = site_ports;
        self.status()
    }
    fn stale_pidfile(&self) -> Result<Option<PathBuf>> {
        let pidfile = self.prefix().join("logs/nginx.pid");
        // A live, untracked master can be left briefly after a host crash.
        if pidfile.try_exists()? {
            let pid_text = fs::read_to_string(self.checked_log(&pidfile)?)?;
            #[cfg(target_os = "macos")]
            if let Ok(pid) = pid_text.trim().parse::<i32>()
                && pid > 1
                && nix::sys::signal::kill(nix::unistd::Pid::from_raw(pid), None)
                    != Err(nix::errno::Errno::ESRCH)
            {
                return Err(Error::new(
                    "inUse",
                    "Existing prefix PID is live or inaccessible",
                ));
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            if let Ok(pid) = pid_text.trim().parse::<u32>()
                && pid > 1
                && Command::new("/bin/kill")
                    .args(["-0", &pid.to_string()])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()?
                    .success()
            {
                return Err(Error::new(
                    "inUse",
                    "Existing prefix PID is live; retry after its owning session exits",
                ));
            }
            #[cfg(not(unix))]
            if !pid_text.trim().is_empty() {
                return Err(Error::new(
                    "inUse",
                    "Inspect the existing prefix PID before starting",
                ));
            }
            return Ok(Some(pidfile));
        }
        Ok(None)
    }
    fn spawn(&self, bin: &Path, action: ServiceAction) -> Result<()> {
        let pidfile = self.prefix().join("logs/nginx.pid");
        if let Some(stale) = self.stale_pidfile()? {
            fs::remove_file(stale)?;
        }
        let error_log = self.prefix().join("logs/error.log");
        let mut opts = File::options();
        opts.create(true).append(true);
        let err = opts.open(&error_log)?;
        let offset = err.metadata()?.len();
        let receipt = tempfile::NamedTempFile::new_in(self.prefix().join("run"))?;
        #[cfg(target_os = "linux")]
        let ports = listen_ports::expanded(bin, &self.arguments());
        {
            let mut owner = lock(&self.service)?;
            owner.require_intent(action)?;
            owner.starting(bin);
            #[cfg(target_os = "linux")]
            let child = {
                use flyenv_platform::helper::low_port::{self, Engine};
                let mut command = Command::new(bin);
                command.args(self.arguments()).current_dir(self.prefix());
                low_port::start(
                    Engine::Nginx,
                    ports,
                    &command,
                    &File::options().write(true).open("/dev/null")?,
                    &err,
                    receipt.path(),
                )?
            };
            #[cfg(not(target_os = "linux"))]
            let child = OwnedProcess::start_with_config(
                bin,
                &self.arguments(),
                &self.prefix(),
                err,
                StopSignal::Quit,
                None,
                Some(receipt.path()),
            )?;
            owner.attach(child);
        }
        #[cfg(target_os = "macos")]
        let observe_at = Instant::now() + Duration::from_secs(2);
        let until = Instant::now() + Duration::from_secs(8);
        loop {
            let state = self.status()?;
            if state.state == Phase::Error {
                let text = tail(&error_log, offset)?;
                return Err(service_error(if text.is_empty() {
                    state.error.unwrap_or_default()
                } else {
                    text
                }));
            }
            if let Ok(raw) = fs::read_to_string(&pidfile)
                && let Ok(pid) = raw.trim().parse::<u32>()
                && pid > 1
                && (!cfg!(unix)
                    || fs::read_to_string(receipt.path())
                        .is_ok_and(|owned| owned.trim() == raw.trim()))
            {
                #[cfg(target_os = "macos")]
                {
                    let check = || -> Result<()> {
                        if self.status()?.state != Phase::Starting {
                            return Err(service_error("Nginx exited during startup"));
                        }
                        if !fs::read_to_string(&pidfile).is_ok_and(|text| text.trim() == raw.trim())
                            || !fs::read_to_string(receipt.path())
                                .is_ok_and(|text| text.trim() == raw.trim())
                        {
                            return Err(service_error("Nginx startup PID changed"));
                        }
                        Ok(())
                    };
                    // A master can publish its PID while retrying a failed bind.
                    // Start the two-second observation period at spawn, not PID publication.
                    thread::sleep(observe_at.saturating_duration_since(Instant::now()));
                    let verified = verify_owner(
                        bin,
                        pid,
                        flyenv_platform::process::process_arguments,
                        || {
                            thread::sleep(Duration::from_millis(500));
                            check()
                        },
                    )
                    .and_then(|_| check());
                    if let Err(error) = verified {
                        let message = tail(&error_log, offset)?;
                        return Err(if message.is_empty() {
                            error
                        } else {
                            service_error(message)
                        });
                    }
                }
                let mut s = lock(&self.service)?;
                s.ready(pid);
                return Ok(());
            }
            if Instant::now() >= until {
                return Err(service_error(format!(
                    "Timed out awaiting nginx PID. {}",
                    tail(&error_log, offset)?
                )));
            }
            thread::sleep(Duration::from_millis(35));
        }
    }
    pub(crate) fn stop(&self) -> Result<ServiceStatus> {
        self.stop_if_current(ServiceAction::Stop)
    }
    fn stop_if_current(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            owner.request_stop(|bin| {
                let out = flyenv_platform::command::command_output(
                    Command::new(bin)
                        .args(self.arguments())
                        .args(["-s", "quit"]),
                    std::time::Duration::from_secs(8),
                )?;
                if out.status.success() {
                    Ok(())
                } else {
                    Err(service_error(String::from_utf8_lossy(&out.stderr)))
                }
            })?;
        }
        let limit = Instant::now() + Duration::from_secs(8);
        loop {
            let state = self.status()?;
            if state.state != Phase::Stopping {
                return Ok(state);
            }
            if Instant::now() >= limit {
                return Err(Error::new(
                    "stopping",
                    "Waiting for active Nginx connections to finish",
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
}

impl Drop for NginxModule {
    fn drop(&mut self) {
        if let Err(error) = self.shutdown_operations() {
            tracing::warn!("Nginx shutdown: {error}");
        }
    }
}

#[cfg(target_os = "macos")]
fn verify_owner(
    bin: &Path,
    pid: u32,
    mut inspect: impl FnMut(u32) -> std::io::Result<(std::ffi::OsString, Vec<std::ffi::OsString>)>,
    mut wait: impl FnMut() -> Result<()>,
) -> Result<()> {
    // Keep the original verdict if macOS cannot return any process record.
    // The caller still requires a live supervisor and matching PID receipts.
    for _ in 0..10 {
        wait()?;
        match inspect(pid) {
            Ok((exe, args)) => {
                let executable = Path::new(&exe);
                if executable == bin
                    || executable.canonicalize().is_ok_and(|path| path == bin)
                    || args.get(1).is_some_and(|arg| {
                        Path::new(arg) == bin
                            && matches!(
                                executable.file_name().and_then(|name| name.to_str()),
                                Some("sh" | "bash" | "zsh")
                            )
                    })
                {
                    return Ok(());
                }
                return Err(service_error("Nginx startup PID has changed owner"));
            }
            Err(error) if error.raw_os_error() == Some(nix::libc::ESRCH) => {
                return Err(service_error("Nginx exited during startup"));
            }
            Err(_) => {}
        }
    }
    Ok(())
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn startup_retries_only_unreadable_process_records() -> Result<()> {
    let bin = Path::new("/test/nginx");
    let mut calls = 0;
    verify_owner(
        bin,
        42,
        |pid| {
            assert_eq!(pid, 42);
            calls += 1;
            Err(std::io::ErrorKind::PermissionDenied.into())
        },
        || Ok(()),
    )?;
    assert_eq!(calls, 10);
    calls = 0;
    verify_owner(
        bin,
        42,
        |_| {
            calls += 1;
            if calls < 3 {
                return Err(std::io::ErrorKind::PermissionDenied.into());
            }
            Ok((bin.into(), vec![]))
        },
        || Ok(()),
    )?;
    assert_eq!(calls, 3);
    calls = 0;
    let result = verify_owner(
        bin,
        42,
        |_| {
            calls += 1;
            Ok(("/other".into(), vec![bin.into()]))
        },
        || Ok(()),
    );
    assert!(result.is_err());
    assert_eq!(calls, 1);
    Ok(())
}
