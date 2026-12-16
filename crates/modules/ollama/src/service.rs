use super::{OllamaModule, discovery::Installed, releases::OllamaRelease};
use flyenv_core::{download::managed_zip::Publisher, files, service::OwnedService};
use flyenv_module_api::{
    module::ServiceProvider,
    preferences::VersionPreferencesProvider,
    service::{Phase, ServiceAction, ServiceStatus},
};
use flyenv_platform::{
    command::check_active,
    process::{OwnedProcess, process_arguments},
};
use flyenv_shared::{Error, Result, lock};
use std::{
    collections::BTreeMap,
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
    environment: BTreeMap<String, String>,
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
        let (path, args) = process_arguments(pid).ok()?;
        (path == self.plan.bin.as_os_str() && args.len() == 2 && args[1] == "serve").then_some(pid)
    }
}

fn overrides(config: &str) -> Result<BTreeMap<String, String>> {
    let mut map = BTreeMap::new();
    for line in config
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("OLLAMA_"))
    {
        if line.contains('\0') {
            return Err(Error::new("config", "NUL in Ollama environment"));
        }
        let (key, value) = line.split_once('=').unwrap_or((line, ""));
        map.insert(key.to_owned(), value.to_owned());
    }
    Ok(map)
}

impl OllamaModule {
    fn model_environment(&self) -> Result<BTreeMap<String, String>> {
        let mut environment = std::env::vars_os()
            .filter_map(|(key, value)| {
                let key = key.into_string().ok()?;
                if !key.starts_with("OLLAMA_") {
                    return None;
                }
                Some((key, value.into_string().ok()?))
            })
            .collect::<BTreeMap<_, _>>();
        environment.extend(overrides(&self.config_document()?.text)?);
        Ok(environment)
    }

    /// Call with operation held while opening a model command. A saved but
    /// unlaunched HOST change must not redirect a live model operation.
    pub(super) fn model_target(
        &self,
        running: bool,
    ) -> Result<(PathBuf, BTreeMap<String, String>)> {
        let status = self.status()?;
        let selected = if running {
            None
        } else {
            let bin = PathBuf::from(self.get_preferences()?.selected);
            self.verified_installation(&bin)?;
            Some(bin)
        };
        if status.state == Phase::Running && (running || status.bin == selected) {
            let owner = lock(&self.service)?;
            let runtime = lock(&self.runtime)?;
            let current = runtime
                .as_ref()
                .ok_or_else(|| Error::new("ownership", "Missing Ollama process"))?;
            let plan = &current.plan;
            if status.pid.is_none()
                || current.pid(&owner) != status.pid
                || self.verified_installation(&plan.bin)? != plan.install
            {
                return Err(Error::new("ownership", "Ollama runtime changed"));
            }
            return Ok((plan.bin.clone(), plan.environment.clone()));
        }
        let bin = selected.ok_or_else(|| Error::new("service", "Start Ollama first"))?;
        let _files = lock(&self.files)?;
        Ok((bin, self.model_environment()?))
    }

    fn plan(&self, bin: &Path) -> Result<Plan> {
        self.check_bundle(bin)?;
        let install = self.verified_installation(bin)?;
        let environment = self.model_environment()?;
        let packages = self.owner.path.join(OllamaRelease::DIRECTORY);
        if let Some(data) = environment
            .get("OLLAMA_MODELS")
            .filter(|value| !value.is_empty())
        {
            let parent = bin
                .parent()
                .ok_or_else(|| Error::new("path", "Invalid Ollama executable"))?;
            let path = parent.join(data);
            if path.starts_with(&packages)
                || path
                    .ancestors()
                    .any(|p| p.canonicalize().is_ok_and(|p| p.starts_with(&packages)))
            {
                return Err(Error::new(
                    "ownership",
                    "Store models outside the Ollama installation directory",
                ));
            }
        }
        Ok(Plan {
            bin: bin.into(),
            install,
            environment,
        })
    }

    fn validate_plan(&self, plan: &Plan) -> Result<()> {
        self.check_bundle(&plan.bin)?;
        if self.model_environment()? != plan.environment
            || self.verified_installation(&plan.bin)? != plan.install
        {
            return Err(Error::new(
                "superseded",
                "Ollama configuration or installation changed",
            ));
        }
        Ok(())
    }
    fn launch(&self, plan: Arc<Plan>, action: &mut ServiceAction) -> Result<ServiceStatus> {
        check_active()?;
        lock(&self.service)?.require_intent(*action)?;
        self.validate_plan(&plan)?;
        let base = self.owner.create_subdirectory(Path::new("runtime"))?;
        let work = tempfile::Builder::new()
            .prefix("ollama-")
            .tempdir_in(base)?;
        let (out, err) = self.open_logs(&plan.install.version)?;
        let diagnostics = err.try_clone()?;
        let start = diagnostics.metadata()?.len();
        let mut command = Command::new(&plan.bin);
        command
            .envs(std::env::vars_os())
            .current_dir(
                plan.bin.parent().ok_or_else(|| {
                    Error::new("path", "Ollama executable has no parent directory")
                })?,
            )
            .envs(&plan.environment)
            .arg("serve");
        let receipt = work.path().join("launched.pid");
        {
            let mut owned = lock(&self.service)?;
            owned.require_intent(*action)?;
            let child = OwnedProcess::start_group(command, out, err, &receipt)?;
            owned.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = action {
                *generation = owned.observe("Ollama")?.generation;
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
        let started = Instant::now();
        let deadline = started + Duration::from_secs(10);
        loop {
            let status = self.status()?;
            if status.state != Phase::Starting {
                return Err(Error::new(
                    "start",
                    status
                        .error
                        .unwrap_or_else(|| "Ollama exited during startup. See Error Log.".into()),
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
            if let Some(pid) = pid
                && started.elapsed() >= Duration::from_millis(2000)
            {
                let mut owner = lock(&self.service)?;
                owner.require_intent(action)?;
                if owner.owns_group_member(pid) && owner.observe("Ollama")?.state == Phase::Starting
                {
                    owner.ready(pid);
                    return Ok(owner.observe("Ollama")?);
                }
            }
            if Instant::now() >= deadline {
                return Err(Error::new(
                    "ready",
                    "Ollama did not confirm its process identity. See Error Log.",
                ));
            }
            thread::sleep(Duration::from_millis(70));
        }
    }

    pub(super) fn stop_service(&self, action: ServiceAction) -> Result<ServiceStatus> {
        self.require_models_idle(None)?;
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            let status = owner.observe("Ollama")?;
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
                    owner.retry_interrupt_stop()
                } else {
                    owner.begin_interrupt_stop()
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
                        Err(Error::new("ownership", "Ollama process is no longer owned"))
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
                return Err(Error::new("stopping", "Waiting for Ollama to exit"));
            }
            thread::sleep(Duration::from_millis(45));
        }
    }
}

impl ServiceProvider for OllamaModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let mut status = owner.observe("Ollama")?;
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
                    "The running Ollama executable has changed. Stop it before starting again."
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
        self.require_models_idle(None)?;
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed Ollama"))?;
        let before = self.status()?;
        let active = lock(&self.service)?.has_child();
        if active && (before.state != Phase::Running || before.error.is_some()) {
            return Err(Error::new(
                "inUse",
                "Stop the previous Ollama instance before starting again",
            ));
        }
        let switching = active && before.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new("inUse", "A different Ollama version is running"));
        }
        if !switching
            && !(active && action == ServiceAction::Restart)
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "Ollama selection changed"));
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
    fn only_overrides_ollama_keys_without_shell_evaluation() -> Result<()> {
        let env = overrides(
            " #OLLAMA_HOST=x\nPATH=bad\nOLLAMA_HOST=first\n OLLAMA_HOST=last \r\nOLLAMA_ORIGINS=a=b=c\nOLLAMA_DEBUG=$(date)\nOLLAMA_MODELS=",
        )?;
        assert_eq!(env.len(), 4);
        assert_eq!(env["OLLAMA_HOST"], "last");
        assert_eq!(env["OLLAMA_ORIGINS"], "a=b=c");
        assert_eq!(env["OLLAMA_DEBUG"], "$(date)");
        assert_eq!(env["OLLAMA_MODELS"], "");
        assert!(overrides("OLLAMA_HOST=bad\0").is_err());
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
