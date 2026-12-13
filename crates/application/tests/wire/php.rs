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
    assert_eq!(
        exports,
        [
            "brewInitiated",
            "disabledFunctions",
            "documentTarget",
            "initCaCert",
            "saveDisabledFunctions",
            "saveFunctionCandidates",
            "serviceStatuses"
        ]
    );
    let ca = put("php.ext.initCaCert", &json!({}));
    let path = Path::new(ca.as_str().unwrap());
    assert!(path.ends_with("php/CA/cacert.pem"));
    assert!(
        fs::read_to_string(path)
            .unwrap()
            .contains("BEGIN CERTIFICATE")
    );
    fs::write(path, "private override").unwrap();
    assert_eq!(put("php.ext.initCaCert", &json!({})), ca);
    assert_eq!(fs::read_to_string(path).unwrap(), "private override");
    fs::remove_file(path).unwrap();
    std::os::unix::fs::symlink(&bin, path).unwrap();
    assert!(app.request("php.ext.initCaCert", "{}").is_err());
    fs::remove_file(path).unwrap();
    let row = json!({"bin":bin});
    let functions = put("php.ext.disabledFunctions", &row);
    assert_eq!(functions["candidates"].as_array().unwrap().len(), 169);
    let edit =
        json!({"bin":bin,"previous":functions["selected"],"selected":["exec","custom_func"]});
    let save = put("php.ext.saveDisabledFunctions", &edit);
    assert!(
        app.request("php.ext.saveDisabledFunctions", &edit.to_string())
            .is_err()
    );
    let options = json!({"previous":functions["candidates"],"candidates":["exec","Custom"]});
    let save_options = put("php.ext.saveFunctionCandidates", &options);
    assert!(
        app.request("php.ext.saveFunctionCandidates", &options.to_string())
            .is_err()
    );
    let current = put("php.ext.disabledFunctions", &row);
    assert_eq!(current["selected"], edit["selected"]);
    assert_eq!(current["candidates"], options["candidates"]);
    let query = json!({"attempted":false});
    assert_eq!(put("php.ext.brewInitiated", &query), false);
    assert_eq!(
        put("php.ext.brewInitiated", &json!({"attempted":true})),
        true
    );
    let saved = put("php.ext.brewInitiated", &query);
    assert_eq!(saved, true);
    json!({
        "initCaCert":{"args":{},"result":ca},
        "disabledFunctions":{"args":row,"result":functions},
        "saveDisabledFunctions":{"args":edit,"result":save},
        "saveFunctionCandidates":{"args":options,"result":save_options},
        "brewInitiated":{"args":query,"result":saved},
        "documentTarget":{"args":args,"result":target},
        "serviceStatuses":{"args":{},"result":states}
    })
}

#[cfg(not(unix))]
pub(super) fn samples(_: &AppContext, _: &Path) -> Value {
    json!({
        "initCaCert":{"args":{},"result":"/fixture/cacert.pem"},
        "disabledFunctions":{"args":{"bin":"fixture"},"result":{"selected":[],"candidates":[]}},
        "saveDisabledFunctions":{"args":{"bin":"fixture","previous":[],"selected":[]},"result":true},
        "saveFunctionCandidates":{"args":{"previous":[],"candidates":[]},"result":true},
        "brewInitiated":{"args":{"attempted":false},"result":false},
        "documentTarget":{"args":{"document":"fpm"},"result":{"series":"8.4","kind":"php:fixture:fpm","socket":"/fixture/fpm.sock","logKind":"php:fixture:log","slowLogKind":"php:fixture:slow","errorLogKind":"php:fixture:error"}},
        "serviceStatuses":{"args":{},"result":[]}
    })
}
