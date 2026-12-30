//! Retain the wrapper and actual JVM under the existing process supervisor.
use super::*;
use discovery::Install;
use flyenv_core::service_output::{Capture, Filter};
use flyenv_module_api::service::{Phase, ServiceAction, ServiceStatus};
use flyenv_platform::process::{OwnedProcess, process_arguments};
use std::{
    thread,
    time::{Duration, Instant},
};

pub(super) struct Runtime {
    _work: tempfile::TempDir,
    _jvm_scratch: Option<tempfile::TempDir>,
    output: Capture,
}

impl OpenSearchModule {
    fn stop_engine(&self, action: ServiceAction) -> Result<ServiceStatus> {
        {
            let mut owner = lock(&self.service)?;
            owner.check_before_stop(action)?;
            if !owner.retry_graceful_stop()? {
                owner.request_stop(|_| {
                    Err(Error::new("platform", "OpenSearch requires supervision"))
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
                return Err(lock(&self.service)?.stop_timeout("Waiting for OpenSearch JVM to exit"));
            }
            thread::sleep(Duration::from_millis(40));
        }
    }
    pub(super) fn stop(&self, action: ServiceAction) -> Result<ServiceStatus> {
        lock(&self.service)?.check_before_stop(action)?;
        let (engine, panel) = thread::scope(|scope| {
            let panel = scope.spawn(|| self.panel.stop());
            (
                self.stop_engine(action),
                panel.join().unwrap_or_else(|_| {
                    Err(Error::new("dashboards", "Dashboards cleanup interrupted"))
                }),
            )
        });
        match (engine, panel) {
            (Ok(status), Ok(())) => Ok(status),
            (Err(err), Ok(())) => Err(err),
            (Ok(_), Err(panel)) => Err(Error::new(
                "partialStop",
                format!("OpenSearch stopped. Dashboards: {}", panel.message),
            )),
            (Err(err), Err(panel)) => Err(Error::new(
                "partialStop",
                format!("OpenSearch: {}. Dashboards: {}", err.message, panel.message),
            )),
        }
    }

    fn launch(&self, install: &Install, mut action: ServiceAction) -> Result<ServiceStatus> {
        let root = &self.owner.path;
        let work = tempfile::Builder::new()
            .prefix("run-")
            .tempdir_in(self.owner.create_subdirectory(Path::new("runtime"))?)?;
        let pid_file = work.path().join("opensearch.pid");
        let receipt = work.path().join("launcher.pid");
        let stdout = root.join(format!("opensearch-{}-start-out.log", install.version));
        let stderr = root.join(format!("opensearch-{}-start-error.log", install.version));
        let mut logs = [
            stdout.clone(),
            stderr.clone(),
            install.log_files()?[0].1.clone(),
        ]
        .into_iter()
        .map(startup::Cursor::new)
        .collect::<Result<Vec<_>>>()?;
        let (output, out, err) = Capture::open(
            root,
            &stdout,
            &stderr,
            Filter {
                fields: &[
                    "password",
                    "private key",
                    "secret",
                    "authorization",
                    "credential",
                    "token",
                ],
                secrets: vec![],
                omission: b"[OpenSearch diagnostic omitted]\n",
            },
        )?;
        let (mut cmd, scratch) = install.command(work.path(), &install.config)?;
        cmd.arg("-p").arg(&pid_file);
        install.verify()?;
        {
            let mut owner = lock(&self.service)?;
            owner.require_intent(action)?;
            self.admitted()?;
            let child = OwnedProcess::start_group(cmd, out, err, &receipt)?;
            owner.starting(&install.bin);
            owner.attach(child);
            *lock(&self.runtime)? = Some(Runtime {
                _work: work,
                _jvm_scratch: scratch,
                output,
            });
            if let ServiceAction::RestartSaved { ref mut generation } = action {
                *generation = owner.observe("OpenSearch")?.generation;
            }
        }
        let until = Instant::now() + Duration::from_secs(120);
        let mut observed = false;
        let mut monitor = || -> Result<ServiceStatus> {
            loop {
                self.admitted()?;
                for log in &mut logs {
                    observed |= log.ready()?;
                }
                {
                    let mut owner = lock(&self.service)?;
                    owner.require_intent(action)?;
                    let state = owner.observe("OpenSearch")?;
                    if state.state != Phase::Starting {
                        return Err(Error::new(
                            "start",
                            state.error.unwrap_or_else(|| {
                                "OpenSearch exited before readiness".to_string()
                            }),
                        ));
                    }
                    if pid_file.try_exists()? {
                        let path = flyenv_core::files::checked_private_file(
                            &pid_file,
                            pid_file
                                .parent()
                                .ok_or_else(|| Error::new("path", "Invalid managed path"))?,
                        )?;
                        let raw = flyenv_core::files::import_config(&path)?;
                        let raw = raw.trim();
                        if !raw.is_empty() {
                            let pid = raw
                                .parse::<u32>()
                                .ok()
                                .filter(|p| *p > 1 && p.to_string() == raw)
                                .ok_or_else(|| {
                                    Error::new("start", "OpenSearch wrote an invalid JVM PID")
                                })?;
                            if !owner.owns_group_member(pid) {
                                return Err(Error::new(
                                    "ownership",
                                    "OpenSearch PID is outside the launch group",
                                ));
                            }
                            let (_, argv) = process_arguments(pid)?;
                            if !startup::server(&argv, &install.home, &install.config) {
                                return Err(Error::new(
                                    "ownership",
                                    "OpenSearch JVM arguments do not match this installation",
                                ));
                            }
                            if observed {
                                owner.ready(pid);
                                return Ok(owner.observe("OpenSearch")?);
                            }
                        }
                    }
                }
                if Instant::now() >= until {
                    return Err(Error::new(
                        "timeout",
                        "OpenSearch did not report Node started",
                    ));
                }
                thread::sleep(Duration::from_millis(500));
            }
        };
        match monitor() {
            Ok(status) => Ok(status),
            Err(mut error) => {
                if let Err(cleanup) = self.stop_engine(ServiceAction::Stop) {
                    error
                        .message
                        .push_str(&format!("\nUnable to clean up: {}", cleanup.message));
                }
                let mut detail = logs
                    .iter_mut()
                    .map(startup::Cursor::diagnostic)
                    .collect::<Vec<_>>()
                    .join("\n");
                detail.drain(
                    ..detail
                        .char_indices()
                        .rev()
                        .nth(19999)
                        .map(|(i, _)| i)
                        .unwrap_or(0),
                );
                if !detail.trim().is_empty() {
                    error.message.push('\n');
                    error.message.push_str(detail.trim());
                }
                if !lock(&self.service)?.has_child() {
                    lock(&self.service)?.failed(error.message.clone());
                }
                Err(error)
            }
        }
    }
}

impl ServiceProvider for OpenSearchModule {
    fn status(&self) -> Result<ServiceStatus> {
        let mut owner = lock(&self.service)?;
        let mut status = owner.observe("OpenSearch")?;
        let mut runtime = lock(&self.runtime)?;
        if !owner.has_child() {
            if let Some(runtime) = runtime.take() {
                runtime.output.finish()?;
            }
        } else if let Some(runtime) = runtime.as_ref()
            && let Err(err) = runtime.output.check()
        {
            status.error = Some(err.message);
        }
        Ok(status)
    }
    fn control(&self, action: ServiceAction, bin: Option<&Path>) -> Result<ServiceStatus> {
        let _guard = OwnedService::operation(&self.service, &self.operation, action, bin)?;
        if action == ServiceAction::Stop {
            return self.stop(action);
        }
        let bin = bin.ok_or_else(|| Error::new("selection", "Select OpenSearch"))?;
        let old = self.status()?;
        let active = lock(&self.service)?.has_child();
        let switching = active && old.bin.as_deref() != Some(bin);
        if switching && action != ServiceAction::Start {
            return Err(Error::new(
                "inUse",
                "Another OpenSearch installation is running",
            ));
        }
        let install = self.installation(bin)?;
        let _files = lock(&self.files)?;
        if !switching
            && action != ServiceAction::StartVersion
            && Path::new(&self.get_preferences()?.selected) != bin
        {
            return Err(Error::new("superseded", "OpenSearch selection changed"));
        }
        if active
            && !switching
            && old.state == Phase::Running
            && matches!(action, ServiceAction::Start | ServiceAction::StartVersion)
        {
            return Ok(old);
        }
        if active {
            self.stop(action)?;
        } else {
            self.panel.stop()?;
        }
        self.launch(&install, action)
    }
}
