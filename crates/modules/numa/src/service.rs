use super::{NumaModule, discovery::Installed, releases::NumaRelease};
use flyenv_core::{download::managed_zip::Publisher, files, service::OwnedService};
use flyenv_module_api::{
    module::ServiceProvider,
    preferences::VersionPreferencesProvider,
    service::{Phase, ServiceAction, ServiceStatus},
};
use flyenv_platform::command::check_active;
#[cfg(target_os = "macos")]
use flyenv_platform::process::{OwnedProcess, process_arguments};
#[cfg(target_os = "linux")]
mod linux;
use flyenv_shared::{Error, Result, lock};
use std::{
    fs,
    os::unix::fs::FileExt,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

struct Plan {
    bin: PathBuf,
    install: Installed,
    config: PathBuf,
    revision: String,
    #[cfg(target_os = "linux")]
    ports: Vec<u16>,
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
        #[cfg(target_os = "linux")]
        return owner
            .supervised_command_matches(pid)
            .unwrap_or_else(|| linux::matches_command(pid, &self.plan.bin, &self.plan.config))
            .then_some(pid);
        #[cfg(target_os = "macos")]
        {
            let (path, args) = process_arguments(pid).ok()?;
            (path == self.plan.bin.as_os_str()
                && args.len() == 2
                && args[1] == self.plan.config.as_os_str())
            .then_some(pid)
        }
    }
}

fn api_port(config: &str) -> Result<u16> {
    let doc = config
        .parse::<toml_edit::DocumentMut>()
        .map_err(|e| Error::new("config", e.to_string()))?;
    let Some(port) = doc.get("server").and_then(|server| server.get("api_port")) else {
        return Ok(5380);
    };
    port.as_integer()
        .and_then(|n| u16::try_from(n).ok())
        .filter(|n| *n != 0)
        .ok_or_else(|| Error::new("config", "Invalid Numa server.api_port"))
}

impl NumaModule {
    fn plan(&self, bin: &Path) -> Result<Plan> {
        let install = self.verified_installation(bin)?;
        let config = self.config_document()?;
        let packages = self.owner.path.join(NumaRelease::DIRECTORY);
        let doc = config
            .text
            .parse::<toml_edit::DocumentMut>()
            .map_err(|e| Error::new("config", e))?;
        if let Some(data) = doc
            .get("server")
            .and_then(|v| v.get("data_dir"))
            .and_then(|v| v.as_str())
        {
            let parent = bin
                .parent()
                .ok_or_else(|| Error::new("path", "Invalid Numa executable"))?;
            let path = parent.join(data);
            if path == self.owner.path.join("data") {
                self.owner.create_subdirectory(Path::new("data"))?;
            } else if path.starts_with(&packages)
                || path
                    .ancestors()
                    .any(|p| p.canonicalize().is_ok_and(|p| p.starts_with(&packages)))
            {
                return Err(Error::new(
                    "ownership",
                    "Store Numa data outside the installation directory",
                ));
            }
        }
        Ok(Plan {
            bin: bin.into(),
            install,
            config: config.path,
            revision: config.revision,
            #[cfg(target_os = "linux")]
            ports: linux::ports(&doc),
        })
    }

    fn validate_plan(&self, plan: &Plan) -> Result<()> {
        if self.config_document()?.revision != plan.revision
            || self.verified_installation(&plan.bin)? != plan.install
        {
            return Err(Error::new(
                "superseded",
                "Numa configuration or installation changed",
            ));
        }
        Ok(())
    }
    fn launch(&self, plan: Arc<Plan>, action: &mut ServiceAction) -> Result<ServiceStatus> {
        check_active()?;
        lock(&self.service)?.require_intent(*action)?;
        self.validate_plan(&plan)?;
        let base = self.owner.create_subdirectory(Path::new("runtime"))?;
        let work = tempfile::Builder::new().prefix("numa-").tempdir_in(base)?;
        let (out, err) = self.open_logs(&plan.install.version)?;
        let diagnostics = err.try_clone()?;
        let start = diagnostics.metadata()?.len();
        let mut command = Command::new(&plan.bin);
        command
            .envs(std::env::vars_os())
            .current_dir(
                plan.bin
                    .parent()
                    .ok_or_else(|| Error::new("path", "Numa executable has no parent directory"))?,
            )
            .arg(&plan.config);
        let receipt = work.path().join("launched.pid");
        {
            let mut owned = lock(&self.service)?;
            owned.require_intent(*action)?;
            #[cfg(target_os = "macos")]
            let child = OwnedProcess::start_group(command, out, err, &receipt)?;
            #[cfg(target_os = "linux")]
            let child = flyenv_platform::helper::low_port::start(
                flyenv_platform::helper::low_port::Engine::Numa,
                plan.ports.iter().copied(),
                &command,
                &out,
                &err,
                &receipt,
            )?;
            owned.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = action {
                *generation = owned.observe("Numa")?.generation;
            }
            owned.attach(child);
            *lock(&self.runtime)? = Some(Runtime {
                plan: plan.clone(),
                directory: work,
            });
        }

        match self.wait_ready(*action) {
            Ok(status) => Ok(status),
            Err(error) => {
                let stop = self.stop_service(ServiceAction::Stop);
                let error = startup_diagnostic(error, &diagnostics, start);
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

    fn wait_ready(&self, action: ServiceAction) -> Result<ServiceStatus> {
        #[cfg(target_os = "macos")]
        let started = Instant::now();
        #[cfg(target_os = "linux")]
        let mut remaining = 10;
        loop {
            let status = self.status()?;
            if status.state != Phase::Starting {
                return Err(Error::new(
                    "start",
                    status
                        .error
                        .unwrap_or_else(|| "Numa exited during startup. See Error Log.".into()),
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
            // Linux already observed the local 500 ms window (or launched
            // directly via the helper). Check the actual member immediately.
            #[cfg(target_os = "macos")]
            let pid = pid.filter(|_| started.elapsed() >= Duration::from_millis(500));
            if let Some(pid) = pid {
                let mut owner = lock(&self.service)?;
                owner.require_intent(action)?;
                if owner.owns_group_member(pid) && owner.observe("Numa")?.state == Phase::Starting {
                    owner.ready(pid);
                    return Ok(owner.observe("Numa")?);
                }
            }
            #[cfg(target_os = "linux")]
            {
                thread::sleep(Duration::from_millis(500));
                remaining -= 1;
                if remaining > 0 {
                    continue;
                }
            }
            #[cfg(target_os = "macos")]
            if started.elapsed() < Duration::from_secs(10) {
                thread::sleep(Duration::from_millis(70));
                continue;
            }
            return Err(Error::new(
                "ready",
                "Numa did not confirm its process identity. See Error Log.",
            ));
        }
    }

    pub(super) fn stop_service(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            let status = owner.observe("Numa")?;
            if status.state != Phase::Stopping
                || status.pid.is_some_and(|pid| owner.owns_group_member(pid))
            {
                let runtime = lock(&self.runtime)?;
                let pid = status.pid.or_else(|| runtime.as_ref()?.pid(&owner));
                if let Some(pid) = pid
                    && status.state != Phase::Stopping
                {
                    owner.ready(pid);
                }
                let signal = if status.state == Phase::Stopping && action == ServiceAction::Stop {
                    owner.retry_graceful_stop()
                } else {
                    owner.begin_graceful_stop()
                };
                let signaled = match signal {
                    Ok(value) => value,
                    Err(error) if pid.is_some_and(|pid| owner.owns_group_member(pid)) => {
                        return Err(error.into());
                    }
                    Err(_) => false,
                };
                if !signaled {
                    owner.request_stop(|_| {
                        Err(Error::new("ownership", "Numa process is no longer owned"))
                    })?;
                }
            }
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= deadline {
                return Err(Error::new("stopping", "Waiting for Numa to exit"));
            }
            thread::sleep(Duration::from_millis(45));
        }
    }

    pub(super) fn web_url(&self) -> Result<Option<String>> {
        let _operation = self
            .operation
            .try_lock()
            .map_err(|_| Error::new("busy", "Numa service operation in progress"))?;
        let status = self.status()?;
        let Some(pid) = status
            .pid
            .filter(|_| status.state == Phase::Running && status.error.is_none())
        else {
            return Ok(None);
        };
        let _files = lock(&self.files)?;
        let port = api_port(&self.config_document()?.text)?;
        if !lock(&self.service)?.owns_group_member(pid) {
            return Ok(None);
        }
        Ok(Some(format!("http://127.0.0.1:{port}")))
    }
}

impl ServiceProvider for NumaModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let mut status = owner.observe("Numa")?;
        if !owner.has_child() {
            lock(&self.runtime)?.take();
        } else if status.state == Phase::Running
            && let Some(runtime) = lock(&self.runtime)?.as_ref()
        {
            let plan = &runtime.plan;
            if plan.bin.canonicalize().ok().as_ref() != Some(&plan.bin)
                || flyenv_platform::version_cache::Fingerprint::read(&plan.bin)
                    .ok()
                    .as_ref()
                    != Some(&plan.install.fingerprint)
            {
                status.error = Some(
                    "The running Numa executable has changed. Stop it before starting again."
                        .into(),
                );
            }
        }
        Ok(status)
    }

    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _op = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop_service(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed Numa"))?;
        let before = self.status()?;
        let active = lock(&self.service)?.has_child();
        if active && (before.state != Phase::Running || before.error.is_some()) {
            return Err(Error::new(
                "inUse",
                "Stop the previous Numa instance before starting again",
            ));
        }
        let switching = active && before.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new("inUse", "A different Numa version is running"));
        }
        if !switching
            && !(active && action == ServiceAction::Restart)
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "Numa selection changed"));
        }
        if active
            && !switching
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(before);
        }
        let _files = lock(&self.files)?;
        let plan = self.plan(bin)?;
        self.open_logs(&plan.install.version)?;
        check_active()?;
        if active {
            self.validate_plan(&plan)?;
            self.stop_service(action)?;
        }
        let mut intent = action;
        let result = self.launch(Arc::new(plan), &mut intent);
        if let Err(error) = &result
            && !matches!(error.code, "superseded" | "closing")
        {
            let mut owner = lock(&self.service)?;
            if !owner.has_child() {
                owner.failed(error.message.clone());
            }
        }
        result
    }
}

fn startup_diagnostic(mut error: Error, stderr: &fs::File, start: u64) -> Error {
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
    let text = String::from_utf8_lossy(detail);
    if !text.trim().is_empty() {
        error.message.push('\n');
        error.message.push_str(text.trim());
    }
    error
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn reads_only_the_active_server_port() -> Result<()> {
        assert_eq!(api_port("# api_port=90\n[proxy]\napi_port=91")?, 5380);
        assert_eq!(api_port("[server]\napi_port=44129 # custom")?, 44129);
        for port in ["0", "65536", "-5", "\"1234\""] {
            assert!(api_port(&format!("[server]\napi_port={port}")).is_err());
        }
        Ok(())
    }

    #[test]
    fn early_failure_includes_only_current_stderr() -> Result<()> {
        let mut file = tempfile::tempfile()?;
        writeln!(file, "先前错误")?;
        let start = file.metadata()?.len();
        writeln!(file, "端口占用")?;
        let diagnostic = startup_diagnostic(Error::new("start", "failed"), &file, start);
        assert_eq!(diagnostic.message, "failed\n端口占用");
        Ok(())
    }
}
