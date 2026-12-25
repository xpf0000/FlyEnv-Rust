//! A one-shot macOS Terminal request has no managed process, PID, or captured output.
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
        project.check_launch(runtime.interactive_sudo(), false)?;
        let owner = self.runs.find(&project.id)?;
        // Never queue a second dispatch behind an in-flight start, stop, edit, or dispatch.
        let _operation = owner
            .operation
            .try_lock()
            .map_err(|_| Error::new("busy", "Project operation in progress"))?;
        owner.status(&project.id)?;
        if lock(&owner.service)?.has_child() {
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

        let (script, path) = terminal_script(&project, runtime)?;
        // Runtime verification may have taken time. Check the registration again before dispatch.
        {
            let _guard = lock(&self.project_lock)?;
            self.current_snapshot(&request.revision)?;
            #[cfg(unix)]
            if project.bin_bin.is_empty() {
                lock(&owner.launch)?.runtime =
                    runtime.inherited_runtime(path.as_deref().map(std::ffi::OsStr::new))?;
            }
            project.check_launch(runtime.interactive_sudo(), false)?;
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
        let result = dispatch(command);
        // Scrub the open file even if unlink fails. Cleanup must never trigger a replay.
        let _ = file.as_file().set_len(0);
        result
    }
}

fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

fn terminal_script(
    project: &LanguageProject,
    runtime: &dyn ProjectRuntime,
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
    let (script, _) = terminal_script(&project, &runtime).unwrap();
    assert!(script.contains("/usr/bin/sudo -- /bin/zsh -lc "));
    assert!(script.contains("from runtime"));
}
