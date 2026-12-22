use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::path::Path;
#[cfg(unix)]
pub(super) fn samples(app: &AppContext, root: &Path) -> Value {
    use std::{fs, os::unix::fs::PermissionsExt};
    let dir = root.join("minio-wire");
    fs::create_dir(&dir).unwrap();
    let bin = dir.join("minio");
    fs::write(
        &bin,
        "#!/bin/sh\necho 'minio version RELEASE.2026-04-17T00-00-00Z (commit-id=f48dbe77)'\n",
    )
    .unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    app.request("minio.scan", &json!({"dirs":[dir]}).to_string())
        .unwrap();
    let bin = bin.canonicalize().unwrap();
    let read = |op: &str, args: Value| {
        let result: Value = serde_json::from_str(
            &app.request(&format!("minio.ext.{op}"), &args.to_string())
                .unwrap(),
        )
        .unwrap();
        json!({"args":args,"result":result})
    };
    json!({"cancelStorage":read("cancelStorage",json!({"bin":bin,"path":"wire-objects"})),"consoleUrl":read("consoleUrl",json!({})),"storage":read("storage",json!({"bin":bin})),"setStorage":read("setStorage",json!({"bin":bin,"path":"wire-objects"}))})
}
#[cfg(not(unix))]
pub(super) fn samples(_: &AppContext, _: &Path) -> Value {
    let t = json!({"root":"volumes","path":"data","stdoutKind":"out","stderrKind":"err"});
    json!({"cancelStorage":{"args":{"bin":"minio","path":"wire-objects"},"result":false},"consoleUrl":{"args":{},"result":null},"storage":{"args":{"bin":"minio"},"result":t},"setStorage":{"args":{"bin":"minio","path":"wire-objects"},"result":t}})
}
