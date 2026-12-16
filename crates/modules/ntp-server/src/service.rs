use super::*;
use flyenv_core::files::append_log_handle;
use flyenv_module_api::service::Phase;
use flyenv_platform::{command::check_active, process::OwnedProcess};
use std::{
    fs::File,
    io::ErrorKind,
    os::unix::fs::{FileExt, OpenOptionsExt},
    process::Command,
    thread,
    time::{Duration, Instant},
};

struct Output {
    file: File,
    start: u64,
}
impl Output {
    fn open(module: &NtpModule, name: &str) -> Result<Self> {
        let path = module.log_path(name)?;
        match File::options()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
        {
            Ok(_) => (),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => (),
            Err(e) => return Err(e.into()),
        }
        let file = append_log_handle(&path, &module.owner.path)?;
        Ok(Self { start: 0, file })
    }
    fn appended(&self, limit: usize) -> String {
        let mut buf = vec![0; limit];
        let n = self.file.read_at(&mut buf, self.start).unwrap_or_default();
        String::from_utf8_lossy(&buf[..n]).trim().into()
    }
}

impl NtpModule {
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            if !owner.retry_graceful_stop()? {
                owner.request_stop(|_| {
                    Err(Error::new(
                        "platform",
                        "NTP Server requires process supervision",
                    ))
                })?;
            }
        }
        let until = Instant::now() + Duration::from_secs(10);
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= until {
                return Err(Error::new("stopping", "Waiting for NTP Server to exit"));
            }
            thread::sleep(Duration::from_millis(35));
        }
    }

    fn launch(
        &self,
        bin: &Path,
        mut action: ServiceAction,

        out: Output,
        err: Output,
    ) -> Result<ServiceStatus> {
        self.verified_version(bin)?;
        let config = self.config_path(false)?;
        let tmp = tempfile::Builder::new()
            .prefix(".start-")
            .tempdir_in(&self.owner.path)?;
        let receipt = tmp.path().join("pid");
        let mut command = Command::new(bin);
        command
            .arg("-config")
            .arg(config)
            .current_dir(
                bin.parent()
                    .ok_or_else(|| Error::new("selection", "Missing NTP binary directory"))?,
            )
            .env_clear()
            .env("HOME", &self.owner.path)
            .env("PATH", "/usr/bin:/bin");
        self.verified_version(bin)?;
        {
            let mut owner = lock(&self.service)?;
            owner.require_intent(action)?;
            let child = OwnedProcess::start_group(
                command,
                out.file.try_clone()?,
                err.file.try_clone()?,
                &receipt,
            )?;
            owner.starting(bin);
            owner.attach(child);
            if let ServiceAction::RestartSaved { ref mut generation } = action {
                *generation = owner.observe("NTP Server")?.generation;
            }
        }
        // Original serviceStartSpawn uses a two-second early-exit window.
        let ready = Instant::now() + Duration::from_secs(2);
        loop {
            check_active()?;
            {
                let mut owner = lock(&self.service)?;
                owner.require_intent(action)?;
                let status = owner.observe("NTP Server")?;
                if status.state != Phase::Starting {
                    let mut message = status
                        .error
                        .unwrap_or_else(|| "NTP Server exited during startup".into());
                    for part in [err.appended(64 * 1024), out.appended(8192)] {
                        if !part.is_empty() && !message.contains(&part) {
                            message.push('\n');
                            message.push_str(&part);
                        }
                    }
                    return Err(Error::new("start", message));
                }
                if Instant::now() >= ready {
                    let pid = fs::read_to_string(&receipt)?
                        .trim()
                        .parse::<u32>()
                        .ok()
                        .filter(|&pid| pid > 1 && owner.owns_group_member(pid))
                        .ok_or_else(|| {
                            Error::new("ownership", "Missing supervised NTP Server process")
                        })?;
                    owner.ready(pid);
                    return Ok(owner.observe("NTP Server")?);
                }
            }
            thread::sleep(Duration::from_millis(35));
        }
    }
}
impl ServiceProvider for NtpModule {
    fn status(&self) -> Result<ServiceStatus> {
        Ok(lock(&self.service)?.observe("NTP Server")?)
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _op = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed NTP Server"))?;
        let old = self.status()?;
        let active = lock(&self.service)?.has_child();
        let switching = active && old.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new("inUse", "Another NTP version is running"));
        }
        let _file = lock(&self.files)?;
        if !switching
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "NTP selection changed"));
        }
        self.verified_version(bin)?;
        if active
            && !switching
            && old.state == Phase::Running
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(old);
        }
        self.config_path(true)?;
        let [out, err] = document::LOGS;
        let mut out = Output::open(self, out)?;
        let mut err = Output::open(self, err)?;
        if active {
            self.stop(action)?;
        }
        // A previous owner may still append shutdown diagnostics during stop.
        out.start = out.file.metadata()?.len();
        err.start = err.file.metadata()?.len();
        match self.launch(bin, action, out, err) {
            Ok(status) => Ok(status),
            Err(e) => {
                if lock(&self.service)?.has_child() {
                    self.stop(ServiceAction::Stop)?;
                }
                lock(&self.service)?.failed(e.message.clone());
                Err(e)
            }
        }
    }
}
