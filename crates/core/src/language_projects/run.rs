//! One foreground service per project ID. A project operation never waits on another
//! project's child. The shared registry owns the children when pages are unmounted.
mod terminal;
mod variables;
#[cfg(unix)]
use super::CommandType;
use super::LanguageProject;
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
    launch: Mutex<LaunchResources>,
}

#[cfg(unix)]
#[derive(Default)]
struct LaunchResources {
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
            if lock(&owner.service)?.has_child() {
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
        let mut before = {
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
        if let Some(next) = next {
            // Keep the process (and its logs) when only the displayed note changed.
            let old_comment = std::mem::replace(&mut before.comment, next.comment.clone());
            if before == *next {
                return persist();
            }
            before.comment = old_comment;
        }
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

impl LanguageProject {
    fn check_launch(&self) -> Result<()> {
        if !self.is_service {
            return Err(Error::new(
                "argument",
                "Enable service mode for this project",
            ));
        }
        if self.is_sudo || !self.pid_path.is_empty() {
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
        project.check_launch()?;
        let bin = project.verified_runtime(runtime)?;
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
        for (name, value) in variables::read(project)? {
            env.insert(name.into(), value.into());
        }
        #[cfg(target_os = "macos")]
        for key in ["LC_ALL", "LANG"] {
            env.insert(key.into(), "en_US.UTF-8".into());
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
        lock(&owner.launch)?.aliases = aliases;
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

#[cfg(all(test, target_os = "macos"))]
#[test]
fn removal_serializes_with_launch_only_for_the_bound_runtime() {
    let tmp = tempfile::tempdir().unwrap();
    let module = LanguageProjects::new(
        flyenv_shared::managed::ManagedDirectory::open(tmp.path(), "bun").unwrap(),
    );
    let owner = module.runs.find("project").unwrap();
    let launching = lock(&owner.operation).unwrap();
    let bin = module.root().join("packages/bun-1.0.0/bun");
    lock(&owner.launch).unwrap().runtime = Some(bin.clone());
    let err = module
        .with_runtime_idle(&bin, || -> Result<()> { panic!("removal during launch") })
        .unwrap_err();
    assert_eq!(err.code, "running");
    module
        .with_runtime_idle(&module.root().join("packages/bun-1.1.0/bun"), || Ok(()))
        .unwrap();
    drop(launching);
    module.with_runtime_idle(&bin, || Ok(())).unwrap();
}

#[cfg(all(test, target_os = "macos"))]
struct Fixture;

#[cfg(all(test, target_os = "macos"))]
impl ProjectRuntime for Fixture {
    fn known(&self, _: &Path) -> Result<(String, std::path::PathBuf)> {
        Err(Error::new("fixture", "No installed runtime"))
    }

    fn verify<'a>(&self, project: &'a LanguageProject) -> Result<&'a Path> {
        Ok(Path::new(&project.bin_bin))
    }
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn stop_uses_the_registered_path_after_the_working_directory_moves() {
    use std::{fs, process::Command};
    let tmp = tempfile::tempdir().unwrap();
    let module = LanguageProjects::new(
        flyenv_shared::managed::ManagedDirectory::open(tmp.path(), "fixture").unwrap(),
    );
    let work = module.root().join("project");
    let moved = module.root().join("moved");
    fs::create_dir(&work).unwrap();
    let project = serde_json::json!([{"id":"test","path":work,"comment":"","binVersion":"","binBin":"","binPath":"",
        "isService":true,"runCommand":"exec /bin/sleep 30","runFile":"","commandType":"command","projectPort":3401,
        "configPath":[],"logPath":[],"pidPath":"","envVarType":"none","envVar":"","envFile":"","runInTerminal":false,"isSudo":false}]);
    fs::write(module.project_file().unwrap(), project.to_string()).unwrap();
    let control = |start, path: &Path| module.control_project(&Fixture, "test", start, Some(path));
    let started = control(true, &work).unwrap();
    assert_eq!(started.state, Phase::Running);
    let pid = started.pid.unwrap().to_string();
    let alive = || {
        Command::new("/bin/kill")
            .args(["-0", &pid])
            .output()
            .unwrap()
            .status
            .success()
    };
    fs::rename(&work, &moved).unwrap();
    let replacement = tmp.path().join("other");
    fs::create_dir(&replacement).unwrap();
    std::os::unix::fs::symlink(&replacement, &work).unwrap();
    let mut edit = project[0].clone();
    edit["comment"] = serde_json::json!("note");
    let revision = module
        .project_snapshot(&module.project_file().unwrap())
        .unwrap()
        .revision;
    let body = serde_json::json!({"revision":revision,"project":edit});
    let error = module
        .save_project(&Fixture, serde_json::from_value(body).unwrap())
        .err()
        .unwrap();
    assert_eq!(error.code, "ownership");
    assert_eq!(
        fs::read_to_string(module.project_file().unwrap()).unwrap(),
        project.to_string()
    );
    assert!(!replacement.join(".flyenv").exists());
    assert!(alive());
    fs::remove_file(&work).unwrap();
    assert_eq!(control(false, &moved).err().unwrap().code, "superseded");
    assert!(alive());
    let stopped = control(false, &work).unwrap();
    assert_eq!(stopped.state, Phase::Stopped);
    assert_eq!(stopped.pid, None);
    assert!(!alive());
    assert_eq!(control(true, &work).err().unwrap().code, "superseded");
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn removal_tracks_the_launched_runtime_even_when_the_saved_binding_changes() {
    let tmp = tempfile::tempdir().unwrap();
    let module = LanguageProjects::new(
        flyenv_shared::managed::ManagedDirectory::open(tmp.path(), "fixture").unwrap(),
    );
    let file = module.project_file().unwrap();
    let bin = module.root().join("packages/runtime-1.0.0/runtime");
    let mut project = serde_json::json!([{"id":"test","path":module.root(),"comment":"","binVersion":"1.0.0","binBin":bin,"binPath":bin.parent(),
        "isService":true,"runCommand":"exec /bin/sleep 10","runFile":"","commandType":"command","projectPort":3401,
        "configPath":[],"logPath":[],"pidPath":"","envVarType":"none","envVar":"","envFile":"","runInTerminal":false,"isSudo":false}]);
    std::fs::write(&file, project.to_string()).unwrap();
    let started = module
        .control_project(&Fixture, "test", true, None)
        .unwrap();
    assert_eq!(started.state, Phase::Running);
    let other = module.root().join("packages/runtime-2.0.0/runtime");
    project[0]["binBin"] = serde_json::json!(other);
    std::fs::write(&file, project.to_string()).unwrap();
    assert_eq!(
        module.with_runtime_idle(&bin, || Ok(())).unwrap_err().code,
        "running"
    );
    module.with_runtime_idle(&other, || Ok(())).unwrap();
    module
        .control_project(&Fixture, "test", false, None)
        .unwrap();
    module.with_runtime_idle(&bin, || Ok(())).unwrap();
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn managed_environment_uses_original_values_and_reads_only_the_current_source() {
    use std::{ffi::OsStr, fs};
    let temp = tempfile::tempdir().unwrap();
    let work = temp.path().canonicalize().unwrap();
    let module = LanguageProjects::new(
        flyenv_shared::managed::ManagedDirectory::open(&work, "app").unwrap(),
    );
    let mut item = serde_json::json!({"id":"sample","path":work,"comment":"","binVersion":"","binBin":"","binPath":"",
        "isService":true,"runCommand":"print -rn -- \"$E7_NOTE|$E7_S|$LC_ALL|$LANG\"","runFile":"","commandType":"command","projectPort":3401,
        "configPath":[],"logPath":[],"pidPath":"","envVarType":"none","envVar":"E7_UNUSED=yes","envFile":"values","runInTerminal":false,"isSudo":false});
    fs::write(work.join(".flyenv"), "E7_SHELL=not-loaded").unwrap();
    fs::write(work.join(".env"), "E7_AUTO=not-loaded").unwrap();
    let build = |item: &serde_json::Value| {
        module
            .project_command(&Fixture, &serde_json::from_value(item.clone()).unwrap())
            .unwrap()
            .0
    };
    let variables = |item: &serde_json::Value| {
        build(item)
            .get_envs()
            .filter_map(|(k, v)| {
                let k = k.to_str()?;
                if k.starts_with("E7_") || k == "1K" || k == "PATH" {
                    Some((k.to_owned(), v.unwrap().to_str().unwrap().to_owned()))
                } else {
                    None
                }
            })
            .filter(|(k, _)| k != "PATH" || item["envVarType"] == "specify")
            .collect::<BTreeMap<_, _>>()
    };
    assert!(variables(&item).is_empty());
    item["envVarType"] = serde_json::json!("file");
    assert!(variables(&item).is_empty());
    let file = work.join("values");
    fs::write(
        &file,
        "E7_NOTE=before\nE7_NOTE=after\nE7_NOTE=\nE7_CR=bad\r\n",
    )
    .unwrap();
    assert_eq!(
        variables(&item),
        BTreeMap::from([("E7_NOTE".into(), "after".into())])
    );
    fs::write(&file, "E7_NEW=changed").unwrap();
    assert_eq!(
        variables(&item),
        BTreeMap::from([("E7_NEW".into(), "changed".into())])
    );
    item["envVarType"] = serde_json::json!("specify");
    item["envVar"] = serde_json::json!(
        "  ExPoRt\tE7_NOTE='literal $HOME = # value'\n E7_BARE=x\nE7_S=  spaced  \nE7_EMPTY=\"\"\nE7_LEFT='start\nE7_RIGHT=end\"\nE7_LS=a\u{2028}b\nE7_PS=a\u{2029}b\n\u{feff}export E7_BOM=x\n1K=yes\nPATH=/chosen/path\nLANG=user"
    );
    let expected = [
        ("E7_NOTE", "literal $HOME = # value"),
        ("E7_S", "  spaced  "),
        ("E7_EMPTY", ""),
        ("E7_LEFT", "start"),
        ("E7_RIGHT", "end"),
        ("E7_BOM", "x"),
        ("1K", "yes"),
        ("PATH", "/chosen/path"),
    ];
    assert_eq!(
        variables(&item),
        expected
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect()
    );
    let mut command = build(&item);
    assert_eq!(
        command
            .get_envs()
            .find(|(k, _)| *k == OsStr::new("HOME"))
            .and_then(|(_, v)| v),
        std::env::var_os("HOME").as_deref()
    );
    let result = command.output().unwrap();
    assert!(result.status.success(), "{result:?}");
    assert_eq!(
        result.stdout,
        b"literal $HOME = # value|  spaced  |en_US.UTF-8|en_US.UTF-8"
    );
}
