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
    assert!(disk()[2].get("projectPort").is_none());
    assert_eq!(disk()[2].get("additionalProjectPorts"), Some(&Value::Null));
    let mut edit = list["items"][0].clone();
    edit["comment"] = json!("repair");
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
    assert_eq!(disk()[0]["future"], bad["future"]);
    assert_eq!(disk()[0]["projectPort"], 3000);
    assert_eq!(disk()[0]["additionalProjectPorts"], json!([4000, 5000]));
    assert_eq!(call("projects", json!({})).unwrap(), saved);
}
