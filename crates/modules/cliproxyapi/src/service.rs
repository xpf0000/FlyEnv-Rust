use super::{CliProxyApiModule, discovery::Installed};
use flyenv_core::{files, service::OwnedService};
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
    env_revision: String,
    env: std::collections::BTreeMap<std::ffi::OsString, std::ffi::OsString>,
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
        (path == self.plan.bin.as_os_str()
            && args.len() == 3
            && args[1] == "-config"
            && args[2] == self.plan.config.as_os_str())
        .then_some(pid)
    }
}

fn api_port(config: &str) -> Result<u16> {
    use serde_yaml_ng::Value;
    let invalid = || Error::new("config", "Invalid CLIProxyAPI configuration or port");
    let doc: Value = serde_yaml_ng::from_str(config).map_err(|_| invalid())?;
    match doc.get("port") {
        None | Some(Value::Null) => Ok(8317),
        Some(value) => value
            .as_u64()
            .and_then(|n| u16::try_from(n).ok())
            .or_else(|| value.as_str()?.parse().ok())
            .filter(|n| *n != 0)
            .ok_or_else(invalid),
    }
}

fn assignments(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.lines()
        .map(str::trim)
        .filter(|s| !s.starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .filter(|(key, _)| !key.is_empty())
}

impl CliProxyApiModule {
    fn plan(&self, bin: &Path) -> Result<Plan> {
        let install = self.verified_installation(bin)?;
        let config = self.document("config")?;
        let env_file = self.document("env")?;
        let mut env = flyenv_platform::macos_login::read(std::env::vars_os().collect())?.0;
        for (key, value) in assignments(&env_file.text) {
            if key.contains(char::from(0)) || value.contains(char::from(0)) {
                return Err(Error::new("config", "Invalid CLIProxyAPI environment"));
            }
            env.insert(key.into(), value.into());
        }
        Ok(Plan {
            bin: bin.into(),
            install,
            config: config.path,
            revision: config.revision,
            env_revision: env_file.revision,
            env,
        })
    }

    fn validate_plan(&self, plan: &Plan) -> Result<()> {
        if self.document("config")?.revision != plan.revision
            || self.document("env")?.revision != plan.env_revision
            || self.verified_installation(&plan.bin)? != plan.install
        {
            return Err(Error::new(
                "superseded",
                "CLIProxyAPI configuration or installation changed",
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
            .prefix("cliproxyapi-")
            .tempdir_in(base)?;
        let (out, err) = self.open_logs(&plan.install.version)?;
        let diagnostics = err.try_clone()?;
        let start = diagnostics.metadata()?.len();
        let mut command = Command::new(&plan.bin);
        command
            .env_clear()
            .envs(&plan.env)
            .current_dir(plan.bin.parent().ok_or_else(|| {
                Error::new("path", "CLIProxyAPI executable has no parent directory")
            })?)
            .arg("-config")
            .arg(&plan.config);
        let receipt = work.path().join("launched.pid");
        {
            let mut owned = lock(&self.service)?;
            owned.require_intent(*action)?;
            let child = OwnedProcess::start_group(command, out, err, &receipt)?;
            owned.starting(&plan.bin);
            if let ServiceAction::RestartSaved { generation } = action {
                *generation = owned.observe("CLIProxyAPI")?.generation;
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
                    status.error.unwrap_or_else(|| {
                        "CLIProxyAPI exited during startup. See Error Log.".into()
                    }),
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
                && started.elapsed() >= Duration::from_millis(500)
            {
                let mut owner = lock(&self.service)?;
                owner.require_intent(action)?;
                if owner.owns_group_member(pid)
                    && owner.observe("CLIProxyAPI")?.state == Phase::Starting
                {
                    owner.ready(pid);
                    return Ok(owner.observe("CLIProxyAPI")?);
                }
            }
            if Instant::now() >= deadline {
                return Err(Error::new(
                    "ready",
                    "CLIProxyAPI did not confirm its process identity. See Error Log.",
                ));
            }
            thread::sleep(Duration::from_millis(70));
        }
    }

    pub(super) fn stop_service(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            let status = owner.observe("CLIProxyAPI")?;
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
                        Err(Error::new(
                            "ownership",
                            "CLIProxyAPI process is no longer owned",
                        ))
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
                return Err(Error::new("stopping", "Waiting for CLIProxyAPI to exit"));
            }
            thread::sleep(Duration::from_millis(45));
        }
    }

    fn dashboard_port(&self) -> Result<u16> {
        let root = &self.owner.path;
        let file = root.join("config.yaml");
        if !file.try_exists()? && !file.is_symlink() {
            return Ok(8317);
        }
        let path = files::checked_private_file(&file, root)?;
        api_port(&files::read_config(&path, root)?.text)
    }

    pub(super) fn web_url(&self) -> Result<Option<String>> {
        let _operation = self
            .operation
            .try_lock()
            .map_err(|_| Error::new("busy", "CLIProxyAPI service operation in progress"))?;
        let status = self.status()?;
        let Some(pid) = status
            .pid
            .filter(|_| status.state == Phase::Running && status.error.is_none())
        else {
            return Ok(None);
        };
        let _files = lock(&self.files)?;
        let port = self.dashboard_port()?;
        if !lock(&self.service)?.owns_group_member(pid) {
            return Ok(None);
        }
        Ok(Some(format!("http://127.0.0.1:{port}/management.html")))
    }
}

impl ServiceProvider for CliProxyApiModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let mut status = owner.observe("CLIProxyAPI")?;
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
                    "The running CLIProxyAPI executable has changed. Stop it before starting again."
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
        let bin = bin.ok_or_else(|| Error::new("selection", "Select an installed CliProxyApi"))?;
        let before = self.status()?;
        let active = lock(&self.service)?.has_child();
        if active && (before.state != Phase::Running || before.error.is_some()) {
            return Err(Error::new(
                "inUse",
                "Stop the previous CLIProxyAPI instance before starting again",
            ));
        }
        let switching = active && before.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new(
                "inUse",
                "A different CLIProxyAPI version is running",
            ));
        }
        if !switching
            && !(active && action == ServiceAction::Restart)
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "CLIProxyAPI selection changed"));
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
    fn dashboard_and_environment_follow_original_parsing() -> Result<()> {
        assert_eq!(api_port("tls: {port: 80}")?, 8317);
        assert_eq!(api_port("port: '18317'")?, 18317);
        for invalid in ["port: 0", "port: 65536", "port: '80/example'", "port: ["] {
            assert!(api_port(invalid).is_err());
        }
        assert_eq!(
            assignments(" #skip=1\n=value\n EMPTY=  \n K = a=b\nQ='lit'\nK=2").collect::<Vec<_>>(),
            [("EMPTY", ""), ("K ", " a=b"), ("Q", "'lit'"), ("K", "2")]
        );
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
