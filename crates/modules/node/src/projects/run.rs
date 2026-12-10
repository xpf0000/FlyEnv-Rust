//! One foreground service per project ID. A project operation never waits on another
//! project's child. The shared registry owns the children when pages are unmounted.
use super::NodeProject;
#[cfg(unix)]
use super::{CommandType, EnvironmentType};
use crate::NodeModule;
use flyenv_core::service::{OwnedService, Phase, ServiceStatus};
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
        let ServiceStatus {
            state,
            pid,
            generation,
            error,
            ..
        } = lock(&self.service)?.observe("Project command")?;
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

impl Drop for ProjectRuns {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

impl NodeModule {
    fn registered_project(&self, id: &str) -> Result<NodeProject> {
        let _files = lock(&self.project_lock)?;
        let list = self.project_snapshot(&self.project_file()?)?.result()?;
        list.items
            .into_iter()
            .find(|p| p.id == id)
            .ok_or_else(|| Error::new("missing", "Project registration no longer exists"))
    }
    pub(super) fn control_project(&self, id: &str, start: bool) -> Result<ProjectRunState> {
        self.registered_project(id)?;
        let owner = self.runs.find(id)?;
        let _op = lock(&owner.operation)?;
        let project = self.registered_project(id)?;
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
        self.start_registered(&project, &owner)
    }

    fn start_registered(&self, project: &NodeProject, owner: &Instance) -> Result<ProjectRunState> {
        #[cfg(unix)]
        let started = self.launch_project(project, owner);
        #[cfg(not(unix))]
        let started = {
            let _ = project;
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
        id: &str,
        revision: &str,
        next: Option<&NodeProject>,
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
                    let _ = self.start_registered(&before, &owner);
                }
                return Err(error);
            }
        };
        if let Some(next) = next {
            if was_running && next.is_service {
                // The record has committed. A failed restart is a service error visible in statuses.
                let _ = self.start_registered(next, &owner);
            }
        } else {
            lock(&self.runs.0)?.remove(id);
        }
        Ok(saved)
    }
}

#[cfg(unix)]
impl NodeModule {
    fn project_command(&self, project: &NodeProject) -> Result<std::process::Command> {
        use std::{env, os::unix::fs::PermissionsExt, path::PathBuf, process::Command};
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
                if !metadata.is_file() || metadata.permissions().mode() & 0o111 == 0 {
                    return Err(Error::new(
                        "permission",
                        "Select an executable project file",
                    ));
                }
                Command::new(path)
            }
        };
        let mut env: BTreeMap<_, _> = env::vars_os().collect();
        let vars = match project.env_var_type {
            EnvironmentType::None => String::new(),
            EnvironmentType::Specify => project.env_var.clone(),
            EnvironmentType::File => {
                flyenv_core::files::import_config(&project.path.join(&project.env_file))?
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
        if !project.bin_bin.is_empty() {
            use flyenv_module_api::{
                module::InstallationProvider, preferences::VersionPreferencesProvider,
            };
            let bin = Path::new(&project.bin_bin);
            if !lock(&self.verified)?.contains_key(bin) {
                self.scan(&self.get_preferences()?.dirs)?;
            }
            let version = lock(&self.verified)?.get(bin).map(|x| x.0.clone());
            if version.as_deref() != Some(&project.bin_version)
                || crate::parse_version(flyenv_platform::process::version_output(bin, "-v")?)?
                    != project.bin_version
            {
                return Err(Error::new(
                    "selection",
                    "The bound Node runtime changed. Select its version again",
                ));
            }
            let dir = bin
                .parent()
                .ok_or_else(|| Error::new("selection", "Invalid Node binary path"))?;
            let key = std::ffi::OsStr::new("PATH");
            let mut paths = vec![PathBuf::from(dir)];
            if let Some(existing) = env.get(key) {
                paths.extend(env::split_paths(existing));
            }
            env.insert(
                "PATH".into(),
                env::join_paths(paths).map_err(|e| Error::new("argument", e))?,
            );
        }
        command.current_dir(&project.path).env_clear().envs(env);
        Ok(command)
    }

    fn launch_project(&self, project: &NodeProject, owner: &Instance) -> Result<ProjectRunState> {
        use flyenv_platform::process::OwnedProcess;
        use std::fs::{self, File};
        let command = self.project_command(project)?;
        // Imported IDs are data; only our path-safe IDs may name private files.
        if project.id.is_empty()
            || project.id.len() > 128
            || !project
                .id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            return Err(Error::new("projects", "Invalid stored project ID"));
        }
        let base = self.owner.create_subdirectory(Path::new("project-logs"))?;
        let log = |ext: &str| -> Result<File> {
            let path = base.join(format!("{}.{ext}.log", project.id));
            if path.is_symlink() || path.try_exists()? {
                flyenv_core::files::checked_private_file(&path, &base)?;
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
