use super::*;
use flyenv_shared::managed::ManagedDirectory;
use serde_json::{Value, json};
use std::fs;

struct Fixture;

impl ProjectRuntime for Fixture {
    fn known(&self, _: &Path) -> Result<(String, PathBuf)> {
        Err(Error::new("fixture", "No installed runtime"))
    }
    fn verify<'a>(&self, _: &'a LanguageProject) -> Result<&'a Path> {
        Err(Error::new("fixture", "No selected runtime"))
    }
}

fn project(path: &Path, id: &str) -> Value {
    json!({"id":id,"path":path,"comment":"","binVersion":"","binBin":"","binPath":"",
        "isService":true,"runCommand":"true","runFile":"","commandType":"command","projectPort":3000,
        "configPath":[],"logPath":[],"pidPath":"","envVarType":"none","envVar":"","envFile":"",
        "runInTerminal":false,"isSudo":false})
}

#[test]
fn invalid_stored_numbers_have_no_port_and_do_not_relax_request_types() {
    let decode = |row| {
        Snapshot {
            runtime: None,
            revision: String::new(),
            rows: vec![row],
        }
        .result()
    };
    let base = project(Path::new("/"), "demo");
    for invalid in [
        json!("3000"),
        json!(-1),
        json!(1.5),
        json!(65536),
        json!(4294967296u64),
        Value::Null,
        json!(false),
        json!({}),
        json!([]),
    ] {
        let mut row = base.clone();
        row["projectPort"] = invalid.clone();
        row["additionalProjectPorts"] = json!([1, invalid, 65535]);
        let view = decode(row.clone()).unwrap().items.remove(0);
        assert_eq!(view.project_port, 0);
        assert_eq!(view.additional_project_ports, [1, 0, 65535]);
        // A number like 65536 fits u32 but is rejected at service validation.
        if let Ok(mut save) = serde_json::from_value::<Save>(json!({"revision":"r","project":row}))
        {
            assert_eq!(save.project.validate().unwrap_err().code, "argument");
        }
    }
    for malformed in [Value::Null, json!("4000"), json!(4000), json!({})] {
        let mut row = base.clone();
        row["additionalProjectPorts"] = malformed;
        assert_eq!(decode(row).unwrap().items[0].additional_project_ports, [0]);
    }
    let mut missing = base;
    missing.as_object_mut().unwrap().remove("projectPort");
    let view = decode(missing.clone()).unwrap().items.remove(0);
    assert_eq!(view.project_port, 0);
    assert!(view.additional_project_ports.is_empty());
    assert!(serde_json::from_value::<Save>(json!({"revision":"r","project":missing})).is_err());
    missing["commandType"] = json!("unknown");
    assert!(decode(missing).is_err());
}

#[test]
fn damaged_ports_retain_the_full_editor_and_quick_edit_text_only_in_the_view() {
    let row = |id: &str, primary: Value, extra: Value| {
        let mut item = project(Path::new("/"), id);
        item["projectPort"] = primary;
        item["additionalProjectPorts"] = extra;
        item
    };
    let list = Snapshot {
        runtime: None,
        revision: "r".into(),
        rows: vec![
            project(Path::new("/"), "valid"),
            row(
                "mixed",
                json!("3000"),
                json!([4000, "5000", -1, 1.5, null, {"k":1}]),
            ),
            row("invalidContainer", Value::Null, json!("4000")),
            row("duplicate", json!(3000), json!([3000])),
            row("object", json!({"a":true}), json!([])),
            row("array", json!([3000, null, "abc"]), json!([])),
        ],
    }
    .result()
    .unwrap();
    let encoded = serde_json::to_value(list).unwrap();
    assert_eq!(
        encoded["portInputs"],
        json!([
            {"id":"mixed","primary":"\"3000\"","quickPrimary":"3000",
             "additional":["4000","\"5000\"","-1","1.5","null","{\"k\":1}"]},
            {"id":"invalidContainer","primary":"null","quickPrimary":"","additional":null},
            {"id":"duplicate","primary":"3000","quickPrimary":"3000","additional":["3000"]},
            {"id":"object","primary":"{\"a\":true}","quickPrimary":"[object Object]","additional":[]},
            {"id":"array","primary":"[3000,null,\"abc\"]","quickPrimary":"3000,,abc","additional":[]}
        ])
    );
    assert_eq!(encoded["items"][1]["projectPort"], 0);
    assert!(encoded["items"][1].get("portInputs").is_none());
}

#[test]
fn only_explicit_service_port_repair_changes_the_stored_values() {
    let temp = tempfile::tempdir().unwrap();
    let module = LanguageProjects::new(ManagedDirectory::open(temp.path(), "fixture").unwrap());
    let file = module.project_file().unwrap();
    let call = |op: &str, input: Value| -> Result<Value> {
        let action = module
            .operations(&Fixture)
            .into_iter()
            .find(|a| a.name == op)
            .unwrap();
        Ok(serde_json::from_str(&action.invoke(&input.to_string())?).unwrap())
    };
    let disk = || serde_json::from_slice::<Value>(&fs::read(&file).unwrap()).unwrap();
    let good = project(module.root(), "good");
    let mut bad = project(module.root(), "bad");
    bad["projectPort"] = json!("3000");
    bad["additionalProjectPorts"] = json!([4000, "5000"]);
    bad["runInTerminal"] = json!(true);
    bad["future"] = json!({"keep":true});
    let mut hidden = project(module.root(), "hidden");
    hidden["isService"] = json!(false);
    hidden.as_object_mut().unwrap().remove("projectPort");
    hidden["additionalProjectPorts"] = Value::Null;
    let original = json!([good, bad, hidden]).to_string();
    fs::write(&file, &original).unwrap();
    let first = call("projects", json!({})).unwrap();
    assert_eq!(first["items"][0]["projectPort"], 3000);
    assert_eq!(first["items"][1]["projectPort"], 0);
    assert_eq!(
        first["portInputs"][1],
        json!({"id":"hidden","primary":"","quickPrimary":"","additional":null})
    );
    assert_eq!(
        first["items"][1]["additionalProjectPorts"],
        json!([4000, 0])
    );
    assert_eq!(call("groupProjects", json!({})).unwrap()[1]["port"], 0);
    assert!(call("projectFiles", json!({"id":"bad"})).is_ok());
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    let mut list = call(
        "moveProject",
        json!({"revision":first["revision"],"id":"bad","index":0}),
    )
    .unwrap();
    assert_eq!(disk(), json!([bad, good, hidden]));
    let save = |list: &Value, row: &Value| {
        call(
            "saveProject",
            json!({"revision":list["revision"],"project":row}),
        )
    };
    for index in [1, 2] {
        let mut row = list["items"][index].clone();
        row["comment"] = json!("edited");
        list = save(&list, &row).unwrap();
    }
    assert_eq!(disk()[0], bad);
    assert!(disk()[1].get("additionalProjectPorts").is_none());
    assert!(disk()[2].get("projectPort").is_none());
    assert_eq!(disk()[2].get("additionalProjectPorts"), Some(&Value::Null));
    let mut edit = list["items"][0].clone();
    edit["comment"] = json!("repair");
    assert_eq!(
        call(
            "saveProject",
            json!({"revision":list["revision"], "project":good,"portInputs":[]})
        )
        .unwrap_err()
        .code,
        "argument"
    );
    for (key, value) in [
        ("projectPort", json!("3000")),
        ("additionalProjectPorts", json!([4000, "5000"])),
    ] {
        let mut input = good.clone();
        input[key] = value;
        assert_eq!(save(&list, &input).unwrap_err().code, "argument");
    }
    assert_eq!(save(&list, &edit).unwrap_err().code, "argument");
    edit["projectPort"] = json!(3000);
    assert_eq!(save(&list, &edit).unwrap_err().code, "argument");
    assert_eq!(disk()[0], bad);
    edit["additionalProjectPorts"] = json!([4000, 5000]);
    assert_eq!(save(&first, &edit).unwrap_err().code, "conflict");
    let saved = save(&list, &edit).unwrap();
    assert_eq!(saved["items"][0], edit);
    assert_eq!(saved["portInputs"].as_array().unwrap().len(), 1);
    assert_eq!(saved["portInputs"][0]["id"], "hidden");
    assert_eq!(disk()[0]["future"], bad["future"]);
    assert_eq!(disk()[0]["projectPort"], 3000);
    assert_eq!(disk()[0]["additionalProjectPorts"], json!([4000, 5000]));
    assert_eq!(call("projects", json!({})).unwrap(), saved);
    let mut older = saved["items"][1].clone();
    older["additionalProjectPorts"] = json!([4040]);
    let added = save(&saved, &older).unwrap();
    assert_eq!(disk()[1]["additionalProjectPorts"], json!([4040]));
    older["additionalProjectPorts"] = json!([]);
    let cleared = save(&added, &older).unwrap();
    assert_eq!(disk()[1]["additionalProjectPorts"], json!([]));
    let mut repair = cleared["items"][2].clone();
    repair["isService"] = json!(true);
    repair["projectPort"] = json!(6060);
    assert_eq!(save(&cleared, &repair).unwrap_err().code, "argument");
    assert_eq!(disk()[2].get("additionalProjectPorts"), Some(&Value::Null));
    repair["additionalProjectPorts"] = json!([]);
    let healthy = save(&cleared, &repair).unwrap();
    assert_eq!(healthy["portInputs"], json!([]));
    assert_eq!(disk()[2]["additionalProjectPorts"], json!([]));
}

#[test]
fn whole_json_numbers_keep_their_links_and_edit_as_decimal_integers() {
    let mut row = project(Path::new("/"), "decimal");
    row["projectPort"] = serde_json::from_str("3e3").unwrap();
    row["additionalProjectPorts"] = serde_json::from_str("[4000.0,5001.5]").unwrap();
    let (saved, inputs) = LanguageProject::from_stored(row.clone()).unwrap();
    assert_eq!(saved.project_port, 3000);
    assert_eq!(saved.additional_project_ports, [4000, 0]);
    let inputs = inputs.unwrap();
    assert_eq!(inputs.primary, "3000");
    assert_eq!(inputs.quick_primary, "3000");
    assert_eq!(inputs.additional.unwrap(), ["4000", "5001.5"]);

    row["additionalProjectPorts"] = serde_json::from_str("[4000.0,6.5535e4]").unwrap();
    let (saved, inputs) = LanguageProject::from_stored(row.clone()).unwrap();
    assert_eq!(saved.additional_project_ports, [4000, 65535]);
    assert!(inputs.is_none());
    assert!(serde_json::from_value::<Save>(json!({"revision":"r","project":row})).is_err());
}

#[cfg(target_os = "macos")]
#[test]
fn partial_runtime_records_get_display_defaults_without_relaxing_saves_or_rewriting_other_fields() {
    let temp = tempfile::tempdir().unwrap();
    let owner = || ManagedDirectory::open(temp.path(), "fixture").unwrap();
    let module = LanguageProjects::new(owner()).with_runtime_defaults();
    let file = module.project_file().unwrap();
    let original = json!([
        {"typeFlag":"fixture","path":module.root(),"comment":"before","future":{"keep":true}},
        {"typeFlag":"fixture","id":"fixed","path":module.root(),"projectPort":null,"isService":true,"runInTerminal":true},
        {"id":"unmarked","path":module.root()},
        {"id":"","typeFlag":"fixture","path":module.root(),"comment":"another"}
    ]);
    let raw = original.to_string();
    fs::write(&file, &raw).unwrap();
    let call = |op: &str, input: Value| -> Result<Value> {
        let action = module
            .operations(&Fixture)
            .into_iter()
            .find(|a| a.name == op)
            .unwrap();
        Ok(serde_json::from_str(&action.invoke(&input.to_string())?).unwrap())
    };
    let initial = call("projects", json!({})).unwrap();
    let first = &initial["items"][0];
    let id = first["id"].as_str().unwrap();
    assert!(valid_project_id(id));
    assert_ne!(first["id"], initial["items"][3]["id"]);
    assert_eq!(first["projectPort"], 3000);
    assert_eq!(first["isService"], false);
    assert_eq!(first["commandType"], "command");
    assert_eq!(first["envVarType"], "none");
    assert_eq!(first["configPath"], json!([]));
    assert_eq!(first["logPath"], json!([]));
    assert_eq!(initial["items"][1]["projectPort"], 0);
    assert_eq!(initial["items"][1]["runInTerminal"], false);
    assert_eq!(initial["items"][2]["projectPort"], 0);
    assert_eq!(module.project_directory(id).unwrap(), module.root());
    assert_eq!(initial, call("projects", json!({})).unwrap());
    assert_eq!(fs::read_to_string(&file).unwrap(), raw);
    let moved = call(
        "moveProject",
        json!({"revision":initial["revision"],"id":id,"index":2}),
    )
    .unwrap();
    assert_eq!(moved["items"][2]["id"], id);
    let disk: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(disk[0], original[1]);
    assert_eq!(disk[1], original[2]);
    assert_eq!(disk[2]["future"], original[0]["future"]);
    assert!(disk[2].get("commandType").is_none());
    assert!(serde_json::from_value::<Save>(json!({"revision":"r","project":disk[2]})).is_err());
    let mut bad = original.clone();
    bad[0]["commandType"] = json!("unknown");
    fs::write(&file, bad.to_string()).unwrap();
    assert!(call("projects", json!({})).is_err());
    bad[0] = original[0].clone();
    bad[0]["id"] = json!("fixed");
    fs::write(&file, bad.to_string()).unwrap();
    assert!(call("projects", json!({})).is_err());
}
