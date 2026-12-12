use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{fs, os::unix::fs::PermissionsExt, path::Path};

#[cfg(target_os = "macos")]
pub(super) fn samples(app: &AppContext, root: &Path) -> Value {
    let dir = root.join("qdrant-wire");
    fs::create_dir(&dir).unwrap();
    let path = dir.join("qdrant");
    fs::write(
        &path,
        "#!/bin/sh\n[ \"$1\" = --version ] || exit 2\necho 'qdrant 1.18.3'\n",
    )
    .unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    let bin = path.canonicalize().unwrap();
    let call = |name: &str, args: Value| -> Value {
        serde_json::from_str(&app.request(name, &args.to_string()).unwrap()).unwrap()
    };
    assert!(
        call("qdrant.scan", json!({"dirs":[dir]}))
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["bin"] == json!(bin))
    );
    call(
        "qdrantPreferences.save",
        json!({"selected":bin,"dirs":[dir],"notes":{}}),
    );
    let args = json!({"bin":bin});
    let result = call("qdrant.ext.dashboardUrl", args.clone());
    assert!(result.is_null());
    assert!(
        app.request("qdrant.configRead", &json!({"target":bin}).to_string())
            .is_err()
    );
    assert!(!dir.join("config").exists());
    assert!(
        app.request(
            "qdrant.ext.dashboardUrl",
            &json!({"bin":bin,"url":"file:///"}).to_string()
        )
        .is_err()
    );
    json!({"dashboardUrl":{"args":args,"result":result}})
}
