use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{fs, os::unix::fs::PermissionsExt, path::Path};

#[cfg(target_os = "macos")]
pub(super) fn samples(app: &AppContext, root: &Path) -> Value {
    let dir = root.join("rnacos-wire");
    fs::create_dir(&dir).unwrap();
    let path = dir.join("rnacos");
    fs::write(
        &path,
        "#!/bin/sh\n[ \"$1\" = --version ] || exit 2\necho 'rnacos 0.8.6'\n",
    )
    .unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    let bin = path.canonicalize().unwrap();
    let call = |name: &str, args: Value| -> Value {
        serde_json::from_str(&app.request(name, &args.to_string()).unwrap()).unwrap()
    };
    let zh = call("rnacos.configRead", json!({"target":"zh"}));
    assert!(zh["text"].as_str().unwrap().contains("RNACOS_HTTP_PORT"));
    assert!(
        call("rnacos.scan", json!({"dirs":[dir]}))
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["bin"] == json!(bin))
    );
    call(
        "rnacosPreferences.save",
        json!({"selected":bin,"dirs":[dir],"notes":{}}),
    );
    let args = json!({"bin":bin});
    let result = call("rnacos.ext.consoleUrl", args.clone());
    assert_eq!(result, "http://127.0.0.1:10848/rnacos/");
    assert!(
        app.request(
            "rnacos.ext.consoleUrl",
            &json!({"bin":bin,"url":"file:///"}).to_string()
        )
        .is_err()
    );
    json!({"consoleUrl":{"args":args,"result":result}})
}
