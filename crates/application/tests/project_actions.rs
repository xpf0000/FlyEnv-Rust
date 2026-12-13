//! Exercise ordering through actual project routes on registered language modules.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{fs, path::Path};
fn call(app: &AppContext, op: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(&format!("node.ext.{op}"), &args.to_string())
            .unwrap(),
    )
    .unwrap()
}
fn project(dir: &Path, name: &str) -> Value {
    json!({"id":"","comment":name,"path":dir,"binBin":"","binVersion":"","binPath":"",
        "isService":true,"commandType":"command","runCommand":"exec /bin/sleep 45","runFile":"",
        "projectPort":3000,"additionalProjectPorts":[3010],"configPath":[],"logPath":[],
        "pidPath":"","isSudo":false,"envVarType":"none","envVar":"","envFile":"","runInTerminal":false})
}
#[test]
fn move_full_list_by_identity_does_not_touch_any_running_service() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let home = root.join("app");
    let app = AppContext::open(home.clone()).unwrap();
    let mut list = call(&app, "projects", json!({}));
    for name in ["one", "two", "three"] {
        list = call(
            &app,
            "saveProject",
            json!({"revision":list["revision"],"project":project(&root,name)}),
        );
    }
    let file = home.join("node/projects.json");
    let mut disk = list["items"].clone();
    disk[2]["opaque"] = json!({"keep":"private"});
    disk[1]["flag"] = json!(false);
    fs::write(&file, disk.to_string()).unwrap();
    list = call(&app, "projects", json!({}));
    let first = &disk[0]["id"];
    let last = &disk[2]["id"];
    let first_run = call(&app, "projectStart", json!({"id":first}));
    let last_run = call(&app, "projectStart", json!({"id":last}));
    let before = call(&app, "projectStatuses", json!({}));
    assert_eq!(before.as_array().unwrap().len(), 2);
    assert_eq!(first_run["state"], "running");
    assert_eq!(last_run["state"], "running");
    let noop = json!({"id":last,"revision":list["revision"],"index":2});
    assert_eq!(call(&app, "moveProject", noop), list);
    assert_eq!(fs::read_to_string(&file).unwrap(), disk.to_string());
    for args in [
        json!({"id":"missing","revision":list["revision"],"index":1}),
        json!({"id":last,"revision":list["revision"],"index":3}),
        json!({"id":last,"revision":list["revision"],"index":-1}),
        json!({"id":last,"revision":list["revision"],"index":0,"path":root}),
    ] {
        assert!(
            app.request("node.ext.moveProject", &args.to_string())
                .is_err()
        );
    }
    let to_top = json!({"id":last,"revision":list["revision"],"index":0});
    let moved = call(&app, "moveProject", to_top.clone());
    assert_eq!(moved["items"][0]["id"], *last);
    assert_eq!(moved["items"][1]["id"], *first);
    assert_eq!(
        app.request("node.ext.moveProject", &to_top.to_string())
            .unwrap_err()
            .code,
        "conflict"
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&file).unwrap()).unwrap(),
        json!([disk[2], disk[0], disk[1]])
    );
    let down = call(
        &app,
        "moveProject",
        json!({"id":last,"revision":moved["revision"],"index":1}),
    );
    assert_eq!(down["items"][0]["id"], *first);
    assert_eq!(down["items"][1]["id"], *last);
    assert_eq!(call(&app, "projectStatuses", json!({})), before);
    app.shutdown().unwrap();
    drop(app);
    let reopened = AppContext::open(home).unwrap();
    assert_eq!(call(&reopened, "projects", json!({})), down);
}

#[path = "fixtures/project_opener.rs"]
mod project_opener;
use flyenv_core::language_projects::ProjectEditor;
use std::sync::{Arc, Mutex};

fn registered(app: &AppContext, path: &Path) -> Value {
    let current: Value =
        serde_json::from_str(&app.request("fixture.ext.projects", "{}").unwrap()).unwrap();
    let body = json!({"project":project(path,"test"),"revision":current["revision"]});
    let saved: Value = serde_json::from_str(
        &app.request("fixture.ext.saveProject", &body.to_string())
            .unwrap(),
    )
    .unwrap();
    json!({"id":saved["items"][0]["id"],"revision":saved["revision"],"target":"Finder"})
}
#[test]
fn directory_terminal_and_editors_receive_only_the_registered_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let path = root.join("中文 'dir' ?x=#&% $(false)");
    fs::create_dir(&path).unwrap();
    let commands = Arc::new(Mutex::new(Vec::new()));
    let sink = commands.clone();
    let app = project_opener::app(&root.join("data"), None, move |cmd| {
        assert_eq!(cmd.get_program(), "/usr/bin/open");
        sink.lock().unwrap().push(
            cmd.get_args()
                .map(|s| s.to_str().unwrap().to_string())
                .collect::<Vec<_>>(),
        );
        Ok(())
    });
    let mut args = registered(&app, &path);
    let route = "fixture.ext.openProject";
    for (target, bundle) in [
        ("Finder", "com.apple.finder"),
        ("Terminal", "com.apple.Terminal"),
    ] {
        args["target"] = json!(target);
        assert_eq!(app.request(route, &args.to_string()).unwrap(), "true");
        assert_eq!(
            commands.lock().unwrap().pop().unwrap(),
            ["-b", bundle, path.to_str().unwrap()]
        );
    }
    for (target, scheme) in [
        ("VSCode", "vscode://file/"),
        ("PhpStorm", "phpstorm://open?file="),
        ("WebStorm", "webstorm://open?file="),
        ("Sublime", "subl://open?url=file://"),
    ] {
        args["target"] = json!(target);
        assert_eq!(app.request(route, &args.to_string()).unwrap(), "true");
        let recorded = commands.lock().unwrap().pop().unwrap();
        assert_eq!(recorded.len(), 1);
        assert!(recorded[0].starts_with(&format!("{scheme}%2F")));
        assert!(
            recorded[0].ends_with("%2F%E4%B8%AD%E6%96%87%20'dir'%20%3Fx%3D%23%26%25%20%24(false)"),
            "{recorded:?}"
        );
    }
    for (key, value) in [
        ("path", "/tmp"),
        ("command", "echo unsafe"),
        ("id", "unregistered"),
        ("revision", "old"),
        ("target", "IntelliJ"),
        ("target", "PowerShell"),
        ("target", "GoLand"),
        ("target", "/bin/sh"),
        ("target", "Terminal --args"),
    ] {
        let mut bad = args.clone();
        bad[key] = json!(value);
        assert!(app.request(route, &bad.to_string()).is_err());
    }
    let moved = root.join("moved");
    fs::rename(&path, &moved).unwrap();
    assert!(app.request(route, &args.to_string()).is_err());
    std::os::unix::fs::symlink(moved, &path).unwrap();
    assert!(app.request(route, &args.to_string()).is_err());
    assert!(commands.lock().unwrap().is_empty());
}
#[test]
fn editor_extension_comes_from_the_provider_and_dispatch_errors_propagate() {
    use ProjectEditor::*;
    for (editor, target, scheme) in [
        (IntelliJ, "IntelliJ", "idea"),
        (GoLand, "GoLand", "goland"),
        (PyCharm, "PyCharm", "pycharm"),
        (RubyMine, "RubyMine", "rubymine"),
        (RustRover, "RustRover", "rustrover"),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let app = project_opener::app(&root.join("data"), Some(editor), move |cmd| {
            let arg = cmd.get_args().next().unwrap().to_str().unwrap();
            assert!(arg.starts_with(&format!("{scheme}://open?file=%2F")));
            Err(flyenv_shared::Error::new("open", "No handler"))
        });
        let mut args = registered(&app, &root);
        args["target"] = json!(target);
        assert_eq!(
            app.request("fixture.ext.openProject", &args.to_string())
                .unwrap_err()
                .code,
            "open"
        );
        args["target"] = json!(if target == "GoLand" {
            "IntelliJ"
        } else {
            "GoLand"
        });
        assert_eq!(
            app.request("fixture.ext.openProject", &args.to_string())
                .unwrap_err()
                .code,
            "argument"
        );
    }
}

#[test]
fn project_environment_is_one_existing_file_for_each_language() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let app = AppContext::open(root.join("data")).unwrap();
    for module in [
        "node", "bun", "deno", "python", "java", "golang", "ruby", "perl", "erlang", "zig",
        "dotnet",
    ] {
        let work = root.join(format!("{module} 项目"));
        fs::create_dir(&work).unwrap();
        let path = work.join(".flyenv");
        let request = |op: &str, args: Value| -> Value {
            serde_json::from_str(
                &app.request(&format!("{module}.{op}"), &args.to_string())
                    .unwrap(),
            )
            .unwrap()
        };
        let mut row = project(&work, module);
        row["isService"] = json!(module == "bun");
        row["envFile"] = json!("values.env");
        fs::write(work.join("values.env"), "untouched").unwrap();
        let list = request("ext.projects", json!({}));
        let saved = request(
            "ext.saveProject",
            json!({"revision":list["revision"],"project":row}),
        );
        let id = json!({"id":saved["items"][0]["id"]});
        let files = request("ext.projectFiles", id.clone());
        assert_eq!(files["configs"], json!([]));
        assert_eq!(files["logs"].as_array().unwrap().len(), 2);
        assert_eq!(
            files["environment"].as_array().map(Vec::len),
            Some(1),
            "{module}"
        );
        let item = &files["environment"][0];
        assert_eq!(item["name"], ".flyenv");
        assert_eq!(item["path"], json!(path));
        let key = item["key"].as_str().unwrap();
        let target = json!({"target":key});
        assert_eq!(fs::read(&path).unwrap(), b"");
        assert!(saved.get("environmentError").is_none());
        fs::remove_file(&path).unwrap();
        let reveal = || app.config_file_for_reveal_target(module, Some(key));
        assert_eq!(reveal().unwrap_err().code, "missing");
        assert_eq!(
            app.request(&format!("{module}.configRead"), &target.to_string())
                .unwrap_err()
                .code,
            "missing"
        );
        assert!(!path.exists());
        fs::write(&path, "").unwrap();
        let empty = request("configRead", target.clone());
        assert_eq!(empty["text"], "");
        assert_eq!(reveal().unwrap(), path);
        let running = (module == "bun").then(|| request("ext.projectStart", id.clone()));
        let text = format!("export NAME='{module}'\n# comment\n");
        let saved = request(
            "configSave",
            json!({"text":text,"revision":empty["revision"]}),
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
        assert_eq!(request("configRead", target), saved);
        assert_eq!(
            fs::read_to_string(work.join("values.env")).unwrap(),
            "untouched"
        );
        if let Some(before) = running {
            assert_eq!(before["state"], "running");
            assert_eq!(request("ext.projectStatuses", json!({}))[0], before);
            request("ext.projectStop", id);
        }
    }
}

#[test]
fn project_environment_rejects_forged_paths_links_and_stale_revisions() {
    use std::os::unix::fs::symlink;

    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let data = root.join("data");
    let work = root.join("work");
    let other = root.join("other");
    for dir in [&work, &other] {
        fs::create_dir(dir).unwrap();
    }
    let path = work.join(".flyenv");
    let outside = other.join(".flyenv");
    fs::write(&outside, "keep").unwrap();
    let app = AppContext::open(data.clone()).unwrap();
    let initial = call(&app, "projects", json!({}));
    let saved = call(
        &app,
        "saveProject",
        json!({"revision":initial["revision"],"project":project(&work,"demo")}),
    );
    let id = &saved["items"][0]["id"];
    let files = call(&app, "projectFiles", json!({"id":id}));
    let key = files["environment"][0]["key"].as_str().unwrap();
    let read = |target: &str| app.request("node.configRead", &json!({"target":target}).to_string());
    let save = |revision: &Value| {
        app.request(
            "node.configSave",
            &json!({"text":"edited","revision":revision}).to_string(),
        )
    };
    let reveal = || app.config_file_for_reveal_target("node", Some(key));
    let forged = |index: usize, file: &Path| json!([id, "environment", index, file]).to_string();

    fs::write(&path, b"original").unwrap();
    assert_eq!(read(&forged(1, &path)).unwrap_err().code, "argument");
    assert_eq!(read(&forged(0, &outside)).unwrap_err().code, "conflict");
    assert!(
        app.picked_project_file("node", &work, "environment", &outside)
            .is_err()
    );
    for route in ["node.logs", "node.logClear"] {
        assert_eq!(
            app.request(route, &json!({"kind":key}).to_string())
                .unwrap_err()
                .code,
            "argument"
        );
    }
    let original: Value = serde_json::from_str(&read(key).unwrap()).unwrap();
    let revision = &original["revision"];
    fs::write(&path, "external").unwrap();
    assert_eq!(save(revision).unwrap_err().code, "conflict");
    assert_eq!(fs::read_to_string(&path).unwrap(), "external");
    // Equal content alone cannot authorize overwriting a replacement inode.
    fs::write(work.join("new"), "original").unwrap();
    fs::rename(work.join("new"), &path).unwrap();
    assert_eq!(save(revision).unwrap_err().code, "conflict");
    fs::write(&path, [0x80]).unwrap();
    assert_eq!(read(key).unwrap_err().code, "encoding");
    assert_eq!(save(revision).unwrap_err().code, "encoding");
    assert_eq!(fs::read(&path).unwrap(), [0x80]);
    fs::remove_file(&path).unwrap();
    assert_eq!(save(revision).unwrap_err().code, "missing");
    assert!(!path.exists());

    for link in [&outside, &other.join("missing")] {
        symlink(link, &path).unwrap();
        assert_eq!(read(key).unwrap_err().code, "ownership");
        assert_eq!(save(revision).unwrap_err().code, "ownership");
        assert_eq!(reveal().unwrap_err().code, "ownership");
        fs::remove_file(&path).unwrap();
    }
    fs::hard_link(&outside, &path).unwrap();
    assert_eq!(reveal().unwrap_err().code, "ownership");
    assert_eq!(save(revision).unwrap_err().code, "ownership");
    fs::remove_file(&path).unwrap();
    fs::remove_dir(&work).unwrap();
    symlink(&other, &work).unwrap();
    assert_eq!(read(key).unwrap_err().code, "ownership");
    fs::remove_file(&work).unwrap();
    fs::create_dir(&work).unwrap();

    let mut edited = saved["items"][0].clone();
    edited["path"] = json!(data);
    let result = call(
        &app,
        "saveProject",
        json!({"revision":saved["revision"],"project":edited}),
    );
    assert!(result["environmentError"].is_string());
    assert_eq!(read(key).unwrap_err().code, "conflict");
    assert_eq!(save(revision).unwrap_err().code, "conflict");
    assert_eq!(reveal().unwrap_err().code, "conflict");
    let protected = call(&app, "projectFiles", json!({"id":id}));
    assert_eq!(
        read(protected["environment"][0]["key"].as_str().unwrap())
            .unwrap_err()
            .code,
        "permission"
    );
    assert_eq!(fs::read_to_string(&outside).unwrap(), "keep");
    assert!(!data.join(".flyenv").exists());
}
