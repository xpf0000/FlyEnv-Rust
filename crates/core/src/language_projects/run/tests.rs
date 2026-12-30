use super::*;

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

struct Fixture;

impl ProjectRuntime for Fixture {
    fn known(&self, _: &Path) -> Result<(String, std::path::PathBuf)> {
        Err(Error::new("fixture", "No installed runtime"))
    }

    fn verify<'a>(&self, project: &'a LanguageProject) -> Result<&'a Path> {
        Ok(Path::new(&project.bin_bin))
    }
}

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
    let mut invalid: LanguageProject = serde_json::from_value(item.clone()).unwrap();
    invalid.bin_bin = "/private/a:b/bin/node".into();
    assert_eq!(
        invalid.launch_plan(&Fixture).err().unwrap().code,
        "argument"
    );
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

#[test]
fn revision_changed_during_probe_keeps_the_running_process() {
    use std::fs;
    struct ConcurrentEdit<'a>(&'a Path);
    impl ProjectRuntime for ConcurrentEdit<'_> {
        fn known(&self, bin: &Path) -> Result<(String, std::path::PathBuf)> {
            Fixture.known(bin)
        }
        fn verify<'a>(&self, project: &'a LanguageProject) -> Result<&'a Path> {
            let mut rows: serde_json::Value = serde_json::from_slice(&fs::read(self.0)?).unwrap();
            rows[0]["comment"] = "concurrent".into();
            fs::write(self.0, rows.to_string())?;
            Fixture.verify(project)
        }
    }
    let tmp = tempfile::tempdir().unwrap();
    let module = LanguageProjects::new(
        flyenv_shared::managed::ManagedDirectory::open(tmp.path(), "fixture").unwrap(),
    );
    let file = module.project_file().unwrap();
    let rows = serde_json::json!([{"id":"test","path":module.root(),"comment":"","binVersion":"","binBin":"","binPath":"",
        "isService":true,"runCommand":"exec /bin/sleep 10","runFile":"","commandType":"command","projectPort":3401,
        "configPath":[],"logPath":[],"pidPath":"","envVarType":"none","envVar":"","envFile":"","runInTerminal":false,"isSudo":false}]);
    fs::write(&file, rows.to_string()).unwrap();
    let revision = module.project_snapshot(&file).unwrap().revision;
    let pid = module
        .control_project(&Fixture, "test", true, None)
        .unwrap()
        .pid
        .unwrap();
    let mut next = module.registered_project("test").unwrap();
    next.bin_bin = "/private/example/bin/node".into();
    let error = module
        .commit_registration(
            &ConcurrentEdit(&file),
            "test",
            &revision,
            Some(&next),
            Edit::Save {
                full: true,
                interactive_restart: false,
            },
            || Err(Error::new("conflict", "stale write")),
        )
        .unwrap_err();
    assert_eq!(error.code, "conflict");
    assert_eq!(
        module.registered_project("test").unwrap().comment,
        "concurrent"
    );
    assert_eq!(
        module
            .runs
            .find("test")
            .unwrap()
            .status("test")
            .unwrap()
            .pid,
        Some(pid)
    );
    module
        .control_project(&Fixture, "test", false, None)
        .unwrap();
}

#[cfg(target_os = "macos")]
#[test]
fn sudo_edit_requires_explicit_interaction_and_a_running_service() {
    use serde_json::json;
    use std::fs;

    struct Interactive;
    impl ProjectRuntime for Interactive {
        fn known(&self, bin: &Path) -> Result<(String, std::path::PathBuf)> {
            Fixture.known(bin)
        }
        fn verify<'a>(&self, project: &'a LanguageProject) -> Result<&'a Path> {
            Fixture.verify(project)
        }
        fn interactive_sudo(&self) -> bool {
            true
        }
        fn interactive_sudo_on_edit(&self) -> bool {
            true
        }
        fn restart_on_full_edit(&self) -> bool {
            true
        }
    }
    let tmp = tempfile::tempdir().unwrap();
    let module = LanguageProjects::new(
        flyenv_shared::managed::ManagedDirectory::open(tmp.path(), "fixture").unwrap(),
    );
    let file = module.project_file().unwrap();
    let work = module.root().join("work");
    fs::create_dir(&work).unwrap();
    let mut row = json!({"id":"test","path":work,"comment":"","binVersion":"","binBin":"","binPath":"",
        "isService":true,"runCommand":"exec /bin/sleep 30","runFile":"","commandType":"command","projectPort":3401,
        "configPath":[],"logPath":[],"pidPath":"","envVarType":"none","envVar":"","envFile":"","runInTerminal":false,"isSudo":false});
    fs::write(&file, json!([row]).to_string()).unwrap();
    let status = || module.runs.find("test").unwrap().status("test").unwrap();
    let revision = || module.project_snapshot(&file).unwrap().revision;
    let save = |args: serde_json::Value| {
        let request = serde_json::from_value(args).map_err(|e| Error::new("argument", e))?;
        module
            .save_project(&Interactive, request)
            .map(|snapshot| json!(snapshot))
    };
    let pid = module
        .control_project(&Interactive, "test", true, None)
        .unwrap()
        .pid;
    assert!(pid.is_some());
    row["isSudo"] = true.into();
    let before = revision();
    let mut save_request = json!({"revision":before,"project":row,"fullEdit":true});
    assert_eq!(
        save(save_request.clone()).unwrap_err().code,
        "unsupported_config"
    );
    assert_eq!(status().pid, pid);
    assert_eq!(revision(), before);
    save_request["interactiveRestart"] = true.into();
    let mut invalid = save_request.clone();
    invalid["project"]["envVarType"] = "specify".into();
    invalid["project"]["envVar"] = "9INVALID=value".into();
    assert_eq!(save(invalid).unwrap_err().code, "argument");
    assert_eq!(status().pid, pid);
    let saved = save(save_request.clone()).unwrap();
    assert_eq!(saved["terminalRestart"], "test");
    assert_eq!(status().state, Phase::Stopped);
    assert_eq!(status().pid, None);
    assert_eq!(save(save_request).unwrap_err().code, "conflict");
    let request = |rev: &str| super::super::RegisteredProject {
        revision: rev.into(),
        id: "test".into(),
    };
    assert!(
        module
            .project_terminal(&Interactive, request(&before), &|_| panic!(
                "stale dispatch"
            ))
            .is_err()
    );
    let count = std::cell::Cell::new(0);
    module
        .project_terminal(&Interactive, request(&revision()), &|cmd| {
            assert_eq!(cmd.get_program(), "/usr/bin/osascript");
            let file = Path::new(cmd.get_args().next().unwrap());
            let script = fs::read_to_string(file).unwrap();
            assert!(script.contains("/usr/bin/sudo -- /bin/zsh -lc"));
            count.set(count.get() + 1);
            Ok(())
        })
        .unwrap();
    assert_eq!(count.get(), 1);
    assert_eq!(status().pid, None);
    assert_eq!(
        module
            .control_project(&Interactive, "test", true, None)
            .err()
            .unwrap()
            .code,
        "unsupported_config"
    );
    row["projectPort"] = 3402.into();
    let quick = json!({"revision":revision(),"project":row,"interactiveRestart":true});
    assert!(save(quick).unwrap().get("terminalRestart").is_none());
    assert_eq!(status().pid, None);
    assert!(
        !fs::read_to_string(&file)
            .unwrap()
            .contains("interactiveRestart")
    );

    for full_edit in [false, true] {
        // Simulate an already privileged registration backed by an owned
        // process without granting privileges or invoking the system Terminal.
        row["isSudo"] = false.into();
        fs::write(&file, json!([row]).to_string()).unwrap();
        let previous = module
            .control_project(&Interactive, "test", true, None)
            .unwrap()
            .pid;
        row["isSudo"] = true.into();
        fs::write(&file, json!([row]).to_string()).unwrap();
        row["comment"] = if full_edit { "changed" } else { "quick note" }.into();
        let note = json!({"revision":revision(), "project":row, "interactiveRestart":true});
        assert!(save(note).unwrap().get("terminalRestart").is_none());
        assert_eq!(status().pid, previous);
        if !full_edit {
            row["projectPort"] = 3403.into();
        }
        let args = json!({"revision":revision(),"project":row, "fullEdit":full_edit,"interactiveRestart":true});
        assert_eq!(save(args).unwrap()["terminalRestart"], "test");
        assert_eq!(status().pid, None);
        assert!(
            module
                .project_terminal(&Interactive, request(&revision()), &|_| Err(Error::new(
                    "dispatch", "declined"
                )))
                .is_err()
        );
        assert_eq!(status().pid, None);
        assert_eq!(
            module.registered_project("test").unwrap().comment,
            row["comment"].as_str().unwrap()
        );
    }
}
