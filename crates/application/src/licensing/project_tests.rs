//! Project registration through the real composition with a synthetic signing fixture.
use super::{Authority, DIRECTORY, RECORD, verify};
use crate::AppContext;
use flyenv_shared::{Error, Result};
use serde_json::{Value, json};
use std::{fs, path::Path, sync::Arc};

const PROOF: &str = include_str!("../../tests/fixtures/license/synthetic-code.txt");
const MODULES: [&str; 12] = [
    "node", "python", "golang", "java", "bun", "deno", "ruby", "perl", "erlang", "zig", "dotnet",
    "rust",
];

fn open(root: &Path) -> Result<AppContext> {
    let authority =
        Authority::with_verifier(root, || Some("test-machine-only".into()), verify::synthetic);
    AppContext::open_with_license(root.into(), Arc::new(authority))
}

fn call(app: &AppContext, route: &str, body: Value) -> Result<Value> {
    let response = app.request(route, &body.to_string())?;
    serde_json::from_str(&response).map_err(|err| Error::new("json", err))
}

fn list(app: &AppContext, module: &str) -> Result<Value> {
    call(app, &format!("{module}.ext.projects"), json!({}))
}

fn save(app: &AppContext, module: &str, list: &Value, project: &Value) -> Result<Value> {
    call(
        app,
        &format!("{module}.ext.saveProject"),
        json!({
            "revision": list["revision"], "project":project,
        }),
    )
}

fn draft(work: &Path) -> Value {
    json!({"id":"","path":work,"comment":"sample","isService":false,
        "binVersion":"","binBin":"","binPath":"","runCommand":"echo fixture",
        "runFile":"","commandType":"command","projectPort":3200,
        "configPath":[],"logPath":[],"pidPath":"","isSudo":false,
        "envVarType":"none","envVar":"","envFile":"","runInTerminal":false})
}

fn first_three(app: &AppContext, module: &str, project: &Value) -> Result<Value> {
    let mut data = list(app, module)?;
    assert_eq!(data["items"], json!([]));
    for n in 1..=3 {
        let mut row = project.clone();
        row["isService"] = json!(n == 1);
        data = save(app, module, &data, &row)?;
        assert_eq!(data["items"].as_array().map(Vec::len), Some(n));
    }
    Ok(data)
}

#[test]
fn each_language_rechecks_the_license_only_when_adding_beyond_three() -> Result<()> {
    let root = tempfile::tempdir()?;
    let work = tempfile::tempdir()?;
    let project = draft(work.path());
    let app = open(root.path())?;
    for module in MODULES {
        let data = first_three(&app, module, &project)?;
        assert_eq!(
            save(&app, module, &data, &project).unwrap_err().code,
            "license"
        );
        assert_eq!(list(&app, module)?, data);
    }
    assert!(!root.path().join(DIRECTORY).exists());
    assert_eq!(
        call(
            &app,
            "settings.activateOfflineLicense",
            json!({"code":PROOF.trim()})
        )?,
        "active"
    );
    for module in MODULES {
        let data = list(&app, module)?;
        let added = save(&app, module, &data, &project)?;
        assert_eq!(added["items"].as_array().unwrap().len(), 4);
        assert_eq!(
            save(&app, module, &data, &project).unwrap_err().code,
            "conflict"
        );
    }
    drop(app);

    let app = open(root.path())?;
    let data = list(&app, "node")?;
    assert_eq!(data["items"].as_array().unwrap().len(), 4);
    assert_eq!(call(&app, "settings.licenseStatus", json!({}))?, "active");
    let after = save(&app, "node", &data, &project)?;
    assert_eq!(after["items"].as_array().unwrap().len(), 5);
    // Lose the proof between opening an add form and submitting it.
    let record = root.path().join(DIRECTORY).join(RECORD);
    fs::write(&record, b"{}")?;
    assert_eq!(
        save(&app, "node", &after, &project).unwrap_err().code,
        "license"
    );
    assert_eq!(list(&app, "node")?, after);
    fs::remove_file(record)?;
    for module in MODULES {
        let data = list(&app, module)?;
        let total = if module == "node" { 5 } else { 4 };
        assert_eq!(data["items"].as_array().unwrap().len(), total);
        let mut edit = data["items"][0].clone();
        edit["comment"] = json!("edited");
        edit["isService"] = json!(true);
        let edited = save(&app, module, &data, &edit)?;
        let mut rows = call(
            &app,
            &format!("{module}.ext.moveProject"),
            json!({"revision":edited["revision"],"id":edit["id"],"index":1}),
        )?;
        assert_eq!(rows["items"][1]["comment"], "edited");
        for count in (3..=total).rev() {
            assert_eq!(rows["items"].as_array().unwrap().len(), count);
            assert_eq!(
                save(&app, module, &rows, &project).unwrap_err().code,
                "license"
            );
            rows = call(
                &app,
                &format!("{module}.ext.removeProject"),
                json!({"revision":rows["revision"],"id":rows["items"][0]["id"]}),
            )?;
        }
        let added = save(&app, module, &rows, &project)?;
        assert_eq!(added["items"].as_array().unwrap().len(), 3);
    }
    assert_eq!(work.path().read_dir()?.count(), 1);
    assert_eq!(fs::read(work.path().join(".flyenv"))?, b"");
    Ok(())
}

#[test]
fn broken_license_storage_affects_only_new_registrations_over_the_limit() -> Result<()> {
    let root = tempfile::tempdir()?;
    let work = tempfile::tempdir()?;
    let project = draft(work.path());
    let dir = root.path().join(DIRECTORY);
    fs::create_dir(&dir)?;
    fs::write(dir.join("unowned"), b"keep")?;
    let app = open(root.path())?;
    let data = first_three(&app, "node", &project)?;
    let mut row = data["items"][0].clone();
    row["comment"] = json!("ok");
    let data = save(&app, "node", &data, &row)?;
    fs::remove_file(work.path().join(".flyenv"))?;
    assert_eq!(
        save(&app, "node", &data, &project).unwrap_err().code,
        "ownership"
    );
    assert_eq!(
        call(
            &app,
            "node.ext.saveProject",
            json!({"revision":data["revision"],"project":project,"active":true})
        )
        .unwrap_err()
        .code,
        "argument"
    );
    assert_eq!(list(&app, "node")?, data);
    assert_eq!(fs::read(dir.join("unowned"))?, b"keep");
    assert!(!work.path().join(".flyenv").exists());
    Ok(())
}
