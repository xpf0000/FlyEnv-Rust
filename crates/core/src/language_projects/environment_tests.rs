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
