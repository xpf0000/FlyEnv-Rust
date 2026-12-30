use super::*;
use flyenv_shared::managed::ManagedDirectory;
use serde_json::json;
use std::fs;

struct Runtime(PathBuf);
impl ProjectRuntime for Runtime {
    fn known(&self, bin: &Path) -> Result<(String, PathBuf)> {
        if bin != self.0.join("bin/node") {
            return Err(Error::new("selection", "Unknown executable"));
        }
        Ok(("22".into(), self.0.clone()))
    }
    fn verify<'a>(&self, p: &'a LanguageProject) -> Result<&'a Path> {
        self.known(p.bin_bin.as_ref())?;
        Ok(Path::new(&p.bin_bin))
    }
}
fn row(path: &Path) -> Value {
    json!({"id":"","path":path,"comment":"","binVersion":"","binBin":"","binPath":"",
        "isService":false,"runCommand":"","runFile":"","commandType":"command","projectPort":3000,
        "configPath":[],"logPath":[],"pidPath":"","envVarType":"none","envVar":"","envFile":"",
        "runInTerminal":false,"isSudo":false})
}
#[cfg(test)]
fn save(
    owner: &LanguageProjects,
    runtime: &Runtime,
    row: &Value,
    revision: &Value,
) -> Result<Value> {
    let result = owner.save_project(
        runtime,
        serde_json::from_value(json!({"revision":revision,"project":row})).unwrap(),
    )?;
    Ok(serde_json::to_value(result).unwrap())
}
#[cfg(test)]
fn revision(owner: &LanguageProjects) -> Value {
    json!(
        owner
            .project_snapshot(&owner.project_file().unwrap())
            .unwrap()
            .revision
    )
}

#[test]
fn environment_file_follows_binding_changes_not_comments_or_removal() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let work = root.join("project");
    let runtime = Runtime(root.join("runtime with space"));
    let owner = LanguageProjects::new(ManagedDirectory::open(&root.join("app"), "node").unwrap());
    for dir in [work.clone(), runtime.0.join("bin"), runtime.0.join("sbin")] {
        fs::create_dir_all(dir).unwrap();
    }
    fs::write(runtime.0.join("bin/node"), "fixture").unwrap();
    let file = work.join(".flyenv");
    let first = save(&owner, &runtime, &row(&work), &revision(&owner)).unwrap();
    assert_eq!(fs::read(&file).unwrap(), b"");
    let mut edit = first["items"][0].clone();
    let id = edit["id"].as_str().unwrap().to_string();
    let old = format!("# hand written\n\nexport PATH=other #FlyEnv-ID-{id}more\n");
    fs::write(&file, &old).unwrap();
    edit["comment"] = json!("only note");
    let note = save(&owner, &runtime, &edit, &first["revision"]).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), old);
    edit["binBin"] = json!(runtime.0.join("bin/node"));
    edit["binPath"] = json!("forged");
    assert_eq!(
        save(&owner, &runtime, &edit, &first["revision"])
            .unwrap_err()
            .code,
        "conflict"
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), old);
    let bound = save(&owner, &runtime, &edit, &note["revision"]).unwrap();
    let dir = runtime.0.display();
    let line = format!("export PATH=\"{dir}:{dir}/bin:{dir}/sbin:$PATH\" #FlyEnv-ID-{id}");
    let text = fs::read_to_string(&file).unwrap();
    assert!(text.ends_with(&line), "{text}");
    assert!(text.contains(&format!("#FlyEnv-ID-{id}more")));
    assert!(text.contains("# hand written"));
    edit["binBin"] = json!("");
    let cleared = save(&owner, &runtime, &edit, &bound["revision"]).unwrap();
    let current = fs::read_to_string(&file).unwrap();
    assert!(!current.contains(&line));
    assert!(current.contains(&format!("#FlyEnv-ID-{id}more")));
    let remove = owner
        .operations(&runtime)
        .into_iter()
        .find(|op| op.name == "removeProject")
        .unwrap();
    remove
        .invoke(&json!({"id":id,"revision":cleared["revision"]}).to_string())
        .unwrap();
    assert_eq!(fs::read_to_string(file).unwrap(), current);
}

#[cfg(unix)]
#[test]
fn environment_file_does_not_follow_links_and_reports_failure_on_the_committed_row() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let runtime = Runtime(root.join("runtime"));
    let owner = LanguageProjects::new(ManagedDirectory::open(&root.join("app"), "node").unwrap());
    let outside = root.join("external");
    fs::write(&outside, "keep").unwrap();
    for name in ["symlink", "hardlink"] {
        let work = root.join(name);
        fs::create_dir(&work).unwrap();
        let target = work.join(".flyenv");
        if name == "symlink" {
            std::os::unix::fs::symlink(&outside, &target).unwrap()
        } else {
            fs::hard_link(&outside, &target).unwrap()
        }
        let saved = save(&owner, &runtime, &row(&work), &revision(&owner)).unwrap();
        assert_eq!(saved["items"][0]["path"], json!(work));
        assert!(saved["environmentError"].is_string());
        assert_eq!(fs::read_to_string(&outside).unwrap(), "keep");
    }
}

#[cfg(test)]
fn bound(work: &Path, runtime: &Runtime) -> Value {
    fs::create_dir_all(runtime.0.join("bin")).unwrap();
    fs::write(runtime.0.join("bin/node"), "fixture").unwrap();
    let mut project = row(work);
    project["binBin"] = json!(runtime.0.join("bin/node"));
    project
}

#[cfg(target_os = "macos")]
#[test]
fn new_binding_quotes_literal_path_components_for_zsh() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let work = root.join("project");
    fs::create_dir(&work).unwrap();
    let runtime = Runtime(root.join(r#"例 $PWD $(echo word) "a" \b `echo a`"#));
    let owner = LanguageProjects::new(ManagedDirectory::open(&root.join("app"), "node").unwrap());
    let result = save(&owner, &runtime, &bound(&work, &runtime), &revision(&owner)).unwrap();
    let file = work.join(".flyenv");
    let script = fs::read_to_string(&file).unwrap();
    assert!(script.starts_with("#!/bin/zsh\nexport PATH=\""));
    assert!(script.ends_with(&format!(
        ":$PATH\" #FlyEnv-ID-{}",
        result["items"][0]["id"].as_str().unwrap()
    )));
    // Only the newly generated private fixture is sourced.
    let probe = std::process::Command::new("/bin/zsh")
        .current_dir(&work)
        .env_clear()
        .env("HOME", &work)
        .env("ZDOTDIR", &work)
        .env("PATH", "/bin")
        .args(["-dfc", "source ./.flyenv && print -rn -- \"$PATH\""])
        .output()
        .unwrap();
    assert!(probe.status.success(), "{probe:?}");
    let dir = runtime.0.display();
    assert_eq!(
        String::from_utf8(probe.stdout).unwrap(),
        format!("{dir}:{dir}/bin:/bin")
    );
    let mut item = result["items"][0].clone();
    item["binBin"] = json!("");
    save(&owner, &runtime, &item, &result["revision"]).unwrap();
    assert_eq!(fs::read_to_string(file).unwrap(), "#!/bin/zsh");
}

#[test]
fn cross_language_updates_share_one_file_and_preserve_bad_documents() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let work = root.join("project");
    fs::create_dir(&work).unwrap();
    let file = work.join(".flyenv");
    fs::write(&file, b"# keep\r\n").unwrap();
    let barrier = std::sync::Barrier::new(2);
    let add = |module: &str| {
        let runtime = Runtime(root.join(module));
        let owner =
            LanguageProjects::new(ManagedDirectory::open(&root.join("app"), module).unwrap());
        let project = bound(&work, &runtime);
        let rev = revision(&owner);
        barrier.wait();
        let result = save(&owner, &runtime, &project, &rev).unwrap();
        assert!(result.get("environmentError").is_none());
        result["items"][0]["id"].as_str().unwrap().to_string()
    };
    let (a, b) = std::thread::scope(|s| {
        let other = s.spawn(|| add("bun"));
        (add("deno"), other.join().unwrap())
    });
    let text = fs::read_to_string(&file).unwrap();
    assert!(text.starts_with("# keep\r\n"));
    assert_eq!(text.matches("\r\n").count(), 2);
    for id in [a, b] {
        assert_eq!(text.matches(&format!("#FlyEnv-ID-{id}")).count(), 1);
    }
    let bad = [0xfa, 0x80, 0xff];
    fs::write(&file, bad).unwrap();
    let owner = LanguageProjects::new(ManagedDirectory::open(&root.join("app"), "node").unwrap());
    let runtime = Runtime(root.join("node"));
    let result = save(&owner, &runtime, &bound(&work, &runtime), &revision(&owner)).unwrap();
    assert!(result["environmentError"].is_string());
    assert_eq!(fs::read(file).unwrap(), bad);
}

#[test]
fn full_form_repairs_the_same_binding_but_quick_edit_does_not_rewrite() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let work = root.join("project");
    let file = work.join(".flyenv");
    fs::create_dir_all(&file).unwrap();
    let owner = LanguageProjects::new(ManagedDirectory::open(&root.join("app"), "bun").unwrap());
    let runtime = Runtime(root.join("runtime"));
    let added = save(&owner, &runtime, &bound(&work, &runtime), &revision(&owner)).unwrap();
    assert!(added["environmentError"].is_string());
    fs::remove_dir(&file).unwrap();
    let mut edit = added["items"][0].clone();
    edit["comment"] = json!("quick");
    let quick = save(&owner, &runtime, &edit, &added["revision"]).unwrap();
    assert!(!file.exists());
    let full = json!({"project":edit,"revision":quick["revision"],"fullEdit":true});
    let result = owner
        .save_project(&runtime, serde_json::from_value(full.clone()).unwrap())
        .unwrap();
    assert!(result.environment_error.is_none());
    let text = fs::read_to_string(&file).unwrap();
    assert!(text.starts_with("#!/bin/zsh\nexport PATH="));
    owner
        .save_project(&runtime, serde_json::from_value(full).unwrap())
        .unwrap();
    assert_eq!(fs::read_to_string(file).unwrap(), text);
}

#[cfg(target_os = "macos")]
#[test]
fn read_only_registration_never_publishes_an_orphan_export() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let work = root.join("work");
    fs::create_dir(&work).unwrap();
    let owner = LanguageProjects::new(ManagedDirectory::open(&root.join("app"), "bun").unwrap());
    let runtime = Runtime(root.join("runtime"));
    let document = owner.project_file().unwrap();
    let rev = revision(&owner);
    fs::set_permissions(&document, fs::Permissions::from_mode(0o400)).unwrap();
    assert!(save(&owner, &runtime, &bound(&work, &runtime), &rev).is_err());
    assert_eq!(rev, revision(&owner));
    assert!(!work.join(".flyenv").exists());
}

mod windows_registration {
    use super::super::windows::{ShellStep, StartShell};
    use super::*;
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    struct Profile {
        _area: tempfile::TempDir,
        path: PathBuf,
        data: PathBuf,
        module: LanguageProjects,
    }
    impl Profile {
        fn new(task: StartShell) -> Self {
            let area = tempfile::tempdir().unwrap();
            let root = area.path().canonicalize().unwrap();
            let path = root.join("project");
            fs::create_dir(&path).unwrap();
            let data = root.join("data");
            let mut module = LanguageProjects::new(ManagedDirectory::open(&data, "node").unwrap());
            module.set_windows_shell(Some(task));
            Self {
                _area: area,
                path,
                data,
                module,
            }
        }
        fn call(&self, op: &str, input: Value) -> Result<Value> {
            let rt = Runtime(self.data.join("runtime"));
            let mut operations = self.module.operations(&rt);
            operations.push(self.module.created_registration(&rt));
            let procedure = operations.into_iter().find(|item| item.name == op).unwrap();
            Ok(serde_json::from_str(&procedure.invoke(&input.to_string())?).unwrap())
        }
        fn list(&self) -> Value {
            self.call("projects", json!({})).unwrap()
        }
        fn args(&self) -> Value {
            json!({"revision":revision(&self.module),"project":row(&self.path),"shellDirectory":self.path})
        }
        fn grants(&self) -> Value {
            serde_json::from_slice(
                &fs::read(self.data.join("project-shell/directories.json")).unwrap(),
            )
            .unwrap()
        }
        fn suspended(&self) -> Value {
            let mut request = self.args();
            let choice = self.call("saveProject", request.clone()).unwrap_err();
            assert_eq!(choice.code, "windowsShellChoice");
            let prompt: Value = serde_json::from_str(&choice.message).unwrap();
            assert!(self.list()["items"].as_array().unwrap().is_empty());
            assert_eq!(self.grants(), json!([]));
            assert!(self.path.join(".flyenv").is_file());
            request["shellResolution"] = json!({"ticket":prompt["ticket"]});
            request
        }
    }
    fn ask(starts: Arc<AtomicUsize>, finishes: Arc<AtomicUsize>) -> StartShell {
        Arc::new(move || {
            starts.fetch_add(1, Ordering::SeqCst);
            let finishes = finishes.clone();
            Ok(ShellStep::Choice {
                prompt: Error::new(
                    "windowsShellChoice",
                    json!({"id":"shell-0-1","operation":"tools/installFlyEnvPowerShellIntegration"}),
                ),
                resume: Arc::new(move || {
                    finishes.fetch_add(1, Ordering::SeqCst);
                    Ok(vec!["Git Bash warning".into(), "Policy warning".into()])
                }),
            })
        })
    }

    #[test]
    fn new_registration_waits_for_a_single_bound_resume_and_rejects_substituted_inputs() {
        let starts = Arc::new(AtomicUsize::new(0));
        let finishes = Arc::new(AtomicUsize::new(0));
        let profile = Profile::new(ask(starts.clone(), finishes.clone()));
        assert_eq!(profile.list()["items"], json!([]));
        let mut unapproved = profile.args();
        unapproved.as_object_mut().unwrap().remove("shellDirectory");
        assert_eq!(
            profile.call("saveProject", unapproved).unwrap_err().code,
            "shellPermission"
        );
        assert_eq!(starts.load(Ordering::SeqCst), 0);
        assert!(!profile.path.join(".flyenv").exists());
        let mut request = profile.suspended();
        let mut stale = request.clone();
        stale["shellResolution"]["ticket"] = json!("not-mine");
        assert_eq!(
            profile.call("saveProject", stale).unwrap_err().code,
            "expired"
        );
        request["project"]["path"] = json!(profile.data);
        request["project"]["comment"] = json!("wrong");
        let committed = profile.call("saveProject", request.clone()).unwrap();
        assert_eq!(committed["items"][0]["path"], json!(profile.path));
        assert_eq!(committed["items"][0]["comment"], "");
        assert_eq!(
            committed["shellWarning"],
            "Git Bash warning\nPolicy warning"
        );
        assert_eq!(profile.grants()[0]["path"], json!(profile.path));
        assert_eq!(
            profile.call("saveProject", request).unwrap_err().code,
            "expired"
        );
        let delete = json!({"revision":committed["revision"],"id":committed["items"][0]["id"]});
        profile.call("removeProject", delete).unwrap();
        assert_eq!(profile.grants(), json!([]));
        assert!(profile.path.join(".flyenv").is_file());
        assert_eq!(starts.load(Ordering::SeqCst), 1);
        assert_eq!(finishes.load(Ordering::SeqCst), 1);
    }
    #[test]
    fn cancellation_or_changed_document_drops_the_pending_addition_without_replaying() {
        for action in ["cancel", "environment", "registry"] {
            let finishes = Arc::new(AtomicUsize::new(0));
            let p = Profile::new(ask(Arc::default(), finishes.clone()));
            let mut request = p.suspended();
            match action {
                "cancel" => request["shellResolution"]["cancel"] = json!(true),
                "registry" => fs::write(p.module.project_file().unwrap(), "[ ]").unwrap(),
                _ => fs::write(p.path.join(".flyenv"), "user edit").unwrap(),
            }
            let error = p.call("saveProject", request.clone()).unwrap_err();
            assert_eq!(
                error.code,
                if action == "cancel" {
                    "windows_choice_cancelled"
                } else {
                    "conflict"
                }
            );
            assert_eq!(p.call("saveProject", request).unwrap_err().code, "expired");
            assert_eq!(p.list()["items"], json!([]));
            assert_eq!(p.grants(), json!([]));
            assert_eq!(finishes.load(Ordering::SeqCst), 0);
        }
    }
    #[test]
    fn only_the_failed_reference_is_revoked_and_existing_edits_stay_saved() {
        let mut p = Profile::new(Arc::new(|| Ok(ShellStep::Ready(vec![]))));
        let first = p.call("saveProject", p.args()).unwrap();
        let grants = p.grants();
        p.module.set_windows_shell(Some(Arc::new(|| {
            Err(Error::new("helperUncertain", "missing receipt"))
        })));
        assert_eq!(
            p.call("saveProject", p.args()).unwrap_err().code,
            "helperUncertain"
        );
        assert_eq!(p.grants(), grants);
        let mut edit = p.args();
        edit["fullEdit"] = json!(true);
        edit["project"] = first["items"][0].clone();
        edit["project"]["comment"] = json!("kept");
        let list = p.call("saveProject", edit).unwrap();
        assert!(
            list["environmentError"]
                .as_str()
                .unwrap()
                .contains("missing receipt")
        );
        assert_eq!(p.list()["items"][0]["comment"], "kept");
        assert_eq!(p.grants(), grants);
    }
    #[test]
    fn preset_quick_edits_refresh_the_shell_without_replaying_a_full_configuration() {
        for sync in [false, true] {
            let starts = Arc::new(AtomicUsize::new(0));
            let counter = starts.clone();
            let mut p = Profile::new(Arc::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
                Ok(ShellStep::Ready(vec![]))
            }));
            if sync {
                p.module = p.module.with_quick_environment();
            }
            let first = p.call("saveProject", p.args()).unwrap();
            let mut edit = p.args();
            edit["project"] = first["items"][0].clone();
            edit["project"]["comment"] = json!("only a comment");
            edit["fullEdit"] = json!(false);
            let saved = p.call("saveProject", edit).unwrap();
            assert_eq!(saved["items"][0]["comment"], "only a comment");
            assert_eq!(starts.load(Ordering::SeqCst), 1 + usize::from(sync));
            assert_eq!(p.grants().as_array().unwrap().len(), 1);
        }
    }
    #[test]
    fn sdk_creation_survives_shell_cancellation_without_granting_a_directory() {
        let starts = Arc::new(AtomicUsize::new(0));
        let finishes = Arc::new(AtomicUsize::new(0));
        let p = Profile::new(ask(starts.clone(), finishes.clone()));
        let mut args = p.args();
        args["project"]["additionalProjectPorts"] = json!([]);
        args["fullEdit"] = json!(true);
        let mut unconfirmed = args.clone();
        unconfirmed
            .as_object_mut()
            .unwrap()
            .remove("shellDirectory");
        assert_eq!(
            p.call("registerCreatedProject", unconfirmed)
                .unwrap_err()
                .code,
            "shellPermission"
        );
        let mut service = args.clone();
        service["project"]["isService"] = json!(true);
        assert_eq!(
            p.call("registerCreatedProject", service).unwrap_err().code,
            "projects"
        );
        assert_eq!(p.list()["items"], json!([]));
        let choice = p.call("registerCreatedProject", args.clone()).unwrap_err();
        assert_eq!(choice.code, "windowsShellChoice");
        let before = p.list();
        assert_eq!(before["items"][0]["path"], json!(p.path));
        assert_eq!(p.grants(), json!([]));
        let prompt: Value = serde_json::from_str(&choice.message).unwrap();
        args["shellResolution"] = json!({"ticket":prompt["ticket"],"cancel":true});
        let saved = p.call("registerCreatedProject", args.clone()).unwrap();
        assert_eq!(saved["items"], before["items"]);
        assert_eq!(saved["revision"], before["revision"]);
        if let Some(file) = std::env::var_os("FLYENV_CREATED_PROJECT_WIRE_SAMPLES") {
            fs::write(
                file,
                json!({"registerCreatedProject":{"args":args,"result":saved}}).to_string(),
            )
            .unwrap();
        }
        assert_eq!(
            p.call("registerCreatedProject", args).unwrap_err().code,
            "expired"
        );
        assert_eq!(p.grants(), json!([]));
        assert_eq!(starts.load(Ordering::SeqCst), 1);
        assert_eq!(finishes.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn sdk_creation_reports_a_later_failure_without_erasing_its_registration() {
        let p = Profile::new(Arc::new(|| Err(Error::new("failed", "install failed"))));
        let saved = p.call("registerCreatedProject", p.args()).unwrap();
        assert!(
            saved["environmentError"]
                .as_str()
                .unwrap()
                .contains("install failed")
        );
        assert_eq!(p.list()["items"], saved["items"]);
        assert_eq!(p.grants(), json!([]));
    }

    #[test]
    fn app_data_is_not_a_project_permission_retry_target() {
        let p = Profile::new(Arc::new(|| panic!("installation must never be requested")));
        let managed = p.data.join("app/php/8.4");
        std::fs::create_dir_all(&managed).unwrap();
        let mut request = p.args();
        request["project"]["path"] = json!(managed);
        request["shellDirectory"] = json!(managed);
        let err = p.call("saveProject", request).unwrap_err();
        assert_eq!(err.code, "permission");
        assert!(!managed.join(".flyenv").exists());
        assert_eq!(p.list()["items"], json!([]));
    }

    #[test]
    fn secondary_list_failure_reports_on_save_and_delete_but_never_reinstalls() {
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let p = Profile::new(Arc::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
            Ok(ShellStep::Ready(vec![]))
        }));
        let primary = p.data.join("bin/.flyenv.dir");
        let companion = p.data.join("bin/.flyenv-bash.dir");
        fs::create_dir_all(&companion).unwrap();
        let saved = p.call("saveProject", p.args()).unwrap();
        assert!(
            saved["directoryWarning"]
                .as_str()
                .unwrap()
                .contains("Git Bash")
        );
        assert_eq!(
            serde_json::from_str::<Value>(&fs::read_to_string(&primary).unwrap()).unwrap(),
            json!([shell::windows_path(&p.path).unwrap()])
        );
        fs::remove_dir(&companion).unwrap();
        assert_eq!(p.list()["directoryWarning"], "");
        assert!(fs::read_to_string(&companion).unwrap().ends_with('\n'));
        fs::remove_file(&companion).unwrap();
        fs::create_dir(&companion).unwrap();
        let deleted = p
            .call(
                "removeProject",
                json!({"revision":saved["revision"],"id":saved["items"][0]["id"]}),
            )
            .unwrap();
        assert!(
            deleted["directoryWarning"]
                .as_str()
                .unwrap()
                .contains("Git Bash")
        );
        assert_eq!(fs::read_to_string(&primary).unwrap(), "[]");
        fs::remove_dir(&companion).unwrap();
        assert_eq!(p.list()["directoryWarning"], "");
        assert_eq!(fs::read_to_string(companion).unwrap(), "\n");
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn cancelling_an_addition_preserves_the_optional_list_warning() {
        let finishes = Arc::new(AtomicUsize::new(0));
        let p = Profile::new(ask(Arc::default(), finishes.clone()));
        fs::create_dir_all(p.data.join("bin/.flyenv-bash.dir")).unwrap();
        let mut request = p.suspended();
        request["shellResolution"]["cancel"] = json!(true);
        let error = p.call("saveProject", request.clone()).unwrap_err();
        assert_eq!(error.code, "windows_shell_directory_warning");
        assert!(error.message.contains("Git Bash"));
        assert_eq!(p.call("saveProject", request).unwrap_err().code, "expired");
        assert_eq!(p.grants(), json!([]));
        assert_eq!(p.list()["items"], json!([]));
        assert_eq!(finishes.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn required_list_failure_prevents_bash_and_shell_setup() {
        let p = Profile::new(Arc::new(|| panic!("no script before the main list")));
        fs::create_dir_all(p.data.join("bin/.flyenv.dir")).unwrap();
        assert!(p.call("saveProject", p.args()).is_err());
        assert!(!p.data.join("bin/.flyenv-bash.dir").exists());
        assert_eq!(p.list()["items"], json!([]));
    }

    #[test]
    fn fresh_list_reads_never_create_an_unowned_windows_directory_list() {
        let profile = Profile::new(Arc::new(|| Ok(ShellStep::Ready(vec![]))));
        for _ in 0..2 {
            let list = profile.list();
            assert!(list.get("environmentError").is_none());
            assert_eq!(list["items"], json!([]));
        }
        assert!(!profile.data.join("bin/.flyenv.dir").exists());
        assert!(!profile.data.join("project-shell/directories.json").exists());
        let mut new = profile.args();
        new.as_object_mut().unwrap().remove("shellDirectory");
        assert_eq!(
            profile.call("saveProject", new).unwrap_err().code,
            "shellPermission"
        );
        assert!(!profile.data.join("bin/.flyenv.dir").exists());
        assert!(profile.list().get("environmentError").is_none());
        let saved = profile.call("saveProject", profile.args()).unwrap();
        assert_eq!(saved["items"][0]["path"], json!(profile.path));
    }
    #[test]
    fn unreadable_environment_stops_an_addition_before_either_profile_is_touched() {
        let p = Profile::new(Arc::new(|| panic!("installer must not start")));
        fs::create_dir(p.path.join(".flyenv")).unwrap();
        assert_eq!(
            p.call("saveProject", p.args()).unwrap_err().code,
            "ownership"
        );
        assert_eq!(p.list()["items"], json!([]));
        assert!(!p.data.join("project-shell/directories.json").exists());
    }
}
