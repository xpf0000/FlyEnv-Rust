//! Project list conflicts, write failure, existing files and free-edition limits.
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
fn error(app: &AppContext, op: &str, args: Value) -> String {
    app.request(&format!("node.ext.{op}"), &args.to_string())
        .unwrap_err()
        .code
        .to_string()
}
fn project(path: &Path) -> Value {
    json!({"id":"","path":path,"comment":"Project A","binVersion":"","binBin":"","binPath":"",
        "isService":true,"runCommand":"node server.js","runFile":"","commandType":"command","projectPort":3401,
        "additionalProjectPorts":[3443],"configPath":[],"logPath":[],"pidPath":"",
        "envVarType":"none","envVar":"","envFile":"","runInTerminal":false,"isSudo":false})
}

#[test]
fn revisions_bind_edits_and_removal_keeps_project_files_and_unknown_fields() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    let work = tmp.path().join("demo");
    fs::create_dir(&work).unwrap();
    fs::write(work.join("package.json"), b"{}\n").unwrap();
    let p = project(&work);
    let app = AppContext::open(home.clone()).unwrap();
    let list = call(&app, "projects", json!({}));
    let request = json!({"revision":list["revision"],"project":p});
    let saved = call(&app, "saveProject", request.clone());
    assert_eq!(error(&app, "saveProject", request), "conflict");
    let mut row = saved["items"][0].clone();
    assert!(row["id"].as_str().unwrap().len() >= 16);
    row["additionalProjectPorts"] = json!([3401]);
    assert_eq!(
        error(
            &app,
            "saveProject",
            json!({"revision":saved["revision"],"project":row})
        ),
        "argument"
    );
    let file = home.join("node/projects.json");
    let mut disk = saved["items"].clone();
    disk[0]["configPath"] = json!([{"name":"app", "path":"conf.ini", "futureEncoding":"raw"}]);
    disk[0]["futureField"] = json!({"keep":true});
    fs::write(&file, disk.to_string()).unwrap();
    let current = call(&app, "projects", json!({}));
    let mut edit = current["items"][0].clone();
    edit["comment"] = json!("changed");
    let edited = call(
        &app,
        "saveProject",
        json!({"revision":current["revision"],"project":edit}),
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&file).unwrap()).unwrap()[0]["futureField"],
        json!({"keep":true})
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&file).unwrap()).unwrap()[0]["configPath"],
        disk[0]["configPath"]
    );
    call(
        &app,
        "saveProject",
        json!({"revision":edited["revision"],"project":p}),
    );
    let current = call(&app, "projects", json!({}));
    let full = call(
        &app,
        "saveProject",
        json!({"revision":current["revision"],"project":p}),
    );
    assert_eq!(
        error(
            &app,
            "saveProject",
            json!({"revision":full["revision"],"project":p})
        ),
        "license"
    );
    assert_eq!(
        error(
            &app,
            "removeProject",
            json!({"revision":edited["revision"],"id":row["id"]})
        ),
        "conflict"
    );
    drop(app);
    let restarted = AppContext::open(home).unwrap();
    assert_eq!(call(&restarted, "projects", json!({})), full);
    let final_list = call(
        &restarted,
        "removeProject",
        json!({"revision":full["revision"],"id":row["id"]}),
    );
    assert_eq!(final_list["items"].as_array().unwrap().len(), 2);
    assert_eq!(fs::read(work.join("package.json")).unwrap(), b"{}\n");
    let before = fs::read(&file).unwrap();
    fs::write(&file, b"[").unwrap();
    assert!(restarted.request("node.ext.projects", "{}").is_err());
    assert!(
        restarted
            .request(
                "node.ext.removeProject",
                &json!({"revision":final_list["revision"],"id":"x"}).to_string()
            )
            .is_err()
    );
    assert_eq!(fs::read(&file).unwrap(), b"[");
    fs::write(file, before).unwrap();
}

#[cfg(unix)]
#[test]
fn project_metadata_does_not_follow_a_replaced_private_file() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    let external = tmp.path().join("external");
    fs::write(&external, b"[]").unwrap();
    let app = AppContext::open(home.clone()).unwrap();
    let list = call(&app, "projects", json!({}));
    let path = home.join("node/projects.json");
    fs::remove_file(&path).unwrap();
    std::os::unix::fs::symlink(&external, path).unwrap();
    assert!(
        app.request(
            "node.ext.saveProject",
            &json!({"revision":list["revision"],"project":project(tmp.path())}).to_string()
        )
        .is_err()
    );
    assert_eq!(fs::read(external).unwrap(), b"[]");
}

#[test]
fn package_drawer_reads_only_the_registered_manifest_preserving_script_order() {
    let tmp = tempfile::tempdir().unwrap();
    let app = AppContext::open(tmp.path().join("owner")).unwrap();
    let project_dir = tmp.path().join("project");
    fs::create_dir(&project_dir).unwrap();
    let list = call(&app, "projects", json!({}));
    let saved = call(
        &app,
        "saveProject",
        json!({"revision":list["revision"],"project":project(&project_dir)}),
    );
    let req = json!({"id":saved["items"][0]["id"]});
    assert_eq!(call(&app, "package", req.clone())["exists"], false);
    let package = project_dir.join("package.json");
    fs::write(&package,br#"{"scripts":{"z":"node z","a":"node a"},"dependencies":{"@scope/pkg":"1"},"devDependencies":{"@scope/pkg":"2"}}"#).unwrap();
    let contents = call(&app, "package", req.clone());
    assert_eq!(
        contents["scripts"],
        json!([{"name":"z","value":"node z"},{"name":"a","value":"node a"}])
    );
    assert_eq!(contents["dependencies"][0]["value"], "1");
    assert_eq!(contents["devDependencies"][0]["value"], "2");
    fs::write(&package, b"{bad").unwrap();
    assert_eq!(error(&app, "package", req.clone()), "packageJson");
    assert_eq!(error(&app, "package", json!({"id":"unknown"})), "missing");
    #[cfg(unix)]
    {
        let outside = tmp.path().join("unrelated");
        fs::write(&outside, b"{}").unwrap();
        fs::remove_file(&package).unwrap();
        std::os::unix::fs::symlink(outside, package).unwrap();
        assert_eq!(error(&app, "package", req), "outsideRoot");
    }
}

#[test]
fn separate_application_contexts_cannot_replace_the_same_project_revision() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("app");
    let app = AppContext::open(home.clone()).unwrap();
    let other = AppContext::open(home).unwrap();
    let first = call(&app, "projects", json!({}));
    let save = json!({"revision":first["revision"],"project":project(tmp.path())});
    assert_eq!(error(&other, "projects", json!({})), "inUse");
    assert_eq!(error(&other, "saveProject", save.clone()), "inUse");
    let saved = call(&app, "saveProject", save.clone());
    drop(app);
    assert_eq!(call(&other, "projects", json!({})), saved);
    assert_eq!(error(&other, "saveProject", save), "conflict");
}

#[cfg(target_os = "macos")]
#[test]
fn project_import_checks_the_byte_limit_without_touching_the_selected_file()
-> Result<(), Box<dyn std::error::Error>> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().canonicalize()?;
    let app = AppContext::open(root.join("data"))?;
    let path = root.join("selected.ini");
    let limit = 5 * 1024 * 1024;
    let mut content = "é".repeat(limit / 2);
    fs::write(&path, &content)?;
    assert_eq!(app.import_config_snapshot(&path)?, content);
    content.push('\n');
    fs::write(&path, &content)?;
    assert!(matches!(app.import_config_snapshot(&path), Err(error) if error.code == "size"));
    assert_eq!(fs::read(&path)?, content.as_bytes());
    Ok(())
}

#[cfg(unix)]
#[test]
fn project_files_require_registered_bindings_and_external_picker_receipts() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let data = root.join("data");
    let work = root.join("demo");
    fs::create_dir(&work).unwrap();
    let main = work.join("settings.ini");
    let external = root.join("external.ini");
    let log = work.join("events");
    fs::write(&main, b"\xef\xbb\xbfport=20\r\n").unwrap();
    fs::write(&external, "outside").unwrap();
    fs::write(&log, "hello\n").unwrap();
    let mut row = project(&work);
    row["configPath"] = json!([{"name":"","path":"settings.ini"},{"name":"external","path":external,"selectedForProject":work}]);
    row["logPath"] = json!([{"name":"file","path":"events"}]);
    let app = AppContext::open(data.clone()).unwrap();
    fn request(app: &AppContext, op: &str, args: Value) -> Value {
        serde_json::from_str(&app.request(op, &args.to_string()).unwrap()).unwrap()
    }
    let initial = call(&app, "projects", json!({}));
    let mut list = call(
        &app,
        "saveProject",
        json!({"revision":initial["revision"],"project":row}),
    );
    let id = json!({"id":list["items"][0]["id"]});
    let targets = call(&app, "projectFiles", id.clone());
    assert_eq!(targets["configs"][0]["name"], "settings.ini");
    assert_eq!(targets["logs"][0]["name"], "stdout");
    assert_eq!(targets["logs"][1]["name"], "stderr");
    let arg = |i: usize| json!({"target":targets["configs"][i]["key"]});
    let logs = |i: usize| json!({"kind":targets["logs"][i]["key"]});
    assert_eq!(
        app.request("node.configRead", &arg(1).to_string())
            .unwrap_err()
            .code,
        "permission"
    );
    assert_eq!(request(&app, "node.logs", logs(0))["exists"], false);
    let chunk = request(&app, "node.logs", logs(2));
    assert_eq!(chunk["text"], "hello\n");
    assert_eq!(
        app.log_file_for_reveal("node", targets["logs"][2]["key"].as_str().unwrap())
            .unwrap(),
        log
    );
    let doc = request(&app, "node.configRead", arg(0));
    let other = work.join("replacement");
    fs::copy(&main, &other).unwrap();
    fs::rename(other, &main).unwrap();
    let save = |revision: &Value| json!({"revision":revision,"text":"port=21\n"});
    assert_eq!(
        app.request("node.configSave", &save(&doc["revision"]).to_string())
            .unwrap_err()
            .code,
        "conflict"
    );
    let fresh = request(&app, "node.configRead", arg(0));
    request(&app, "node.configSave", save(&fresh["revision"]));
    assert_eq!(fs::read(&main).unwrap(), b"\xef\xbb\xbfport=21\r\n");
    row = list["items"][0].clone();
    let (_, receipt) = app
        .picked_project_file("node", &work, "configPath", &external)
        .unwrap();
    // Merely selecting a path does not grant a forged save or a log operation.
    let mut unauthorized = row.clone();
    unauthorized["configPath"][1]["selection"] = json!("foreign");
    list = call(
        &app,
        "saveProject",
        json!({"revision":list["revision"],"project":unauthorized}),
    );
    assert!(app.request("node.configRead", &arg(1).to_string()).is_err());
    row["configPath"][1]["selection"] = json!(receipt);
    list = call(
        &app,
        "saveProject",
        json!({"revision":list["revision"],"project":row}),
    );
    assert!(list["items"][0]["configPath"][1].get("selection").is_none());
    assert!(
        !fs::read_to_string(data.join("node/projects.json"))
            .unwrap()
            .contains(&receipt)
    );
    assert_eq!(request(&app, "node.configRead", arg(1))["text"], "outside");
    drop(app);
    let app = AppContext::open(data).unwrap();
    assert_eq!(request(&app, "node.configRead", arg(1))["text"], "outside");
    let mut row = list["items"][0].clone();
    row["configPath"].as_array_mut().unwrap().reverse();
    call(
        &app,
        "saveProject",
        json!({"revision":list["revision"],"project":row}),
    );
    assert_eq!(
        app.request("node.configRead", &arg(1).to_string())
            .unwrap_err()
            .code,
        "conflict"
    );
    fs::remove_file(&log).unwrap();
    std::os::unix::fs::symlink(&external, &log).unwrap();
    assert!(app.request("node.logClear", &logs(2).to_string()).is_err());
    fs::remove_file(&log).unwrap();
    fs::write(&log, b"rotated\n").unwrap();
    let refreshed = request(
        &app,
        "node.logs",
        json!({"kind":targets["logs"][2]["key"],"cursor":chunk["cursor"]}),
    );
    assert_eq!(refreshed["reset"], true);
    assert_eq!(refreshed["text"], "rotated\n");
    request(&app, "node.logClear", logs(2));
    assert_eq!(fs::read(log).unwrap(), b"");
    assert_eq!(fs::read_to_string(external).unwrap(), "outside");
}

#[cfg(target_os = "macos")]
#[test]
fn quick_note_preserves_process_and_full_edit_restarts_with_checked_pid() {
    let tmp = tempfile::tempdir().unwrap();
    let work = tmp.path().join("work");
    fs::create_dir(&work).unwrap();
    let app = AppContext::open(tmp.path().join("app")).unwrap();
    let original = call(&app, "projects", json!({}));
    let mut item = project(&work);
    item["runCommand"] = json!("exec /bin/sleep 30");
    let mut list = call(
        &app,
        "saveProject",
        json!({"project":item,"revision":original["revision"]}),
    );
    let id = json!({"id":list["items"][0]["id"]});
    let first = call(&app, "projectStart", id.clone());
    assert!(first["pid"].is_number());
    use std::os::unix::fs::PermissionsExt;
    let denied = work.join("denied");
    fs::write(&denied, "#!/bin/sh\nexit 1\n").unwrap();
    fs::set_permissions(&denied, fs::Permissions::from_mode(0o601)).unwrap();
    for patch in [
        json!({"commandType":"file","runFile":"denied"}),
        json!({"runCommand":"foo\0bar"}),
        json!({"isSudo":true}),
        json!({"pidPath":"../external.pid"}),
        json!({"envVarType":"specify","envVar":"FOO=bad\0value"}),
        json!({"commandType":"file","runFile":"missing"}),
    ] {
        let mut row = list["items"][0].clone();
        row.as_object_mut()
            .unwrap()
            .extend(patch.as_object().unwrap().clone());
        let args = json!({"revision":list["revision"],"project":row,"fullEdit":true});
        assert!(
            app.request("node.ext.saveProject", &args.to_string())
                .is_err()
        );
        assert_eq!(call(&app, "projects", json!({})), list);
        let state = &call(&app, "projectStatuses", json!({}))[0];
        assert_eq!(state["state"], "running");
        assert_eq!(state["pid"], first["pid"]);
    }
    for (key, value) in [
        ("comment", json!("only a note")),
        ("projectPort", json!(3502)),
    ] {
        let mut row = list["items"][0].clone();
        row[key] = value.clone();
        list = call(
            &app,
            "saveProject",
            json!({"revision":list["revision"],"project":row}),
        );
        assert_eq!(list["items"][0][key], value);
        let state = &call(&app, "projectStatuses", json!({}))[0];
        assert_eq!(state["state"], "running");
        assert_eq!(state["pid"] == first["pid"], key == "comment");
    }
    let previous = call(&app, "projectStatuses", json!({}))[0]["pid"].clone();
    let mut row = list["items"][0].clone();
    row["comment"] = json!("full note");
    list = call(
        &app,
        "saveProject",
        json!({"revision":list["revision"],"project":row,"fullEdit":true}),
    );
    let restarted = call(&app, "projectStatuses", json!({}))[0]["pid"].clone();
    assert!(restarted.is_number() && restarted != previous);
    let mut row = list["items"][0].clone();
    row["pidPath"] = json!("owned.pid");
    row["runCommand"] = json!("echo $$ > owned.pid; exec /bin/sleep 30");
    call(
        &app,
        "saveProject",
        json!({"revision":list["revision"],"project":row,"fullEdit":true}),
    );
    let running = call(&app, "projectStatuses", json!({}))[0].clone();
    assert_eq!(running["state"], "running", "{running}");
    assert_eq!(
        fs::read_to_string(work.join("owned.pid")).unwrap().trim(),
        running["pid"].to_string()
    );
    call(&app, "projectStop", id);
}
