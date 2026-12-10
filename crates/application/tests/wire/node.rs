use flyenv_application::AppContext;
use flyenv_module_api::module::SoftwareModule;
use serde_json::{Value, json};
use std::path::Path;

pub(super) fn samples(app: &AppContext, root: &Path) -> Value {
    let call = |op: &str, args: Value| -> Value {
        serde_json::from_str(
            &app.request(&format!("node.ext.{op}"), &args.to_string())
                .unwrap(),
        )
        .unwrap()
    };
    let empty = call("projects", json!({}));
    let save = json!({"revision":empty["revision"],"project":{
        "id":"","comment":"wire fixture","path":root,"binBin":"","binVersion":"","binPath":"",
        "isService":true,"commandType":"command","runCommand":"exec /bin/sleep 20","runFile":"",
        "projectPort":3000,"additionalProjectPorts":[3010],"configPath":[{"name":"Package","path":"package.json"}],
        "logPath":[],"pidPath":"","isSudo":false,"envVarType":"none","envVar":"","envFile":"","runInTerminal":false
    }});
    let saved = call("saveProject", save.clone());
    assert!(!saved["items"][0]["id"].as_str().unwrap().is_empty());
    let remove = json!({"id":saved["items"][0]["id"],"revision":saved["revision"]});
    let id = json!({"id":saved["items"][0]["id"]});
    let documents = call("projectFiles", id.clone());
    let package = call("package", id.clone());
    #[cfg(unix)]
    let started = call("projectStart", id.clone());
    #[cfg(not(unix))]
    let started = call("projectStop", id.clone());
    let statuses = call("projectStatuses", json!({}));
    let stopped = call("projectStop", id.clone());
    let removed = call("removeProject", remove.clone());
    assert_eq!(removed["items"], json!([]));
    let other = tempfile::tempdir().unwrap();
    let module = flyenv_node::NodeModule::with_discovery(
        other.path(),
        std::sync::Arc::new(flyenv_platform::version_cache::VersionCache::new(
            other.path().into(),
        )),
        Default::default(),
    )
    .unwrap();
    let operations = json!({"projectFiles":{"args":id,"result":documents},"projectStart":{"args":id,"result":started},"projectStop":{"args":id,"result":stopped},"projectStatuses":{"args":{},"result":statuses},"package":{"args":id,"result":package},"projects":{"args":{},"result":empty},"saveProject":{"args":save,"result":saved},"removeProject":{"args":remove,"result":removed}});
    let mut names = module
        .operations()
        .into_iter()
        .map(|op| op.name)
        .collect::<Vec<_>>();
    names.sort();
    assert_eq!(
        names,
        operations
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>()
    );
    operations
}
