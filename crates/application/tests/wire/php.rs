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
    let cli = prefix.join("bin/php");
    fs::create_dir(prefix.join("bin")).unwrap();
    fs::write(
        &cli,
        r#"#!/bin/sh
test "$1" = "-c" || exit 1
echo 'FLYENV_LOADED_EXTENSIONS=["Core","curl"]'
"#,
    )
    .unwrap();
    fs::set_permissions(&cli, fs::Permissions::from_mode(0o700)).unwrap();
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
    #[cfg(not(target_os = "macos"))]
    assert_eq!(
        exports,
        [
            "brewInitiated",
            "disabledFunctions",
            "documentTarget",
            "initCaCert",
            "saveDisabledFunctions",
            "saveFunctionCandidates",
            "serviceStatuses",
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
    #[cfg(target_os = "macos")]
    let loaded = put("php.ext.loadedExtensions", &row);
    #[cfg(not(target_os = "macos"))]
    let loaded = json!(["core", "curl"]);
    assert_eq!(loaded, json!(["core", "curl"]));
    let query_dir = json!({"bin":bin,"open":false});
    #[cfg(target_os = "macos")]
    let directory = {
        let folder = prefix.join("test extensions");
        fs::create_dir(&folder).unwrap();
        let config = prefix.join("bin/php-config");
        assert!(
            app.request("php.ext.extensionFolder", &query_dir.to_string())
                .is_err()
        );
        fs::write(&config, "#!/bin/sh\necho relative\n").unwrap();
        fs::set_permissions(&config, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(
            app.request("php.ext.extensionFolder", &query_dir.to_string())
                .is_err()
        );
        fs::write(
            &config,
            r#"#!/bin/sh
test "$1" = "--extension-dir" || exit 1
echo "$(dirname "$0")/../test extensions"
"#,
        )
        .unwrap();
        let found = put("php.ext.extensionFolder", &query_dir);
        assert_eq!(found, json!(folder.canonicalize().unwrap()));
        found
    };
    #[cfg(not(target_os = "macos"))]
    let directory = json!("/fixture/extensions");
    #[cfg(target_os = "macos")]
    let files = put("php.ext.extensionFiles", &row);
    #[cfg(not(target_os = "macos"))]
    let files = json!({"path":directory,"files":[],"revision":"files"});
    assert_eq!(files["path"], directory);
    assert_eq!(files["files"], json!([]));
    let search = json!({"bin":bin,"list":true});
    #[cfg(target_os = "macos")]
    let catalog = {
        let result = put("php.ext.extensionCatalog", &search);
        assert_eq!(result["source"], "default");
        assert_eq!(result["rows"], json!([]));
        assert!(
            app.request(
                "php.ext.extensionCatalog",
                &json!({"bin":bin,"list":true,"name":"formula"}).to_string()
            )
            .is_err()
        );
        result
    };
    #[cfg(not(target_os = "macos"))]
    let catalog = json!({"source":"static","managerPath":"","elevated":false,"missingTap":"","outputDir":"","rows":[]});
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
    let mut entries = json!({
        "extensionCatalog":{"args":search,"result":catalog},
        "extensionFiles":{"args":row,"result":files},
        "extensionFolder":{"args":query_dir,"result":directory},
        "loadedExtensions":{"args":row,"result":loaded},
        "initCaCert":{"args":{},"result":ca},
        "disabledFunctions":{"args":row,"result":functions},
        "saveDisabledFunctions":{"args":edit,"result":save},
        "saveFunctionCandidates":{"args":options,"result":save_options},
        "brewInitiated":{"args":query,"result":saved},
        "documentTarget":{"args":args,"result":target},
        "serviceStatuses":{"args":{},"result":states}
    });
    #[cfg(target_os = "macos")]
    {
        let create = json!({"dir":root,"php":"","composer":"","framework":"Laravel","version":"12.*","confirmed":false,"rows":24,"cols":80,"resumeOnly":false});
        assert!(
            app.request("php.ext.createProject", &create.to_string())
                .is_err()
        );
        assert!(
            app.request("php.ext.retryPublication", &create.to_string())
                .is_err()
        );
        entries["retryPublication"] = json!({"args":create,"result":false});
        entries["createProject"] = json!({"args":create,"result":flyenv_terminal::Opened{id:6,pid:Some(36),resumed:false}});
        let projects = super::language_projects::samples(app, root, "php");
        entries
            .as_object_mut()
            .unwrap()
            .extend(projects.as_object().unwrap().clone());
        let mut methods: Vec<_> = entries
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        methods.sort();
        assert_eq!(exports, methods);
    }
    entries
}

#[cfg(not(unix))]
pub(super) fn samples(_: &AppContext, _: &Path) -> Value {
    json!({
        "extensionCatalog":{"args":{"bin":"fixture","list":false},"result":{"source":"static","managerPath":"","elevated":false,"missingTap":"","outputDir":"","rows":[]}},
        "extensionFiles":{"args":{"bin":"fixture"},"result":{"path":"/fixture/extensions","files":[],"revision":"files"}},
        "extensionFolder":{"args":{"bin":"fixture","open":false},"result":"/fixture/extensions"},
        "loadedExtensions":{"args":{"bin":"fixture"},"result":["core","curl"]},
        "initCaCert":{"args":{},"result":"/fixture/cacert.pem"},
        "disabledFunctions":{"args":{"bin":"fixture"},"result":{"selected":[],"candidates":[]}},
        "saveDisabledFunctions":{"args":{"bin":"fixture","previous":[],"selected":[]},"result":true},
        "saveFunctionCandidates":{"args":{"previous":[],"candidates":[]},"result":true},
        "brewInitiated":{"args":{"attempted":false},"result":false},
        "documentTarget":{"args":{"document":"fpm"},"result":{"series":"8.4","kind":"php:fixture:fpm","socket":"/fixture/fpm.sock","logKind":"php:fixture:log","slowLogKind":"php:fixture:slow","errorLogKind":"php:fixture:error"}},
        "serviceStatuses":{"args":{},"result":[]}
    })
}
