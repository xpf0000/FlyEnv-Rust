use super::*;
use flyenv_module_api::service::Phase;
use flyenv_platform::command::check_active;

#[derive(Default)]
pub(super) struct ManagedJob {
    status: ServiceStatus,
    installed: Option<discovery::Installed>,
}
pub(super) struct Job {
    pub pid: Option<u32>,
    pub program: PathBuf,
}

#[cfg(any(target_os = "macos", test))]
fn parse_job(value: &str) -> Result<Job> {
    let field = |name: &str| {
        value
            .lines()
            .find_map(|line| line.trim().strip_prefix(name))
    };
    let pid = field("pid = ")
        .map(|value| {
            value
                .parse::<u32>()
                .ok()
                .filter(|pid| *pid > 0)
                .ok_or_else(unverified)
        })
        .transpose()?;
    let program = field("program = ")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(unverified)?;
    Ok(Job { pid, program })
}
fn unverified() -> Error {
    Error::new("service", "Cannot verify the Pure-FTPd job")
}

// Read only the Helper's per-UID label. It retains the protected job intent,
// process birth time and descendants, even after a failed bootout.
#[cfg(target_os = "macos")]
pub(super) fn inspect_job() -> Result<Option<Job>> {
    // SAFETY: getuid takes no arguments and has no caller preconditions.
    let uid = unsafe { libc::getuid() };
    let output = command_output(
        Command::new("/bin/launchctl")
            .arg("print")
            .arg(format!("system/com.flyenv.pure-ftpd.{uid}")),
        Duration::from_secs(5),
    )?;
    if !output.status.success() {
        if String::from_utf8_lossy(&output.stderr).contains("Could not find service") {
            return Ok(None);
        }
        return Err(unverified());
    }
    parse_job(std::str::from_utf8(&output.stdout).map_err(|_| unverified())?).map(Some)
}

#[cfg(target_os = "linux")]
mod systemd;
#[cfg(target_os = "linux")]
pub(super) use systemd::inspect_job;

impl PureFtpd {
    pub(super) fn account_guard(
        &self,
        bin: &Path,
    ) -> Result<std::sync::MutexGuard<'_, ManagedJob>> {
        let job = self
            .service
            .try_lock()
            .map_err(|_| Error::new("busy", "Pure-FTPd operation in progress"))?;
        self.can_refresh(&job, bin)?;
        Ok(job)
    }
    pub(super) fn can_refresh(&self, job: &ManagedJob, bin: &Path) -> Result<bool> {
        let selected = self.verify(bin)?;
        match (&job.status.state, (self.inspect_job)()?) {
            (Phase::Running, Some(observed))
                if job.status.bin.as_deref() == Some(bin)
                    && job.installed.as_ref() == Some(&selected)
                    && observed.pid == job.status.pid
                    && observed.program == bin =>
            {
                Ok(true)
            }
            (Phase::Error | Phase::Stopped, None) => Ok(false),
            _ => Err(Error::new(
                "superseded",
                "Stop the pending Pure-FTPd job before editing accounts",
            )),
        }
    }
    fn stop(&self, status: &mut ServiceStatus) -> Result<()> {
        let Some(bin) = status.bin.as_deref() else {
            return Ok(());
        };
        status.state = Phase::Stopping;
        if let Some(job) = (self.inspect_job)()?
            && (bin != job.program
                || matches!((job.pid,status.pid),(Some(now),Some(old)) if now != old))
        {
            return Err(Error::new(
                "superseded",
                "The Pure-FTPd job changed before stop",
            ));
        }
        match self.helper.stop() {
            Ok(reported)
                if reported.is_none() || status.pid.is_none() || status.pid == reported =>
            {
                *status = ServiceStatus {
                    generation: status.generation,
                    ..Default::default()
                };
                Ok(())
            }
            Ok(_) => Err(Error::new(
                "service",
                "Helper reported a different Pure-FTPd PID",
            )),
            Err(e) => {
                status.error = Some(e.message.clone());
                Err(e)
            }
        }
    }
    pub(super) fn shutdown_owned(&self) -> Result<()> {
        let mut job = lock(&self.service)?;
        self.stop(&mut job.status)
    }
}
impl ServiceProvider for PureFtpd {
    fn status(&self) -> Result<ServiceStatus> {
        let mut job = lock(&self.service)?;
        let ManagedJob {
            status: current,
            installed,
        } = &mut *job;
        if current.state == Phase::Running
            && let Some(bin) = current.bin.as_deref()
        {
            if !matches!((self.inspect_job)(), Ok(Some(observed))
                if observed.pid == current.pid && observed.program == bin)
            {
                current.state = Phase::Stopping;
                current.error =
                    Some("Pure-FTPd job not confirmed. Stop to reconcile with the Helper.".into());
            } else if self.verify(bin).ok().as_ref() != installed.as_ref() {
                current.state = Phase::Stopping;
                current.error =
                    Some("Pure-FTPd installation changed. Stop before switching version.".into());
            }
        }
        Ok(current.clone())
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let mut job = self
            .service
            .try_lock()
            .map_err(|_| Error::new("busy", "Pure-FTPd operation in progress"))?;
        let ManagedJob { status, installed } = &mut *job;
        let active = status.state == Phase::Running;
        if action == ServiceAction::Stop {
            if let (Some(requested), Some(current)) = (bin, status.bin.as_deref())
                && requested != current
            {
                return Err(Error::new(
                    "superseded",
                    "Different Pure-FTPd version is running",
                ));
            }
            status.generation = status.generation.wrapping_add(1);
            self.stop(status)?;
            return Ok(status.clone());
        }
        if status.state == Phase::Stopping {
            return Err(Error::new("inUse", "Stop the pending Pure-FTPd job first"));
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Select a Pure-FTPd installation"))?;
        if let ServiceAction::RestartSaved { generation } = action
            && (!active || status.generation != generation || status.bin.as_deref() != Some(bin))
        {
            return Err(Error::new(
                "superseded",
                "Pure-FTPd changed since the file was saved",
            ));
        }
        let switching = active && status.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new(
                "inUse",
                "Another Pure-FTPd installation is running",
            ));
        }
        let _files = lock(&self.files)?;
        let selected = self.verify(bin)?;
        if active && !switching && Some(&selected) != installed.as_ref() {
            return Err(Error::new(
                "superseded",
                "Pure-FTPd installation changed. Stop before starting again.",
            ));
        }
        if (!active || switching)
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "Pure-FTPd selection changed"));
        }
        if active
            && !switching
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(status.clone());
        }
        let config = self.launch_config()?;
        let users = users::inputs(&self.owner.path)?;
        if serde_json::to_vec(&serde_json::json!({"config":config,"users":users}))
            .map_err(|_| Error::new("config", "Invalid FTP settings"))?
            .len()
            > 1024 * 1024 - 8192
        {
            return Err(Error::new("config", "FTP settings exceed Helper limits"));
        }
        check_active()?;
        status.generation = status.generation.wrapping_add(1);
        if active {
            self.stop(status)?
        }
        if self.verify(bin)? != selected || (self.inspect_job)()?.is_some() {
            return Err(Error::new(
                "superseded",
                "Installation changed or a Pure-FTPd job already exists",
            ));
        }
        *installed = Some(selected);
        check_active()?;
        match self.helper.start(bin, &config, &users) {
            Ok(pid) => {
                status.state = Phase::Running;
                status.pid = Some(pid);
                status.bin = Some(bin.into());
                status.error = None;
                Ok(status.clone())
            }
            Err(error) => {
                if matches!(error.code, "helperUncertain" | "helperRejected") {
                    status.state = Phase::Stopping;
                    status.bin = Some(bin.into());
                } else {
                    status.state = Phase::Error
                }
                status.error = Some(error.message.clone());
                Err(error)
            }
        }
    }
}

#[test]
fn job_details_require_absolute_program_and_valid_pid() {
    let job = parse_job("program = /Applications/My tools/pure-ftpd\n pid = 431\n").unwrap();
    assert_eq!(job.pid, Some(431));
    assert_eq!(job.program, Path::new("/Applications/My tools/pure-ftpd"));
    assert!(parse_job("pid = 123").is_err());
    assert!(parse_job("program = /bin/pure-ftpd\npid = 0").is_err());
}
