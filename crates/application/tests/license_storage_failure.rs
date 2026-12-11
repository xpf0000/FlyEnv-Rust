#![cfg(unix)]

use flyenv_application::AppContext;
use serde_json::{Value, json};

#[test]
fn gated_creation_reports_storage_ownership_and_preserves_catalogs() {
    let private = tempfile::tempdir().unwrap();
    let root = private.path().to_owned();
    let app = AppContext::open(root.clone()).unwrap();
    let call = |route, body: Value| -> Value {
        serde_json::from_str(&app.request(route, &body.to_string()).unwrap()).unwrap()
    };
    let dir = root.join("license");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("unowned"), b"private fixture").unwrap();
    assert_eq!(
        app.request("settings.licenseStatus", "{}")
            .unwrap_err()
            .code,
        "ownership"
    );
    let job = |revision: &Value, name| {
        json!({
            "revision": revision,
            "draft": {
                "name": name, "command": "echo private",
                "schedule": "* * * * *", "enabled": false
            }
        })
    };
    let group = |revision: &Value, name| json!({"revision": revision, "draft": {"name": name, "items": []}});
    let groups = call("startup-group.ext.groups", json!({}));
    let groups = call(
        "startup-group.ext.saveGroup",
        group(&groups["revision"], "first"),
    );
    let jobs = call("cron.ext.jobs", json!({}));
    let jobs = call("cron.ext.saveJob", job(&jobs["revision"], "first"));
    let bad = |route, payload: Value| app.request(route, &payload.to_string()).unwrap_err().code;
    assert_eq!(
        bad(
            "startup-group.ext.saveGroup",
            group(&groups["revision"], "second")
        ),
        "ownership"
    );
    assert_eq!(
        bad("cron.ext.saveJob", job(&jobs["revision"], "second")),
        "ownership"
    );
    assert_eq!(call("startup-group.ext.groups", json!({})), groups);
    assert_eq!(call("cron.ext.jobs", json!({}))["jobs"], jobs["jobs"]);
    assert_eq!(
        std::fs::read(dir.join("unowned")).unwrap(),
        b"private fixture"
    );
}
