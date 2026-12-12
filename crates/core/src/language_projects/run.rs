//! One foreground service per project ID. A project operation never waits on another
//! project's child. The shared registry owns the children when pages are unmounted.
use super::LanguageProject;
#[cfg(unix)]
use super::{CommandType, EnvironmentType};
use super::{LanguageProjects, ProjectRuntime};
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
    aliases: Mutex<Option<tempfile::TempDir>>,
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
    fn status(&self, id: &str) -> Result<ProjectRunState> {
        let mut service = lock(&self.service)?;
        let ServiceStatus {
            state,
            pid,
            generation,
            error,
            ..
        } = service.observe("Project command")?;
        #[cfg(unix)]
        if !service.has_child() {
            lock(&self.aliases)?.take();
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
        let _files = lock(&self.project_lock)?;
        let list = self.project_snapshot(&self.project_file()?)?.result()?;
        list.items
            .into_iter()
            .find(|p| p.id == id)
            .ok_or_else(|| Error::new("missing", "Project registration no longer exists"))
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
        if let Some(path) = expected_path
            && (project.path != path || !path.is_dir() || !project.is_service)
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
        if lock(&owner.service)?.has_child() {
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
        persist: impl FnOnce() -> Result<String>,
    ) -> Result<String> {
        if id.is_empty() {
            return persist();
        }
        let owner = self.runs.find(id)?;
        let _op = lock(&owner.operation)?;
        let before = {
            let _files = lock(&self.project_lock)?;
            let doc = self.project_snapshot(&self.project_file()?)?;
            if doc.revision != revision {
                return Err(Error::new(
                    "conflict",
                    "Project list changed. Reload before saving",
                ));
            }
            doc.result()?
                .items
                .into_iter()
                .find(|item| item.id == id)
                .ok_or_else(|| Error::new("missing", "Project registration no longer exists"))?
        };
        let was_running = owner.status(id)?.state == Phase::Running;
        if lock(&owner.service)?.has_child() {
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
            if was_running && next.is_service {
                // The record has committed. A failed restart is a service error visible in statuses.
                let _ = self.start_registered(runtime, next, &owner);
            }
        } else {
            lock(&self.runs.0)?.remove(id);
        }
        Ok(saved)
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
            os::unix::{
                ffi::OsStrExt,
                fs::{OpenOptionsExt, PermissionsExt},
            },
            path::PathBuf,
            process::Command,
        };
        if !project.is_service {
            return Err(Error::new(
                "argument",
                "Enable service mode for this project",
            ));
        }
        if project.is_sudo || project.run_in_terminal || !project.pid_path.is_empty() {
            return Err(Error::new(
                "unsupported_config",
                "This runner supports ordinary foreground projects without an external PID file or terminal",
            ));
        }
        if project.path.canonicalize()? != project.path || !project.path.is_dir() {
            return Err(Error::new("ownership", "Project directory changed"));
        }
        let bin = (!project.bin_bin.is_empty())
            .then(|| runtime.verify(project))
            .transpose()?;
        let mut command = match project.command_type {
            CommandType::Command => {
                // Keep the configured command literal. Never interpolate a directory or env value into it.
                let mut shell = Command::new(if cfg!(target_os = "macos") {
                    "/bin/zsh"
                } else {
                    "/bin/bash"
                });
                if cfg!(target_os = "macos") {
                    shell.arg("-f");
                }
                shell.arg("-c").arg(&project.run_command);
                shell
            }
            CommandType::File => {
                let path = project.path.join(&project.run_file);
                let metadata = path.metadata()?;
                if !metadata.is_file() {
                    return Err(Error::new(
                        "permission",
                        "Select an executable project file",
                    ));
                }
                if metadata.permissions().mode() & 0o111 != 0 {
                    Command::new(path)
                } else {
                    bin.map(|bin| runtime.script_command(project, &path, bin))
                        .transpose()?
                        .flatten()
                        .ok_or_else(|| {
                            Error::new("permission", "Select an executable project file")
                        })?
                }
            }
        };
        let mut env: BTreeMap<_, _> = env::vars_os().collect();
        let vars = match project.env_var_type {
            EnvironmentType::None => String::new(),
            EnvironmentType::Specify => project.env_var.clone(),
            EnvironmentType::File => {
                crate::files::import_config(&project.path.join(&project.env_file))?
            }
        };
        for line in vars.lines() {
            let line = line
                .trim()
                .strip_prefix("export ")
                .unwrap_or(line.trim())
                .trim_start();
            if let Some((key, value)) = line.split_once('=')
                && !key.is_empty()
                && key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                && !value.contains('\0')
            {
                let value = value
                    .strip_prefix('"')
                    .and_then(|v| v.strip_suffix('"'))
                    .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
                    .unwrap_or(value);
                env.insert(key.into(), value.into());
            }
        }
        let mut aliases = None;
        if let Some(bin) = bin {
            runtime.configure_environment(bin, &mut env)?;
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
        let (command, aliases) = self.project_command(runtime, project)?;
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
        let receipt = tempfile::NamedTempFile::new_in(&self.owner.path)?;
        let program = Path::new(command.get_program()).to_owned();
        let mut child =
            OwnedProcess::start_group(command, log("out")?, log("err")?, receipt.path())?;
        let marker = Instant::now();
        let ready = (|| {
            loop {
                if let Some(exit) = child.try_wait()? {
                    return Err(Error::new(
                        "process",
                        format!("Project command exited ({exit})"),
                    ));
                }
                if marker.elapsed() >= Duration::from_millis(100)
                    && let Some(pid) = fs::read_to_string(receipt.path())
                        .ok()
                        .and_then(|s| s.trim().parse().ok())
                    && child.owns_group_member(pid)
                {
                    return Ok(pid);
                }
                if marker.elapsed() > Duration::from_secs(3) {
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
        *lock(&owner.aliases)? = aliases;
        if let Err(error) = ready {
            drop(service);
            owner.stop(&project.id)?;
            lock(&owner.service)?.failed(error.message.clone());
            return Err(error);
        }
        service.ready(ready?);
        drop(service);
        owner.status(&project.id)
    }
}
