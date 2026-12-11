use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::path::Path;
#[cfg(unix)]
pub(super) fn samples(app: &AppContext, root: &Path) -> Value {
    use std::{fs, os::unix::fs::PermissionsExt};
    let tools = root.join("memcached-wire").join("bin");
    fs::create_dir_all(&tools).unwrap();
    let bin = tools.join("memcached");
    fs::write(&bin, "#!/bin/sh\necho 'memcached 1.6.42'\n").unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    let bin = bin.canonicalize().unwrap();
    app.request("memcached.scan", &json!({"dirs":[tools]}).to_string())
        .unwrap();
    let args = json!({"bin":bin});
    let target: Value = serde_json::from_str(
        &app.request("memcached.ext.documentTarget", &args.to_string())
            .unwrap(),
    )
    .unwrap();
    assert_eq!(target["port"], 11211);
    json!({"documentTarget":{"args":args,"result":target}})
}
#[cfg(not(unix))]
pub(super) fn samples(_: &AppContext, _: &Path) -> Value {
    json!({"documentTarget":{"args":{},"result":{"version":"1.6.42","kind":"memcached:fixture","stdoutKind":"memcached:fixture:out","stderrKind":"memcached:fixture:error","port":11211}}})
}
