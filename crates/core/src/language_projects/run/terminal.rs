//! macOS Terminal dispatch. A configured project PID file opts into registration.
use super::super::{
    CommandType, LanguageProject, LanguageProjects, ProjectRuntime, RegisteredProject,
    valid_project_id,
};
use flyenv_shared::{Error, Result, lock};
use std::{io::Write, path::Path, process::Command};

impl LanguageProjects {
    pub(in crate::language_projects) fn project_terminal(
        &self,
        runtime: &dyn ProjectRuntime,
        request: RegisteredProject,
        dispatch: &dyn Fn(Command) -> Result<()>,
    ) -> Result<()> {
        if !cfg!(target_os = "macos") {
            return Err(Error::new("platform", "Project terminal requires macOS"));
        }
        let guard = lock(&self.project_lock)?;
        let (_, snapshot) = self.current_snapshot(&request.revision)?;
        let index = snapshot.position(&request.id)?;
        let project = snapshot.result()?.items.swap_remove(index);
        if !valid_project_id(&project.id) {
            return Err(Error::new("projects", "Invalid stored project ID"));
        }
        project.check_launch(
            runtime.interactive_sudo(),
            cfg!(target_os = "macos") && runtime.project_pid_file(),
        )?;
        let owner = self.runs.find(&project.id)?;
        // Never queue a second dispatch behind an in-flight start, stop, edit, or dispatch.
        let _operation = owner
            .operation
            .try_lock()
            .map_err(|_| Error::new("busy", "Project operation in progress"))?;
        owner.status(&project.id)?;
        if owner.active()? {
            return Err(Error::new(
                "running",
                "Stop the project before running it in Terminal",
            ));
        }
        #[cfg(unix)]
        {
            lock(&owner.launch)?.runtime =
                (!project.bin_bin.is_empty()).then(|| project.bin_bin.clone().into());
        }
        drop(guard);

        #[cfg(target_os = "macos")]
        let gate = (!project.pid_path.is_empty())
            .then(super::terminal_pid::Gate::new)
            .transpose()?;
        #[cfg(target_os = "macos")]
        let socket = gate.as_ref().map(|gate| gate.path.as_path());
        #[cfg(not(target_os = "macos"))]
        let socket = None;
        let (script, path) = terminal_script(&project, runtime, socket)?;
        // Runtime verification may have taken time. Check the registration again before dispatch.
        {
            let _guard = lock(&self.project_lock)?;
            self.current_snapshot(&request.revision)?;
            #[cfg(unix)]
            if project.bin_bin.is_empty() {
                lock(&owner.launch)?.runtime =
                    runtime.inherited_runtime(path.as_deref().map(std::ffi::OsStr::new))?;
            }
            project.check_launch(
                runtime.interactive_sudo(),
                cfg!(target_os = "macos") && runtime.project_pid_file(),
            )?;
        }
        flyenv_platform::command::check_active()?;
        let cache = self
            .owner
            .create_subdirectory(Path::new("project-terminal"))?;
        let mut file = tempfile::Builder::new()
            .suffix(".scpt")
            .tempfile_in(&cache)?;
        file.write_all(script.as_bytes())?;
        let mut command = Command::new("/usr/bin/osascript");
        command.current_dir(cache).arg(file.path());
        #[cfg(target_os = "macos")]
        let mut receipt = super::pid_file::ProjectPid::prepare(self, &project)?;
        let result = dispatch(command);
        // Scrub the open file even if unlink fails. Cleanup must never trigger a replay.
        let _ = file.as_file().set_len(0);
        #[cfg(target_os = "macos")]
        if let (Some(gate), Some(pid)) = (gate, receipt.as_mut()) {
            let (number, job) = match result.and_then(|_| gate.wait(pid)) {
                Ok(verified) => verified,
                Err(error) => {
                    let detail = pid.restore().err().unwrap_or(error);
                    return Err(Error::new(
                        detail.code,
                        format!(
                            "{}. Check Terminal for a command that may still be running",
                            detail.message
                        ),
                    ));
                }
            };
            // Keep a verified stop handle even when retiring an old backup fails.
            let cleanup = pid.commit_terminal();
            let mut state = lock(&owner.service)?;
            lock(&owner.launch)?.terminal = Some(job);
            state.starting(Path::new("/usr/bin/osascript"));
            state.ready(number);
            if let Err(err) = &cleanup {
                state.external_error(err.message.clone());
            }
            return cleanup;
        }
        result
    }
}

fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

pub(super) fn terminal_script(
    project: &LanguageProject,
    runtime: &dyn ProjectRuntime,
    socket: Option<&Path>,
) -> Result<(String, Option<String>)> {
    let run = match project.command_type {
        CommandType::Command if !project.run_command.trim().is_empty() => {
            project.run_command.clone()
        }
        CommandType::File if !project.run_file.trim().is_empty() => quoted(&project.run_file),
        _ => {
            return Err(Error::new(
                "argument",
                "Specify a project command or run file",
            ));
        }
    };
    let mut lines = vec![format!(
        "cd {} || exit $?",
        quoted(&project.path.to_string_lossy())
    )];
    let bin = project.verified_runtime(runtime)?;
    let variables = super::variables::for_runtime(project, runtime, bin)?;
    let path = variables.get("PATH").cloned();
    for (name, value) in variables {
        // A leading digit is valid in an environment block but not a shell export.
        if name.as_bytes()[0].is_ascii_digit() {
            return Err(Error::new("argument", "Invalid environment name"));
        }
        lines.push(format!("export {name}={}", quoted(&value)));
    }
    if let Some(bin) = bin {
        let dir = bin
            .parent()
            .ok_or_else(|| Error::new("selection", "Invalid runtime path"))?;
        lines.push(format!(
            "export PATH={}:\"$PATH\"",
            quoted(&dir.to_string_lossy())
        ));
    }
    lines.push(run);
    let command = lines.join("\n");
    if command.contains('\0') {
        return Err(Error::new("argument", "Invalid terminal command"));
    }
    let command = if project.is_sudo && runtime.interactive_sudo() {
        format!("/usr/bin/sudo -- /bin/zsh -lc {}", quoted(&command))
    } else {
        command
    };
    let command = if let Some(socket) = socket {
        // The peer is an unprivileged zsh. A late or canceled Terminal request
        // cannot execute the payload without the admitting host's reply.
        let gate = "zmodload zsh/net/socket && zsocket \"$1\" && read -t 10 -u $REPLY reply && [[ $reply == go ]] || exit 1";
        let script = format!("{gate}\nexec {{REPLY}}>&-\nexec /bin/zsh -fc \"$2\"");
        format!(
            "/bin/zsh -fc {} flyenv {} {}",
            quoted(&script),
            quoted(&socket.to_string_lossy()),
            quoted(&command)
        )
    } else {
        command
    };
    let literal = command
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\r', "\\r")
        .replace('\n', "\\n");
    Ok((
        format!("tell application \"Terminal\"\n  activate\n  do script \"{literal}\"\nend tell"),
        path,
    ))
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn recorded_terminal_scripts_keep_literal_data_and_guard_the_runtime() {
    use flyenv_shared::managed::ManagedDirectory;
    use serde_json::json;
    use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf};

    struct Runtime(PathBuf);
    impl ProjectRuntime for Runtime {
        fn interactive_sudo(&self) -> bool {
            true
        }
        fn project_defaults(
            &self,
            _: &Path,
            variables: &mut std::collections::BTreeMap<String, String>,
        ) -> Result<()> {
            variables
                .entry("NOTE".into())
                .or_insert_with(|| "from runtime".to_owned());
            Ok(())
        }
        fn known(&self, _: &Path) -> Result<(String, PathBuf)> {
            unreachable!()
        }
        fn verify<'a>(&self, project: &'a LanguageProject) -> Result<&'a Path> {
            assert_eq!(self.0, Path::new(&project.bin_bin));
            Ok(Path::new(&project.bin_bin))
        }
    }

    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let work = root.join("中文 'test' \\ \"dir\"");
    let bin_dir = work.join("bin's");
    fs::create_dir_all(&bin_dir).unwrap();
    let file = work.join("run 'quoted' \\ \"file\".sh");
    fs::write(
        &file,
        "#!/bin/sh\nprintf '%s\\n' \"$PWD\" \"$NOTE\" \"$PATH\"\n",
    )
    .unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o700)).unwrap();
    let runtime = Runtime(bin_dir.join("runtime"));
    fs::write(&runtime.0, "fixture").unwrap();
    let projects = LanguageProjects::new(ManagedDirectory::open(&root, "fixture").unwrap());
    let note = r#"literal $HOME \ slash "quote" 'apostrophe' `backtick` $(false)"#;
    let command = "printf '%s\\n' \"first line\"\nprintf '%s\\n' 'second \\ line'";
    let mut row = json!({"id":"test","path":work,"comment":"","binVersion":"1.0.0","binBin":runtime.0,"binPath":bin_dir,
        "isService":true,"runCommand":command,"runFile":file,"commandType":"file","projectPort":3401,
        "configPath":[],"logPath":[],"pidPath":"","envVarType":"file","envVar":"","envFile":"env.txt","runInTerminal":false,"isSudo":false});
    fs::write(
        work.join("env.txt"),
        format!("NOTE=before\n  ExPoRt  NOTE=\"{note}\"\nNOTE=\nBAD-KEY=value"),
    )
    .unwrap();
    let launch = |record: &serde_json::Value, expected: &str| {
        let path = projects.project_file().unwrap();
        fs::write(&path, json!([record]).to_string()).unwrap();
        let request = RegisteredProject {
            id: "test".into(),
            revision: projects.project_snapshot(&path).unwrap().revision,
        };
        projects.project_terminal(&runtime, request, &|cmd| {
            assert_eq!(
                projects
                    .with_runtime_idle(&runtime.0, || Ok(()))
                    .unwrap_err()
                    .code,
                "running"
            );
            assert_eq!(cmd.get_program(), "/usr/bin/osascript");
            assert_eq!(cmd.get_args().len(), 1);
            let file = Path::new(cmd.get_args().next().unwrap());
            assert_eq!(file.parent(), cmd.get_current_dir());
            assert_eq!(file.extension().unwrap(), "scpt");
            let script = fs::read_to_string(file).unwrap();
            let literal = script
                .strip_prefix("tell application \"Terminal\"\n  activate\n  do script ")
                .unwrap()
                .strip_suffix("\nend tell")
                .unwrap();
            let payload: String = serde_json::from_str(literal).unwrap();
            assert!(!payload.contains("sudo"));
            if record["commandType"] == "command" {
                assert!(payload.ends_with(command));
            }
            let output = Command::new("/bin/zsh")
                .args(["-f", "-c", &payload])
                .env_clear()
                .env("HOME", &root)
                .env("ZDOTDIR", &root)
                .env("PATH", "/usr/bin:/bin")
                .current_dir(&root)
                .output()
                .unwrap();
            assert!(output.status.success());
            assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
            Ok(())
        })
    };
    let expected = format!(
        "{}\n{note}\n{}:/usr/bin:/bin\n",
        work.display(),
        bin_dir.display()
    );
    launch(&row, &expected).unwrap();
    projects.with_runtime_idle(&runtime.0, || Ok(())).unwrap();
    row["envVarType"] = json!("specify");
    row["envVar"] = json!(format!("export NOTE={note}"));
    launch(&row, &expected).unwrap();
    row["envVar"] = json!("9INVALID=secret");
    let error = launch(&row, "").unwrap_err();
    assert_eq!(error.code, "argument");
    assert!(!error.message.contains("secret"));
    row["envVarType"] = json!("file");
    row["envFile"] = json!("missing");
    row["commandType"] = json!("command");
    launch(&row, "first line\nsecond \\ line\n").unwrap();
    // Inspect the privileged command as text only. It must never enter the managed runner.
    row["isSudo"] = json!(true);
    let project: LanguageProject = serde_json::from_value(row).unwrap();
    assert!(project.check_launch(false, false).is_err());
    let (script, _) = terminal_script(&project, &runtime, None).unwrap();
    assert!(script.contains("/usr/bin/sudo -- /bin/zsh -lc "));
    assert!(script.contains("from runtime"));
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn terminal_gate_tracks_only_the_dispatched_service_and_never_rereads_pid_on_stop() -> Result<()> {
    use flyenv_shared::managed::ManagedDirectory;
    use serde_json::json;
    use std::{fs, process::Stdio, sync::Mutex};
    struct Runtime;
    impl ProjectRuntime for Runtime {
        fn project_pid_file(&self) -> bool {
            true
        }
        fn known(&self, _: &Path) -> Result<(String, std::path::PathBuf)> {
            unreachable!()
        }
        fn verify<'a>(&self, _: &'a LanguageProject) -> Result<&'a Path> {
            unreachable!()
        }
    }

    let tmp = tempfile::tempdir()?;
    let data = tmp.path().canonicalize()?.join("data");
    fs::create_dir(&data)?;
    let projects = LanguageProjects::new(ManagedDirectory::open(&data, "fixture")?);
    let dir = tmp.path().canonicalize()?.join("team's site");
    fs::create_dir(&dir)?;
    let path = projects.project_file()?;
    let pid = dir.join("service.pid");
    let mut row = json!({"id":"site","path":dir,"comment":"","binVersion":"","binBin":"","binPath":"",
        "isService":true,"runCommand":"","runFile":"","commandType":"command","projectPort":3401,
        "configPath":[],"logPath":[],"pidPath":pid,"envVarType":"none","envVar":"","envFile":"","runInTerminal":false,"isSudo":false});
    let child = Mutex::new(None);
    let mut launch = |command: &str| {
        row["runCommand"] = json!(command);
        fs::write(&path, json!([row]).to_string())?;
        let request = RegisteredProject {
            id: "site".into(),
            revision: projects.project_snapshot(&path)?.revision,
        };
        projects.project_terminal(&Runtime, request, &|cmd| {
            let script = fs::read_to_string(Path::new(cmd.get_args().next().unwrap()))?;
            let line = script
                .lines()
                .find_map(|line| line.strip_prefix("  do script "))
                .unwrap();
            let payload: String = serde_json::from_str(line).unwrap();
            *lock(&child)? = Some(
                Command::new("/bin/zsh")
                    .args(["-fc", &payload])
                    .stdin(Stdio::null())
                    .spawn()?,
            );
            Ok(())
        })
    };
    fs::write(&pid, "2147483646")?;
    launch("echo $$ > service.pid; exec /bin/sleep 12")?;
    let launched = lock(&child)?.as_ref().unwrap().id();
    let run = projects.runs.find("site")?;
    assert_eq!(run.status("site")?.pid, Some(launched));
    fs::write(&pid, std::process::id().to_string())?;
    run.stop("site")?;
    assert!(!lock(&child)?.take().unwrap().wait()?.success());
    assert_eq!(run.status("site")?.pid, None);
    fs::remove_file(&pid)?;
    // A verified worker under a live launcher may exit on its own.
    launch("/bin/sleep 1 & echo $! > service.pid; wait")?;
    let worker = run.status("site")?.pid.unwrap();
    let mut wrapper = lock(&child)?.take().unwrap();
    let result = wrapper.wait()?;
    assert_ne!(worker, wrapper.id());
    assert!(result.success());
    // Reproduce the window after the worker exits but before stop has
    // confirmed its descendants. Polling must preserve the retry handle.
    lock(&run.launch)?.stopping_terminal = true;
    assert_eq!(run.status("site")?.pid, Some(worker));
    assert!(run.active()?);
    lock(&run.launch)?.stopping_terminal = false;
    assert_eq!(run.status("site")?.pid, None);
    fs::remove_file(&pid)?;
    let foreign = std::process::id();
    assert!(launch(&format!("echo {foreign} > service.pid; exec /bin/sleep 2")).is_err());
    let mut other = lock(&child)?.take().unwrap();
    let running = other.try_wait();
    let _ = other.kill();
    other.wait()?;
    assert!(running?.is_none());
    assert_eq!(run.status("site")?.pid, None);
    Ok(())
}
