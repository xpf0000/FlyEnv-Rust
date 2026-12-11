use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::path::Path;
#[cfg(unix)]
pub(super) fn samples(app: &AppContext, root: &Path) -> Value {
    use std::{fs, os::unix::fs::PermissionsExt};
    let tools = root.join("meilisearch-wire").join("bin");
    fs::create_dir_all(&tools).unwrap();
    let bin = tools.join("meilisearch");
    fs::write(&bin, "#!/bin/sh\necho 'meilisearch 1.24.0'\n").unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    let bin = bin.canonicalize().unwrap();
    app.request("meilisearch.scan", &json!({"dirs":[tools]}).to_string())
        .unwrap();
    let args = json!({"bin":bin});
    let target: Value = serde_json::from_str(
        &app.request("meilisearch.ext.documentTarget", &args.to_string())
            .unwrap(),
    )
    .unwrap();
    assert!(target["stderrKind"].as_str().unwrap().ends_with(":error"));
    json!({"webUrl":{"args":{},"result":serde_json::from_str::<Value>(&app.request("meilisearch.ext.webUrl","{}").unwrap()).unwrap()},"documentTarget":{"args":args,"result":target}})
}
#[cfg(not(unix))]
pub(super) fn samples(_: &AppContext, _: &Path) -> Value {
    json!({"webUrl":{"args":{},"result":null},
        "documentTarget":{"args":{"bin":"fixture"},"result":{"stdoutKind":"1.24.0:out","stderrKind":"1.24.0:error","directory":"fixture/1.24"}}})
}
