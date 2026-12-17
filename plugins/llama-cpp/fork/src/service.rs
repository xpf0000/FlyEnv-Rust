//! Owned llama-server lifecycle and authenticated observations.
use super::*;
use flyenv_core::{
    files,
    service::{Phase, ServiceStatus},
    service_output::{Capture, Filter},
    web_panel::{owned_connection_at, reserve_listener},
};
use flyenv_module_api::{
    files::{LogChunk, LogCursor},
    service::ServiceAction,
};
use flyenv_platform::{
    command::check_active,
    process::{OwnedProcess, process_arguments},
};
use serde::Serialize;
use serde_json::Value;
use std::{
    io::{BufRead, BufReader, Read, Write},
    process::Command,
    thread,
    time::Instant,
};

const START: Duration = Duration::from_secs(90);
const STOP: Duration = Duration::from_secs(10);

pub(super) struct Running {
    work: tempfile::TempDir,
    output: Capture,
    plan: launch::Prepared,
}

impl Running {
    pub(super) fn uses_model(&self, path: &Path) -> bool {
        self.plan.uses_model_file(path)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LaunchState {
    status: ServiceStatus,
    current: Option<launch::Prepared>,
    last_success: Option<launch::Prepared>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RuntimeObservation {
    #[serde(skip_serializing_if = "Option::is_none")]
    modalities: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    template_caps: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
}

#[derive(Serialize)]
pub(super) struct LogFile {
    name: &'static str,
    kind: String,
    path: PathBuf,
    exists: bool,
}

const LOG_STREAMS: [&str; 2] = ["stdout", "stderr"];

fn reported_modalities(data: &Value) -> Option<Vec<String>> {
    let model = &data["data"][0];
    let value = [
        &data["modalities"],
        &model["modalities"],
        &model["architecture"]["input_modalities"],
    ]
    .into_iter()
    .find(|value| !value.is_null())?;
    if let Some(values) = value.as_array() {
        return values
            .iter()
            .map(|entry| entry.as_str().map(str::to_owned))
            .collect();
    }
    let values = value.as_object()?;
    if !values.values().all(Value::is_boolean) {
        return None;
    }
    Some(
        values
            .iter()
            .filter(|(_, enabled)| enabled.as_bool() == Some(true))
            .map(|(name, _)| {
                if name == "vision" {
                    "image".into()
                } else {
                    name.clone()
                }
            })
            .collect(),
    )
}

fn runtime_observation(mut fetch: impl FnMut(&str) -> Result<Value>) -> RuntimeObservation {
    let mut observation = RuntimeObservation {
        modalities: None,
        template_caps: None,
        reason: Some("Runtime did not report capabilities".into()),
    };
    for endpoint in ["props", "v1/models"] {
        match fetch(endpoint) {
            Ok(data) => {
                observation.modalities = reported_modalities(&data);
                observation.template_caps = data
                    .get("chat_template_caps")
                    .filter(|caps| caps.is_object())
                    .cloned();
                if observation.modalities.is_some() {
                    observation.reason = None;
                    break;
                }
                if observation.template_caps.is_some() {
                    break;
                }
            }
            Err(error) => observation.reason = Some(error.message),
        }
    }
    observation
}

fn get(plan: &launch::Prepared, pid: u32, resource: &str) -> Result<Value> {
    // Verify the actual socket before sending a private key, even when another
    // server has already bound this address or a selected process exits.
    let mut socket = owned_connection_at(pid, plan.peer)?;
    write!(
        socket,
        "GET /{resource} HTTP/1.0\r\nHost: {}\r\nConnection: close\r\n",
        plan.peer
    )?;
    if let Some(key) = &plan.key_file {
        let token = profiles::read_key(key)?;
        write!(socket, "Authorization: Bearer {token}\r\n")?;
    }
    socket.write_all(b"\r\n")?;
    const MAX_RESPONSE: u64 = 1024 * 1024;
    let mut reader = BufReader::new(socket.take(MAX_RESPONSE + 1));
    let mut status = String::new();
    reader.read_line(&mut status)?;
    if !status.starts_with("HTTP/1.") || status.split_whitespace().nth(1) != Some("200") {
        return Err(Error::new(
            "http",
            "llama-server did not confirm a successful response",
        ));
    }
    let mut header = String::new();
    let mut length = None;
    let mut transferred = status.len();
    loop {
        header.clear();
        let count = reader.read_line(&mut header)?;
        transferred += count;
        if count == 0 || transferred > 32 * 1024 {
            return Err(Error::new("http", "Invalid llama-server response headers"));
        }
        if header == "\r\n" {
            break;
        }
        if let Some((name, value)) = header.trim_end().split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = Some(
                    value
                        .trim()
                        .parse::<u64>()
                        .map_err(|e| Error::new("http", e))?,
                );
            }
            if name.eq_ignore_ascii_case("transfer-encoding") {
                return Err(Error::new(
                    "http",
                    "Unsupported llama-server response encoding",
                ));
            }
        }
    }
    let limit = MAX_RESPONSE - transferred as u64;
    let mut data = Vec::new();
    match length {
        Some(n) if n <= limit => {
            reader.take(n).read_to_end(&mut data)?;
            if data.len() as u64 != n {
                return Err(Error::new("http", "Incomplete llama-server response"));
            }
        }
        Some(_) => {
            return Err(Error::new(
                "size",
                "llama-server response exceeds the limit",
            ));
        }
        None => {
            reader.read_to_end(&mut data)?;
        }
    }
    if data.len() as u64 > limit {
        return Err(Error::new(
            "size",
            "llama-server response exceeds the limit",
        ));
    }
    serde_json::from_slice(&data).map_err(|error| Error::new("json", error))
}

impl LlamaModule {
    pub(super) fn stop_owned(&self, target: Option<&Path>) -> Result<ServiceStatus> {
        {
            let mut service = lock(&self.service)?;
            if let Some(target) = target
                && service.observe("llama.cpp")?.bin.as_deref() != Some(target)
            {
                return Err(Error::new(
                    "superseded",
                    "A different runtime owns the service",
                ));
            }
            if !service.retry_graceful_stop()? {
                service.request_stop(|_| -> Result<()> {
                    Err(Error::new(
                        "ownership",
                        "llama.cpp must run as an owned process",
                    ))
                })?;
            }
        }
        let until = Instant::now() + STOP;
        loop {
            let status = self.status()?;
            if status.state != Phase::Stopping {
                return Ok(status);
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "stopping",
                    "Waiting for the owned llama-server to exit",
                ));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }

    pub(super) fn prepared(
        &self,
        bin: &Path,
        service: Option<Value>,
        profile: Option<Value>,
        key: Option<&str>,
    ) -> Result<launch::Prepared> {
        let item = runtime::verify(&self.owner.path, bin)?;
        let settings = self.settings()?;
        let config = service.as_ref().unwrap_or(&settings["service"]);
        let snapshot = self.catalog.refresh(
            config["modelsDirectory"]
                .as_str()
                .filter(|v| !v.is_empty())
                .map(Path::new),
        )?;
        let files = snapshot.models;
        let key = key
            .or_else(|| settings["selectedModelKey"].as_str())
            .ok_or_else(|| Error::new("selection", "Select a model for the service"))?;
        let model = files
            .iter()
            .find(|value| value.key() == key)
            .ok_or_else(|| Error::new("selection", "The selected model is missing"))?;
        let profile = profile.as_ref().unwrap_or(&settings["modelProfiles"][key]);
        if profile.is_null() {
            return Err(Error::new("selection", "Save the selected model profile"));
        }
        let caps = self.probes.capabilities(&self.owner.path, &item)?;
        launch::prepare(item, config, profile, model, &files, caps.as_ref())
    }

    fn launch_owned(&self, plan: launch::Prepared) -> Result<ServiceStatus> {
        let root = &self.owner.path;
        let work = tempfile::Builder::new()
            .prefix("run-")
            .tempdir_in(self.owner.create_subdirectory(Path::new("run"))?)?;
        let receipt = work.path().join("llama-server.pid");
        let out = log_file(root, &plan.runtime.release, "stdout")?;
        let err = log_file(root, &plan.runtime.release, "stderr")?;
        let secrets: Vec<String> = plan
            .key_file
            .as_deref()
            .map(profiles::read_key)
            .transpose()?
            .into_iter()
            .collect();
        let (output, out, err) = Capture::open(
            root,
            &out,
            &err,
            Filter {
                secrets,
                fields: &[
                    "authorization",
                    "api-key",
                    "api_key",
                    "api key",
                    "password",
                    "token",
                    "secret",
                ],
                omission: b"[llama.cpp diagnostic omitted]\n",
            },
        )?;
        let mut cmd = Command::new(&plan.bin);
        cmd.args(&plan.args)
            .current_dir(&plan.cwd)
            .env_clear()
            .env("HOME", root)
            .env("PATH", "/usr/bin:/bin")
            .envs(&plan.environment_sources);
        plan.revalidate(root)?;
        self.check_launch_active()?;
        let socket = reserve_listener(plan.bind, plan.peer, [])?;
        {
            let mut owner = lock(&self.service)?;
            let mut running = lock(&self.running)?;
            drop(socket);
            let child = OwnedProcess::start_group(cmd, out, err, &receipt)?;
            owner.starting(&plan.bin);
            owner.attach(child);
            *running = Some(Running {
                work,
                output,
                plan: plan.clone(),
            });
        }
        let result = self.wait_healthy(&plan, &receipt);
        if let Err(error) = result {
            let stopped = self.stop_owned(None);
            return match stopped {
                Ok(_) => {
                    lock(&self.service)?.failed(error.message.clone());
                    Err(error)
                }
                Err(stop) => Err(Error::new(
                    "partialStop",
                    format!("{}\n{}", error.message, stop.message),
                )),
            };
        }
        let status = result?;
        *lock(&self.last)? = Some(plan);
        Ok(status)
    }

    fn check_launch_active(&self) -> Result<()> {
        check_active()?;
        if (self.withdrawing)() {
            return Err(Error::new(
                "plugin_unavailable",
                "The llama.cpp plugin is being withdrawn",
            ));
        }
        Ok(())
    }

    fn wait_healthy(&self, plan: &launch::Prepared, receipt: &Path) -> Result<ServiceStatus> {
        let until = Instant::now() + START;
        while Instant::now() < until {
            self.check_launch_active()?;
            let status = self.status()?;
            if status.state != Phase::Starting {
                return Err(Error::new(
                    "llamaStart",
                    status
                        .error
                        .unwrap_or_else(|| "llama-server exited before loading".into()),
                ));
            }
            let pid =
                files::checked_private_file(receipt, receipt.parent().unwrap_or(&self.owner.path))
                    .and_then(|file| files::import_config(&file))
                    .ok()
                    .and_then(|raw| raw.trim().parse::<u32>().ok());
            if let Some(pid) = pid
                .filter(|&pid| lock(&self.service).is_ok_and(|owner| owner.owns_group_member(pid)))
                && process_arguments(pid).is_ok_and(|(bin, _)| bin == plan.bin.as_os_str())
                && get(plan, pid, "health").is_ok()
            {
                let mut owner = lock(&self.service)?;
                if owner.owns_group_member(pid) {
                    owner.ready(pid);
                    return Ok(owner.observe("llama.cpp")?);
                }
            }
            thread::sleep(Duration::from_millis(150));
        }
        Err(Error::new(
            "llamaStart",
            "llama-server did not become healthy",
        ))
    }

    pub(super) fn apply(&self, plan: launch::Prepared) -> Result<ServiceStatus> {
        if self.runtime_installing()? {
            return Err(Error::new("busy", "A llama.cpp runtime is being installed"));
        }
        self.check_launch_active()?;
        plan.revalidate(&self.owner.path)?;
        let current = self.status()?;
        let old = lock(&self.running)?.as_ref().map(|item| item.plan.clone());
        // Check for an external listener before stopping the healthy server.
        // Only the existing owned instance can justify a conflicting bind.
        let owned = current
            .pid
            .zip(old.as_ref())
            .map(|(pid, previous)| (pid, previous.bind, previous.peer));
        let reservation = reserve_listener(plan.bind, plan.peer, owned).map_err(|error| {
            if error.kind() == std::io::ErrorKind::AddrInUse {
                Error::new("portInUse", format!("{} is already in use", plan.bind))
            } else {
                error.into()
            }
        })?;
        if lock(&self.service)?.has_child() {
            self.stop_owned(None)?;
        }
        drop(reservation);
        match self.launch_owned(plan) {
            Ok(status) => Ok(status),
            Err(error) => {
                let Some(old) = old else { return Err(error) };
                if lock(&self.service)?.has_child() || self.check_launch_active().is_err() {
                    return Err(error);
                }
                match self.launch_owned(old) {
                    Ok(_) => Err(Error::new("restored", error.message)),
                    Err(restore) => Err(Error::new(
                        "restoreFailed",
                        format!("{}\n{}", error.message, restore.message),
                    )),
                }
            }
        }
    }

    fn refresh_owner(
        owner: &mut OwnedService,
        running: &mut Option<Running>,
    ) -> Result<ServiceStatus> {
        let mut status = owner.observe("llama.cpp")?;
        if !owner.has_child()
            && let Some(old) = running.take()
        {
            let Running { work, output, .. } = old;
            let result = output
                .finish()
                .and_then(|()| work.close().map_err(Error::from));
            if let Err(error) = result {
                owner.failed(error.message);
                status = owner.observe("llama.cpp")?;
            }
        }
        Ok(status)
    }

    fn current_launch(&self) -> Result<(ServiceStatus, Option<launch::Prepared>)> {
        let mut owner = lock(&self.service)?;
        let mut running = lock(&self.running)?;
        let status = Self::refresh_owner(&mut owner, &mut running)?;
        Ok((status, running.as_ref().map(|run| run.plan.clone())))
    }

    pub(super) fn launch_state(&self) -> Result<LaunchState> {
        let (status, current) = self.current_launch()?;
        Ok(LaunchState {
            status,
            current,
            last_success: lock(&self.last)?.clone(),
        })
    }

    pub(super) fn observe_endpoint(
        &self,
        expected_generation: Option<u64>,
    ) -> Result<RuntimeObservation> {
        let (status, current) = self.current_launch()?;
        if expected_generation.is_some_and(|expected| expected != status.generation) {
            return Err(Error::new("superseded", "The observed runtime changed"));
        }
        let Some(plan) = current.filter(|_| status.state == Phase::Running) else {
            return Ok(RuntimeObservation {
                modalities: None,
                template_caps: None,
                reason: Some("llama.cpp is not running".into()),
            });
        };
        let pid = status
            .pid
            .ok_or_else(|| Error::new("ownership", "Missing llama.cpp process identity"))?;
        let observation = runtime_observation(|endpoint| get(&plan, pid, endpoint));
        let latest = self.status()?;
        if latest.generation != status.generation
            || latest.state != Phase::Running
            || latest.pid != Some(pid)
        {
            return Err(Error::new("superseded", "The observed runtime changed"));
        }
        Ok(observation)
    }

    pub(super) fn list_log_files(&self, bin: &Path) -> Result<Vec<LogFile>> {
        let root = &self.owner.path;
        let item = runtime::verify(root, bin)?;
        LOG_STREAMS
            .into_iter()
            .map(|name| {
                let path = log_file(root, &item.release, name)?;
                let exists = files::checked_private_file(&path, root).is_ok();
                Ok(LogFile {
                    name,
                    kind: format!("{}:{name}", item.release),
                    path,
                    exists,
                })
            })
            .collect()
    }

    fn log_target(&self, kind: &str) -> Result<PathBuf> {
        if let Some((release, stream)) = kind.split_once(':') {
            // Validate the release before using it as part of a managed filename.
            runtime::target(&self.owner.path, release)?;
            return log_file(&self.owner.path, release, stream);
        }
        let path = self
            .status()?
            .bin
            .or_else(|| {
                self.get_preferences()
                    .ok()
                    .filter(|prefs| !prefs.selected.is_empty())
                    .map(|prefs| prefs.selected.into())
            })
            .ok_or_else(|| Error::new("selection", "Select a llama.cpp runtime"))?;
        let item = runtime::verify(&self.owner.path, &path)?;
        log_file(&self.owner.path, &item.release, kind)
    }
}

fn log_file(root: &Path, release: &str, kind: &str) -> Result<PathBuf> {
    let kind = match kind {
        "stdout" => "start-out",
        "stderr" => "start-error",
        _ => return Err(Error::new("argument", "Select a llama.cpp output log")),
    };
    Ok(root.join(format!("llama-cpp-{release}-{kind}.log")))
}

impl ServiceProvider for LlamaModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let mut running = lock(&self.running)?;
        Self::refresh_owner(&mut owner, &mut running)
    }

    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _guard = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop_owned(bin);
        }
        let status = self.status()?;
        if action == ServiceAction::StartVersion && status.state == Phase::Running {
            if status.bin.as_deref() == bin {
                return Ok(status);
            }
            return Err(Error::new(
                "serviceInUse",
                "Another llama.cpp runtime owns the service",
            ));
        }
        let selected = self.get_preferences()?.selected;
        let bin = bin.unwrap_or(Path::new(&selected));
        if action == ServiceAction::Start
            && status.state == Phase::Running
            && status.bin.as_deref() == Some(bin)
        {
            return Ok(status);
        }
        let plan = self.prepared(bin, None, None, None)?;
        self.apply(plan)
    }
}

impl LogProvider for LlamaModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        files::read_log(&self.log_target(kind)?, &self.owner.path, kind, cursor)
    }

    fn clear(&self, _kind: &str) -> Result<LogChunk> {
        Err(Error::new(
            "conflict",
            "Read and confirm the log before clearing",
        ))
    }

    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        files::clear_module_log(&self.log_target(kind)?, &self.owner.path, kind, Some(id))
    }
}

#[cfg(test)]
pub(crate) mod tests;
