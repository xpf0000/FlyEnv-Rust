use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::path::Path;
#[cfg(unix)]
pub(super) fn samples(app: &AppContext, root: &Path) -> Value {
    use std::{fs, os::unix::fs::PermissionsExt};
    let root = root.join("elastic-fixture");
    let jdk = if cfg!(target_os = "macos") {
        "jdk.app/Contents/Home/bin"
    } else {
        "jdk/bin"
    };
    for dir in ["bin", "lib", "modules", jdk] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    let bin = root.join("bin/elasticsearch");
    fs::write(&bin, "#!/bin/sh\necho 'Version: 8.19.19, Build: fake'\n").unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    for path in [
        root.join(jdk).join("java"),
        root.join("bin/elasticsearch-env"),
        root.join("lib/elasticsearch-8.19.19.jar"),
    ] {
        fs::write(path, b"wire").unwrap();
    }
    let bin = bin.canonicalize().unwrap();
    let call = |route: &str, body: Value| {
        serde_json::from_str::<Value>(&app.request(route, &body.to_string()).unwrap()).unwrap()
    };
    call("elasticsearch.scan", json!({"dirs":[root]}));
    call(
        "elasticsearchPreferences.save",
        json!({"selected":bin,"dirs":[root],"notes":{}}),
    );
    let args = json!({"bin":bin});
    let initial = call("elasticsearch.ext.documentTarget", args.clone());
    let enabled = call("elasticsearch.ext.enableDevelopment", args.clone());
    assert_eq!(initial["enabled"], false);
    assert_eq!(enabled["enabled"], true);
    json!({"documentTarget":{"args":args,"result":initial},"enableDevelopment":{"args":args,"result":enabled}})
}
#[cfg(not(unix))]
pub(super) fn samples(_: &AppContext, _: &Path) -> Value {
    let result = json!({"id":"fixture","directory":"fixture","enabled":false});
    json!({"documentTarget":{"args":{"bin":"fixture"},"result":result},"enableDevelopment":{"args":{"bin":"fixture"},"result":result}})
}
