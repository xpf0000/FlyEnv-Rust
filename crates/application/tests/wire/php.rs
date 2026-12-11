use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::path::Path;

#[cfg(unix)]
pub(super) fn samples(app: &AppContext, root: &Path) -> Value {
    use flyenv_module_api::module::SoftwareModule;
    use std::{fs, os::unix::fs::PermissionsExt};
    let put = |route: &str, args: &Value| -> Value {
        serde_json::from_str(&app.request(route, &args.to_string()).unwrap()).unwrap()
    };
    let prefix = root.join("php-fixture");
    let bin = prefix.join("php-fpm");
    fs::create_dir(&prefix).unwrap();
    fs::write(
        &bin,
        "#!/bin/sh\ntest \"$1 $2\" = '-n -v' || exit 1\necho 'PHP 8.4.0 (fpm-fcgi)'\n",
    )
    .unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    let bin = bin.canonicalize().unwrap();
    let rows = put("php.scan", &json!({"dirs":[prefix]}));
    assert!(
        rows.as_array()
            .unwrap()
            .iter()
            .any(|row| row["bin"] == json!(bin))
    );
    let args = json!({"bin":bin,"document":"fpm"});
    let target = put("php.ext.documentTarget", &args);
    assert_eq!(target["series"], "8.4");
    let invalid = app.request("php.startVersion", &json!({"bin":bin}).to_string());
    assert!(invalid.is_err());
    let states = put("php.ext.serviceStatuses", &json!({}));
    assert_eq!(states[0]["bin"], json!(bin));
    let other = tempfile::tempdir().unwrap();
    let module = flyenv_php::PhpModule::new(
        other.path(),
        flyenv_platform::version_cache::VersionCache::new(other.path().into()).into(),
        Default::default(),
    )
    .unwrap();
    let mut exports: Vec<_> = module
        .operations()
        .into_iter()
        .map(|operation| operation.name)
        .collect();
    exports.sort();
    assert_eq!(exports, ["documentTarget", "serviceStatuses"]);
    json!({
        "documentTarget":{"args":args,"result":target},
        "serviceStatuses":{"args":{},"result":states}
    })
}

#[cfg(not(unix))]
pub(super) fn samples(_: &AppContext, _: &Path) -> Value {
    json!({
        "documentTarget":{"args":{"document":"fpm"},"result":{"series":"8.4","kind":"php:fixture:fpm","socket":"/fixture/fpm.sock","logKind":"php:fixture:log"}},
        "serviceStatuses":{"args":{},"result":[]}
    })
}
