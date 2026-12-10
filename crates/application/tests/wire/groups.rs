use flyenv_application::AppContext;
use flyenv_module_api::module::SoftwareModule;
use serde_json::{Value, json};

pub(super) fn samples(app: &AppContext) -> Value {
    let mut operations = serde_json::Map::new();
    let mut call = |name: &str, args: Value| -> Value {
        let result: Value = serde_json::from_str(
            &app.request(&format!("startup-group.ext.{name}"), &args.to_string())
                .unwrap(),
        )
        .unwrap();
        operations.insert(name.to_owned(), json!({"args":args,"result":result}));
        result
    };
    let empty = call("groups", json!({}));
    let saved = call(
        "saveGroup",
        json!({"revision":empty["revision"],"draft":{"name":"Wire stack","items":[{"type":"service-version","id":"","module":"nginx","versionPath":"/fixture","versionBin":"/fixture/nginx"},{"type":"language-project","id":"","module":"node","projectId":"project","projectPath":"/fixture/project"}]}}),
    );
    let id = &saved["groups"][0]["id"];
    let default = call("setDefault", json!({"revision":saved["revision"],"id":id}));
    let order = call(
        "reorder",
        json!({"revision":default["revision"],"ids":[id]}),
    );
    call("removeGroup", json!({"revision":order["revision"],"id":id}));
    let dir = tempfile::tempdir().unwrap();
    let module = flyenv_startup_group::StartupGroups::new(dir.path()).unwrap();
    let mut registered = module
        .operations()
        .into_iter()
        .map(|m| m.name)
        .collect::<Vec<_>>();
    registered.sort();
    assert_eq!(registered, operations.keys().collect::<Vec<_>>());
    Value::Object(operations)
}
