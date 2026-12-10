//! Exercise the public startup-group routes through real private storage.
use flyenv_application::AppContext;
use serde_json::{Value, json};

fn call(app: &AppContext, op: &str, args: Value) -> Result<Value, String> {
    let value = app
        .request(&format!("startup-group.ext.{op}"), &args.to_string())
        .map_err(|e| e.to_string())?;
    Ok(serde_json::from_str(&value).unwrap())
}

#[test]
fn revisions_order_defaults_and_inactive_creation_limit_survive_reopen() {
    let root = tempfile::tempdir().unwrap();
    let app = AppContext::open(root.path().into()).unwrap();
    let empty = call(&app, "groups", json!({})).unwrap();
    let draft = json!({"name":"  Local stack  ","description":"API","color":"#409eff","items":[
        {"id":"server","module":"redis","type":"service-version","versionPath":"/opt/redis","versionBin":"/opt/redis/bin/redis-server"},
        {"id":"app","module":"node","type":"language-project","projectId":"api","projectPath":"/projects/api"}
    ]});
    let saved = call(
        &app,
        "saveGroup",
        json!({"revision":empty["revision"],"draft":draft}),
    )
    .unwrap();
    let group = &saved["groups"][0];
    assert_eq!(group["name"], "Local stack");
    let id = group["id"].clone();
    assert!(id.as_str().is_some_and(|s| !s.is_empty()));
    assert_eq!(group["items"], draft["items"]);
    assert!(
        call(
            &app,
            "removeGroup",
            json!({"revision":empty["revision"],"id":id})
        )
        .is_err()
    );
    assert!(
        call(
            &app,
            "saveGroup",
            json!({"revision":saved["revision"],"draft":draft})
        )
        .is_err()
    );
    assert!(
        call(
            &app,
            "reorder",
            json!({"revision":saved["revision"],"ids":[]})
        )
        .is_err()
    );
    let ordered = call(
        &app,
        "reorder",
        json!({"revision":saved["revision"],"ids":[id]}),
    )
    .unwrap();
    assert_eq!(ordered, saved);
    let chosen = call(
        &app,
        "setDefault",
        json!({"revision":saved["revision"],"id":id}),
    )
    .unwrap();
    drop(app);
    let reopened = AppContext::open(root.path().into()).unwrap();
    assert_eq!(call(&reopened, "groups", json!({})).unwrap(), chosen);
    let cleared = call(
        &reopened,
        "saveGroup",
        json!({"revision":chosen["revision"],"id":id,"draft":{"name":"Empty","items":[]}}),
    )
    .unwrap();
    assert!(cleared["defaultStartupGroupId"].is_null());
    assert_eq!(cleared["groups"][0]["createdAt"], group["createdAt"]);
    assert!(
        call(
            &reopened,
            "setDefault",
            json!({"revision":cleared["revision"],"id":id})
        )
        .is_err()
    );
    let removed = call(
        &reopened,
        "removeGroup",
        json!({"revision":cleared["revision"],"id":id}),
    )
    .unwrap();
    assert_eq!(removed["groups"], json!([]));
}
