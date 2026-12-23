use super::*;
use flyenv_core::{
    files::append_log_handle,
    service_output::{Capture, Filter},
};
use flyenv_module_api::service::Phase;
use flyenv_platform::{command::check_active, process::OwnedProcess};
use std::{
    fs::File,
    io::ErrorKind,
    os::unix::fs::{FileExt, MetadataExt, OpenOptionsExt},
    process::Command,
    thread,
    time::{Duration, Instant},
};

struct Output {
    file: File,
    start: u64,
}
impl Output {
    fn open<const CLIENT: bool>(module: &FrpModule<CLIENT>, name: &str) -> Result<Self> {
        let path = module.log_path(name)?;
        if path.try_exists()?
            && let Err(error) = File::options()
                .append(true)
                .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
                .open(&path)
        {
            let meta = path.symlink_metadata()?;
            if error.kind() != ErrorKind::PermissionDenied
                || !meta.is_file()
                || meta.uid() != 0
                || meta.nlink() != 1
            {
                return Err(error.into());
            }
            let backup = tempfile::Builder::new()
                .prefix(&format!("{name}.previous-{}-", std::process::id()))
                .tempfile_in(&module.owner.path)?
                .into_temp_path();
            let backup = backup.keep().map_err(|e| e.error)?;
            if let Err(error) = fs::rename(&path, &backup) {
                if let Err(cleanup) = fs::remove_file(backup) {
                    return Err(Error::new(
                        "io",
                        format!("{error} (backup cleanup: {cleanup})"),
                    ));
                }
                return Err(error.into());
            }
        }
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

impl<const CLIENT: bool> FrpModule<CLIENT> {
    fn finish_capture(&self) -> Result<()> {
        if let Some(capture) = lock(&self.capture)?.take() {
            capture.finish()?;
        }
        Ok(())
    }

    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            if !owner.retry_interrupt_stop()? {
                owner.request_stop(|_| {
                    Err(Error::new("platform", "FRP requires process supervision"))
                })?;
            }
        }
        let start = Instant::now();
        let mut retried = false;
        let until = start + Duration::from_secs(10);
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            // /bin/sh may launch an asynchronous command with SIGINT ignored.
            // Keep the original interrupt first, then revalidate membership
            // before requesting graceful termination within the same deadline.
            if !retried && start.elapsed() >= Duration::from_secs(1) {
                retried = true;
                lock(&self.service)?.retry_graceful_stop()?;
            }
            if Instant::now() >= until {
                return Err(Error::new("stopping", "Waiting for FRP to exit"));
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
        let config = if CLIENT {
            self.config_path("")?
        } else {
            server::preflight(&self.owner.path)?
        };
        let text = profiles::read(&config)?;
        let tmp = tempfile::Builder::new()
            .prefix(".start-")
            .tempdir_in(&self.owner.path)?;
        let receipt = tmp.path().join("pid");
        let mut command = Command::new(bin);
        command
            .arg("-c")
            .arg(config)
            .current_dir(
                bin.parent()
                    .ok_or_else(|| Error::new("selection", "Missing FRP binary directory"))?,
            )
            .env_clear()
            .env("HOME", &self.owner.path)
            .env("PATH", "/usr/bin:/bin");
        let filter = diagnostics(&text, &mut command)?;
        let [stdout, stderr] = self.log_names();
        let (capture, stdout, stderr) = Capture::open(
            &self.owner.path,
            &self.log_path(stdout)?,
            &self.log_path(stderr)?,
            filter,
        )?;
        self.verified_version(bin)?;
        {
            let mut owner = lock(&self.service)?;
            owner.require_intent(action)?;
            let child = OwnedProcess::start_group(command, stdout, stderr, &receipt)?;
            owner.starting(bin);
            owner.attach(child);
            *lock(&self.capture)? = Some(capture);
            if let ServiceAction::RestartSaved { ref mut generation } = action {
                *generation = owner.observe(self.manifest().type_flag)?.generation;
            }
        }
        // Original serviceStartSpawn uses a two-second early-exit window.
        let ready = Instant::now() + Duration::from_secs(2);
        loop {
            check_active()?;
            {
                let mut owner = lock(&self.service)?;
                owner.require_intent(action)?;
                let status = owner.observe(self.manifest().type_flag)?;
                if status.state != Phase::Starting {
                    self.finish_capture()?;
                    let mut message = status
                        .error
                        .unwrap_or_else(|| "FRP exited during startup".into());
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
                        .ok_or_else(|| Error::new("ownership", "Missing supervised FRP process"))?;
                    owner.ready(pid);
                    return Ok(owner.observe(self.manifest().type_flag)?);
                }
            }
            thread::sleep(Duration::from_millis(35));
        }
    }
}
impl<const CLIENT: bool> ServiceProvider for FrpModule<CLIENT> {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let mut status = owner.observe(self.manifest().type_flag)?;
        if !owner.has_child() {
            self.finish_capture()?;
        } else if let Some(capture) = lock(&self.capture)?.as_ref()
            && let Err(error) = capture.check()
        {
            status.error = Some(error.message);
        }
        Ok(status)
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _op = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed FRP"))?;
        let old = self.status()?;
        let active = lock(&self.service)?.has_child();
        let switching = active && old.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new("inUse", "Another FRP version is running"));
        }
        let _file = lock(&self.files)?;
        if !switching
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "FRP selection changed"));
        }
        self.verified_version(bin)?;
        if active
            && !switching
            && old.state == Phase::Running
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(old);
        }
        self.config_path("")?;
        let [out, err] = self.log_names();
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

// The supervisor never inherits the desktop application's ambient environment.
// Forward only FRP variables explicitly referenced by this profile.
fn diagnostics(text: &str, command: &mut Command) -> Result<Filter> {
    const FIELDS: &[&str] = &[
        "token",
        "password",
        "secret",
        "authorization",
        "passwd",
        "privatekey",
    ];
    fn collect(value: &toml::Value, secrets: &mut Vec<String>) {
        match value {
            toml::Value::Table(t) => {
                for (key, value) in t {
                    if FIELDS
                        .iter()
                        .any(|field| key.to_ascii_lowercase().contains(field))
                        && let Some(s) = value.as_str()
                    {
                        secrets.push(s.to_owned());
                    } else {
                        collect(value, secrets);
                    }
                }
            }
            toml::Value::Array(a) => {
                for v in a {
                    collect(v, secrets);
                }
            }
            _ => (),
        }
    }
    let mut secrets = Vec::new();
    if let Ok(value) = text.parse::<toml::Value>() {
        collect(&value, &mut secrets);
    }
    for name in regex::Regex::new(r"\.Envs\.(FRP_[a-zA-Z0-9_]+)\b")
        .map_err(|e| Error::new("config", e))?
        .captures_iter(text)
    {
        if let Ok(value) = std::env::var(&name[1]) {
            command.env(&name[1], &value);
            secrets.push(value);
        }
    }
    Ok(Filter {
        secrets,
        fields: FIELDS,
        omission: b"[FRP diagnostic omitted]\n",
    })
}

#[test]
fn captured_startup_diagnostics_exclude_credentials() -> Result<()> {
    use std::io::Write;
    let temp = tempfile::tempdir()?;
    let dir = temp.path().canonicalize()?;
    let log = dir.join("startup.log");
    let mut command = Command::new("frps");
    let filter = diagnostics(
        "auth.token = 'test-one'\nwebServer.password = 'test-two'\n# {{ .Envs.HOME }}",
        &mut command,
    )?;
    assert_eq!(command.get_envs().count(), 0);
    let (capture, out, mut err) = Capture::open(&dir, &dir.join("out"), &log, filter)?;
    drop(out);
    err.write_all(b"error at bindPort\nfailed test-one\nvalue test-two\npassword=another\n")?;
    drop(err);
    capture.finish()?;
    let text = fs::read_to_string(log)?;
    assert!(text.contains("bindPort") && !text.contains("test-") && !text.contains("another"));
    Ok(())
}

#[test]
fn rejected_log_replacement_reports_failure_without_losing_the_process() -> Result<()> {
    use std::os::unix::fs::symlink;
    let temp = tempfile::tempdir()?;
    let client = FrpModule::<true>::new(temp.path())?;
    let bin = crate::discovery::fixture::<true>(
        &client.owner,
        "0.62.1",
        br#"#!/bin/sh
while [ ! -f emit ]; do /bin/sleep 0.1; done
echo diagnostic
exec /bin/sleep 40
"#,
    )?;
    let mut prefs = client.get_preferences()?;
    prefs.selected = bin.to_string_lossy().into_owned();
    client.save_preferences(prefs)?;
    let running = client.control(ServiceAction::Start, Some(&bin))?;
    let log = client.log_path("frpc.log")?;
    let untouched = temp.path().join("untouched");
    fs::write(&untouched, "preserve")?;
    fs::rename(&log, log.with_extension("old"))?;
    symlink(&untouched, &log)?;
    fs::write(bin.parent().unwrap().join("emit"), "")?;
    let deadline = Instant::now() + Duration::from_secs(4);
    loop {
        let status = client.status()?;
        assert_eq!(status.pid, running.pid);
        assert_eq!(status.state, Phase::Running);
        if let Some(error) = status.error {
            assert!(error.contains("log capture"));
            break;
        }
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(
        client.control(ServiceAction::Stop, None).unwrap_err().code,
        "logWrite"
    );
    assert_eq!(client.status()?.state, Phase::Stopped);
    assert_eq!(fs::read_to_string(untouched)?, "preserve");
    Ok(())
}
