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
