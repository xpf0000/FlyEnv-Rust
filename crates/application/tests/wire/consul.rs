use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::path::Path;
#[cfg(target_os = "macos")]
pub(super) fn samples(app: &AppContext, root: &Path) -> Value {
    use std::{fs, os::unix::fs::PermissionsExt};
    let dir = root.join("consul-wire");
    fs::create_dir(&dir).unwrap();
    let bin = dir.join("consul");
    fs::write(&bin, "#!/bin/sh\necho 'Consul v2.0.3'\n").unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    app.request("consul.scan", &json!({"dirs":[dir]}).to_string())
        .unwrap();
    let bin = bin.canonicalize().unwrap();
    let read = |op: &str, args: Value| {
        let result: Value = serde_json::from_str(
            &app.request(&format!("consul.ext.{op}"), &args.to_string())
                .unwrap(),
        )
        .unwrap();
        json!({"args":args,"result":result})
    };
    let selected = json!({"bin":bin});
    let storage = read("storage", selected.clone());
    let folder = root.join("picked");
    fs::create_dir(&folder).unwrap();
    let path = folder.canonicalize().unwrap();
    assert_eq!(
        app.picked_service_data_directory("consul", &bin, &path)
            .unwrap(),
        path
    );
    assert_eq!(
        read("storage", selected.clone())["result"]["path"],
        json!(path)
    );
    assert!(
        app.request(
            "consul.ext.setStorage",
            &json!({"bin":bin,"path":path}).to_string()
        )
        .is_err()
    );
    let query = json!({"attempted":false});
    let state = read("brewInitiated", query.clone());
    assert_eq!(state["result"], false);
    assert!(
        app.request(
            "consul.ext.brewInitiated",
            r#"{"attempted":true,"tap":"other"}"#
        )
        .is_err()
    );
    assert_eq!(
        read("brewInitiated", json!({"attempted":true}))["result"],
        true
    );
    assert_eq!(read("brewInitiated", query)["result"], true);
    json!({"brewInitiated":state, "pendingStorage":read("pendingStorage",selected.clone()),"consoleUrl":read("consoleUrl",selected),"storage":storage})
}
