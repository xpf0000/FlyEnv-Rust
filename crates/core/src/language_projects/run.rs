//! One foreground service per project ID. A project operation never waits on another
//! project's child. The shared registry owns the children when pages are unmounted.
#[cfg(unix)]
mod pid_file;
#[cfg(unix)]
mod terminal;
#[cfg(not(unix))]
impl LanguageProjects {
    pub(super) fn project_terminal(
        &self,
        _: &dyn ProjectRuntime,
        _: super::RegisteredProject,
        _: &dyn Fn(std::process::Command) -> Result<()>,
    ) -> Result<()> {
        Err(Error::new("platform", "Project terminal requires macOS"))
    }
}
#[cfg(target_os = "macos")]
mod terminal_pid;
mod variables;
#[cfg(unix)]
use super::CommandType;
use super::LanguageProject;
use super::{Edit, LanguageProjects, ProjectRuntime};
use crate::service::{OwnedService, Phase, ServiceStatus};
use flyenv_shared::{Error, Result, lock};
use serde::Serialize;
#[cfg(unix)]
use std::path::Path;
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(crate) struct ProjectRuns(Mutex<BTreeMap<String, Arc<Instance>>>);

#[derive(Default)]
struct Instance {
    operation: Mutex<()>,
    service: Mutex<OwnedService>,
    #[cfg(unix)]
    launch: Mutex<LaunchResources>,
}

#[cfg(unix)]
#[derive(Default)]
struct LaunchResources {
    #[cfg(target_os = "macos")]
    terminal: Option<flyenv_terminal::TerminalJob>,
    #[cfg(target_os = "macos")]
    stopping_terminal: bool,
    aliases: Option<tempfile::TempDir>,
    runtime: Option<std::path::PathBuf>,
}

#[derive(Serialize)]
pub(super) struct ProjectRunState {
    id: String,
    state: Phase,
    pid: Option<u32>,
    generation: u64,
    error: Option<String>,
}

impl Instance {
    fn active(&self) -> Result<bool> {
        if lock(&self.service)?.has_child() {
            return Ok(true);
        }
        #[cfg(target_os = "macos")]
        if lock(&self.launch)?.terminal.is_some() {
            return Ok(true);
        }
        Ok(false)
    }

    fn status(&self, id: &str) -> Result<ProjectRunState> {
        let mut service = lock(&self.service)?;
        #[cfg(target_os = "macos")]
        {
            let mut launch = lock(&self.launch)?;
            if !launch.stopping_terminal
                && let Some(job) = &launch.terminal
            {
                match job.running() {
                    Ok(false) => {
                        launch.terminal = None;
                        service.external_exit();
                    }
                    Ok(true) => {}
                    Err(error) => service.external_error(error.to_string()),
                }
            }
        }
        let ServiceStatus {
            state,
            pid,
            generation,
            error,
            ..
        } = service.observe("Project command")?;
        #[cfg(unix)]
        if !service.has_child() {
            lock(&self.launch)?.aliases.take();
        }
        Ok(ProjectRunState {
            id: id.into(),
            state,
            pid,
            generation,
            error,
        })
    }
    fn stop(&self, id: &str) -> Result<ProjectRunState> {
        #[cfg(target_os = "macos")]
        self.stop_terminal()?;
        lock(&self.service)?.request_stop(|_| {
            Err(Error::new(
                "platform",
                "Project group shutdown requires Unix",
            ))
        })?;
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            let state = self.status(id)?;
            if state.state != Phase::Stopping {
                return Ok(state);
            }
            if Instant::now() >= until {
                return Err(Error::new(
                    "stopping",
                    "Waiting for the project process group to exit",
                ));
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
}

impl ProjectRuns {
    fn find(&self, id: &str) -> Result<Arc<Instance>> {
        Ok(lock(&self.0)?.entry(id.to_owned()).or_default().clone())
    }
    pub(super) fn statuses(&self) -> Result<Vec<ProjectRunState>> {
        let handles = lock(&self.0)?.clone();
        handles.iter().map(|(id, owner)| owner.status(id)).collect()
    }
    pub(crate) fn shutdown(&self) -> Result<()> {
        let handles = lock(&self.0)?.clone();
        let mut failed = None;
        for (id, owner) in handles {
            let result = (|| {
                let _op = lock(&owner.operation)?;
                owner.stop(&id)
            })();
            if let Err(e) = result {
                failed.get_or_insert(e);
            }
        }
        failed.map_or(Ok(()), Err)
    }
}

impl LanguageProjects {
    /// Hold project admission through a short, synchronous filesystem operation.
    /// Do not wait on a lifecycle lock while holding the project document lock.
    #[cfg(unix)]
    pub fn with_runtime_idle<T>(&self, bin: &Path, op: impl FnOnce() -> Result<T>) -> Result<T> {
        let _admission = lock(&self.project_lock)?;
        let handles = lock(&self.runs.0)?.clone();
        for (id, owner) in handles {
            if lock(&owner.launch)?.runtime.as_deref() != Some(bin) {
                continue;
            }
            let busy = || {
                Error::new(
                    "running",
                    format!("Stop project {id} before removing this runtime"),
                )
            };
            let _op = owner.operation.try_lock().map_err(|_| busy())?;
            owner.status(&id)?;
            if owner.active()? {
                return Err(busy());
            }
        }
        op()
    }

    pub fn owned_statuses(&self) -> Result<Vec<ServiceStatus>> {
        Ok(self
            .runs
            .statuses()?
            .into_iter()
            .map(|state| ServiceStatus {
                state: state.state,
                pid: state.pid,
                generation: state.generation,
                error: state.error,
                bin: None,
            })
            .collect())
    }
}

impl Drop for ProjectRuns {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

impl LanguageProjects {
    pub fn registered_project(&self, id: &str) -> Result<LanguageProject> {
        self.with_registered_project(id, Ok)
    }

    /// Keep registration changes and document writes serialized. Never wait
    /// for network or process completion while holding this lock.
    pub fn with_registered_project<T>(
        &self,
        id: &str,
        action: impl FnOnce(LanguageProject) -> Result<T>,
    ) -> Result<T> {
        let _files = lock(&self.project_lock)?;
        let list = self.project_snapshot(&self.project_file()?)?.result()?;
        let project = list
            .items
            .into_iter()
            .find(|p| p.id == id)
            .ok_or_else(|| Error::new("missing", "Project registration no longer exists"))?;
        action(project)
    }
    pub(super) fn control_project(
        &self,
        runtime: &dyn ProjectRuntime,
        id: &str,
        start: bool,
        expected_path: Option<&std::path::Path>,
    ) -> Result<ProjectRunState> {
        self.registered_project(id)?;
        let owner = self.runs.find(id)?;
        let _op = lock(&owner.operation)?;
        let project = self.registered_project(id)?;
        // Moving a working directory must not prevent stopping its owned process.
        // A stale row still cannot control a different registration.
        if let Some(path) = expected_path
            && (project.path != path || !project.is_service || (start && !path.is_dir()))
        {
            return Err(Error::new(
                "superseded",
                "The saved group member no longer identifies this service project",
            ));
        }
        if !start {
            return owner.stop(id);
        }
        let status = owner.status(id)?;
        if status.state == Phase::Running {
            return Ok(status);
        }
        if owner.active()? {
            return Err(Error::new("busy", "Project process is still stopping"));
        }
        self.start_registered(runtime, &project, &owner)
    }

    fn start_registered(
        &self,
        runtime: &dyn ProjectRuntime,
        project: &LanguageProject,
        owner: &Instance,
    ) -> Result<ProjectRunState> {
        #[cfg(unix)]
        let started = self.launch_project(runtime, project, owner);
        #[cfg(not(unix))]
        let started = {
            let _ = (project, runtime);
            Err(Error::new(
                "platform",
                "Foreground project supervision is unavailable on this platform",
            ))
        };
        if let Err(error) = &started {
            let mut service = lock(&owner.service)?;
            if !service.has_child() {
                service.failed(error.message.clone());
            }
        }
        started
    }

    /// Stop the previous execution only after the proposed document and its revision
    /// are valid. Keep other IDs and document readers available while the group exits.
    pub(super) fn commit_registration(
        &self,
        runtime: &dyn ProjectRuntime,
        id: &str,
        revision: &str,
        next: Option<&LanguageProject>,
        edit: Edit,
        persist: impl FnOnce() -> Result<String>,
    ) -> Result<(String, bool)> {
        if id.is_empty() {
            return Ok((persist()?, false));
        }
        let owner = self.runs.find(id)?;
        let _op = lock(&owner.operation)?;
        let current_snapshot = || {
            let _files = lock(&self.project_lock)?;
            let doc = self.project_snapshot(&self.project_file()?)?;
            if doc.revision != revision {
                return Err(Error::new(
                    "conflict",
                    "Project list changed. Reload before saving",
                ));
            }
            Ok(doc)
        };
        let mut before = current_snapshot()?
            .result()?
            .items
            .into_iter()
            .find(|item| item.id == id)
            .ok_or_else(|| Error::new("missing", "Project registration no longer exists"))?;
        if let Some(next) = next
            && !(edit.full() && runtime.restart_on_full_edit())
        {
            // A quick note must leave the running command and its logs intact.
            let old_comment = std::mem::replace(&mut before.comment, next.comment.clone());
            if before == *next {
                return Ok((persist()?, false));
            }
            before.comment = old_comment;
        }
        let was_running = owner.status(id)?.state == Phase::Running;
        #[cfg(target_os = "macos")]
        let terminal_restart = was_running
            && matches!(
                edit,
                Edit::Save {
                    interactive_restart: true,
                    ..
                }
            )
            && runtime.interactive_sudo_on_edit()
            && runtime.interactive_sudo()
            && next.is_some_and(|row| row.is_service && row.is_sudo);
        #[cfg(not(target_os = "macos"))]
        let terminal_restart = false;
        #[cfg(unix)]
        if was_running && let Some(candidate) = next.filter(|row| row.is_service) {
            // Check the proposed inputs before disturbing the owned process.
            // Do not create launchers, logs or project children. Actual launch validates
            // again because binaries and env files may change during the stop.
            if terminal_restart {
                candidate.check_launch(true, runtime.project_pid_file())?;
                terminal::terminal_script(candidate, runtime, None)?;
            } else {
                candidate.launch_plan(runtime)?;
            }
            if !candidate.pid_path.is_empty() {
                let service = lock(&owner.service)?;
                #[cfg(target_os = "macos")]
                let terminal = lock(&owner.launch)?.terminal.clone();
                pid_file::ProjectPid::preflight(self, candidate, &|pid| {
                    #[cfg(target_os = "macos")]
                    if let Some(job) = &terminal {
                        return job.owns(pid);
                    }
                    service.owns_group_member(pid)
                })?;
            }
            // A slow runtime probe leaves other writers free to replace this registration.
            // Check the revision again without keeping the document locked through stop.
            current_snapshot()?;
        }
        if owner.active()? {
            owner.stop(id)?;
        }
        let saved = match persist() {
            Ok(saved) => saved,
            Err(error) => {
                // A concurrent update to another row can invalidate this revision during stop.
                // Only restore the former execution when the registration still matches.
                if was_running
                    && let Ok(current) = self.registered_project(id)
                    && current == before
                {
                    let _ = self.start_registered(runtime, &before, &owner);
                }
                return Err(error);
            }
        };
        if let Some(next) = next {
            if was_running && next.is_service && !terminal_restart {
                // The record has committed. A failed restart is a service error visible in statuses.
                let _ = self.start_registered(runtime, next, &owner);
            }
        } else {
            lock(&self.runs.0)?.remove(id);
        }
        Ok((saved, terminal_restart))
    }
}

impl LanguageProject {
    fn check_launch(&self, allow_interactive_sudo: bool, allow_pid_file: bool) -> Result<()> {
        if !self.is_service {
            return Err(Error::new(
                "argument",
                "Enable service mode for this project",
            ));
        }
        if (self.is_sudo && !allow_interactive_sudo)
            || (!allow_pid_file && !self.pid_path.is_empty())
        {
            return Err(Error::new(
                "unsupported_config",
                "This runner supports ordinary projects without an external PID file",
            ));
        }
        if !self.path.is_absolute() || self.path.canonicalize()? != self.path || !self.path.is_dir()
        {
            return Err(Error::new("ownership", "Project directory changed"));
        }
        Ok(())
    }

    fn verified_runtime(&self, runtime: &dyn ProjectRuntime) -> Result<Option<&std::path::Path>> {
        (!self.bin_bin.is_empty())
            .then(|| runtime.verify(self))
            .transpose()
    }
}

#[cfg(unix)]
struct LaunchPlan<'a> {
    command: std::process::Command,
    bin: Option<&'a Path>,
    environment: BTreeMap<std::ffi::OsString, std::ffi::OsString>,
}

#[cfg(unix)]
impl LanguageProject {
    fn launch_plan(&self, runtime: &dyn ProjectRuntime) -> Result<LaunchPlan<'_>> {
        use rustix::fs::{Access, access};
        use std::{env, os::unix::fs::PermissionsExt, process::Command};
        self.check_launch(false, runtime.project_pid_file())?;
        access(&self.path, Access::EXEC_OK)
            .map_err(|_| Error::new("permission", "Cannot enter the project directory"))?;
        let file = match self.command_type {
            CommandType::Command => {
                if self.run_command.contains('\0') {
                    return Err(Error::new("argument", "Invalid project command"));
                }
                None
            }
            CommandType::File => {
                let path = self.path.join(&self.run_file);
                let metadata = path.metadata()?;
                if !metadata.is_file() {
                    return Err(Error::new(
                        "permission",
                        "Select an executable project file",
                    ));
                }
                let executable = metadata.permissions().mode() & 0o111 != 0;
                if executable {
                    access(&path, Access::EXEC_OK)
                        .map_err(|_| Error::new("permission", "Cannot execute the project file"))?;
                }
                Some((path, executable))
            }
        };
        if !self.bin_bin.is_empty() {
            let parent = Path::new(&self.bin_bin)
                .parent()
                .ok_or_else(|| Error::new("selection", "Invalid interpreter binary path"))?;
            env::join_paths([parent]).map_err(|_| {
                Error::new("argument", "Cannot represent the runtime directory in PATH")
            })?;
        }
        let bin = self.verified_runtime(runtime)?;
        let mut env: BTreeMap<_, _> = env::vars_os().collect();
        for (name, value) in variables::for_runtime(self, runtime, bin)? {
            env.insert(name.into(), value.into());
        }
        let command = match file {
            None => {
                // Keep the configured command literal. Never interpolate a directory or env value into it.
                let mut shell = Command::new(if cfg!(target_os = "macos") {
                    "/bin/zsh"
                } else {
                    "/bin/bash"
                });
                if cfg!(target_os = "macos") {
                    shell.arg("-f");
                }
                shell.arg("-c").arg(&self.run_command);
                shell
            }
            Some((path, true)) => Command::new(path),
            Some((path, false)) => bin
                .map(|bin| runtime.script_command(self, &path, bin))
                .transpose()?
                .flatten()
                .ok_or_else(|| Error::new("permission", "Select an executable project file"))?,
        };
        #[cfg(target_os = "macos")]
        for key in ["LC_ALL", "LANG"] {
            env.insert(key.into(), "en_US.UTF-8".into());
        }
        if let Some(bin) = bin {
            runtime.configure_environment(bin, &mut env)?;
        }
        Ok(LaunchPlan {
            command,
            bin,
            environment: env,
        })
    }
}

#[cfg(unix)]
impl LanguageProjects {
    fn project_command(
        &self,
        runtime: &dyn ProjectRuntime,
        project: &LanguageProject,
    ) -> Result<(std::process::Command, Option<tempfile::TempDir>)> {
        use std::{
            env,
            io::Write,
            os::unix::{ffi::OsStrExt, fs::OpenOptionsExt},
            path::PathBuf,
        };
        let LaunchPlan {
            mut command,
            bin,
            environment: mut env,
        } = project.launch_plan(runtime)?;
        let mut aliases = None;
        if let Some(bin) = bin {
            let dir = bin
                .parent()
                .ok_or_else(|| Error::new("selection", "Invalid interpreter binary path"))?;
            let key = std::ffi::OsStr::new("PATH");
            let mut paths = Vec::new();
            let names = runtime.aliases(project);
            if !names.is_empty() {
                let root = self
                    .owner
                    .create_subdirectory(Path::new("project-runtimes"))?;
                let private = tempfile::tempdir_in(root)?;
                // Preserve the interpreter's own path so it can find its virtual environment.
                let mut launcher = b"#!/bin/sh\nexec '".to_vec();
                for &byte in bin.as_os_str().as_bytes() {
                    if byte == b'\'' {
                        launcher.extend_from_slice(b"'\\''");
                    } else {
                        launcher.push(byte);
                    }
                }
                launcher.extend_from_slice(b"' \"$@\"\n");
                for name in names {
                    std::fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .mode(0o700)
                        .open(private.path().join(name))?
                        .write_all(&launcher)?;
                }
                paths.push(private.path().to_owned());
                aliases = Some(private);
            }
            paths.push(PathBuf::from(dir));
            if let Some(existing) = env.get(key) {
                paths.extend(env::split_paths(existing));
            }
            env.insert(
                "PATH".into(),
                env::join_paths(paths).map_err(|e| Error::new("argument", e))?,
            );
        }
        command.current_dir(&project.path).env_clear().envs(env);
        Ok((command, aliases))
    }

    fn launch_project(
        &self,
        runtime: &dyn ProjectRuntime,
        project: &LanguageProject,
        owner: &Instance,
    ) -> Result<ProjectRunState> {
        use flyenv_platform::process::OwnedProcess;
        use std::fs::{self, File};
        // Record the actual requested runtime before validation while holding the
        // same admission lock as removal. Retain it even if the document changes.
        {
            let _admission = lock(&self.project_lock)?;
            lock(&owner.launch)?.runtime =
                (!project.bin_bin.is_empty()).then(|| project.bin_bin.clone().into());
        }
        let (command, aliases) = self.project_command(runtime, project)?;
        if project.bin_bin.is_empty() {
            let path = command
                .get_envs()
                .find(|(name, _)| *name == "PATH")
                .and_then(|(_, v)| v);
            let _admission = lock(&self.project_lock)?;
            lock(&owner.launch)?.runtime = runtime.inherited_runtime(path)?;
        }
        // Imported IDs are data; only our path-safe IDs may name private files.
        if !super::valid_project_id(&project.id) {
            return Err(Error::new("projects", "Invalid stored project ID"));
        }
        let base = self.owner.create_subdirectory(Path::new("project-logs"))?;
        let log = |ext: &str| -> Result<File> {
            let path = base.join(format!("{}.{ext}.log", project.id));
            if path.is_symlink() || path.try_exists()? {
                crate::files::checked_private_file(&path, &base)?;
            }
            Ok(File::options().create(true).append(true).open(path)?)
        };
        let receipt = project
            .pid_path
            .is_empty()
            .then(|| tempfile::NamedTempFile::new_in(&self.owner.path))
            .transpose()?;
        let stdout = log("out")?;
        let stderr = log("err")?;
        let mut pid_file = pid_file::ProjectPid::prepare(self, project)?;
        let program = Path::new(command.get_program()).to_owned();
        let mut child = OwnedProcess::start_project_group(
            command,
            stdout,
            stderr,
            receipt.as_ref().map(|file| file.path()),
        )?;
        let marker = Instant::now();
        let timeout = if pid_file.is_some() {
            Duration::from_secs(10)
        } else {
            Duration::from_secs(3)
        };
        let mut next_read = if pid_file.is_some() {
            Duration::ZERO
        } else {
            Duration::from_millis(100)
        };
        let ready = (|| {
            loop {
                if let Some(exit) = child.try_wait()? {
                    return Err(Error::new(
                        "process",
                        format!("Project command exited ({exit})"),
                    ));
                }
                if marker.elapsed() >= next_read {
                    if let Some(file) = &mut pid_file {
                        next_read = (marker.elapsed() + Duration::from_millis(500)).min(timeout);
                        if let Some(pid) = file.read_ready(&child)? {
                            flyenv_platform::command::check_active()?;
                            child.track_group_member(pid)?;
                            file.commit()?;
                            return Ok(pid);
                        }
                    } else if let Some(receipt) = &receipt
                        && let Some(pid) = fs::read_to_string(receipt.path())
                            .ok()
                            .and_then(|s| s.trim().parse().ok())
                        && child.owns_group_member(pid)
                    {
                        return Ok(pid);
                    }
                }
                if marker.elapsed() >= timeout {
                    return Err(Error::new(
                        "start",
                        "No matching process in the owned project group",
                    ));
                }
                flyenv_platform::command::check_active()?;
                thread::sleep(Duration::from_millis(10));
            }
        })();
        let mut service = lock(&owner.service)?;
        service.starting(&program);
        service.attach(child);
        lock(&owner.launch)?.aliases = aliases;
        if let Err(error) = ready {
            drop(service);
            owner.stop(&project.id)?;
            let error = match pid_file.as_mut().map(|file| file.restore()) {
                Some(Err(restore)) => Error::new(
                    error.code,
                    format!("{}\n{}", error.message, restore.message),
                ),
                _ => error,
            };
            lock(&owner.service)?.failed(error.message.clone());
            return Err(error);
        }
        service.ready(ready?);
        drop(service);
        owner.status(&project.id)
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests;
