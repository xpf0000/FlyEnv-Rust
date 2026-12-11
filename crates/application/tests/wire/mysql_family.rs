use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::path::Path;

#[cfg(unix)]
pub(super) fn samples(app: &AppContext, root: &Path, family: &str) -> Value {
    use std::{fs, os::unix::fs::PermissionsExt};
    let put = |route: &str, args: &Value| -> Value {
        serde_json::from_str(&app.request(route, &args.to_string()).unwrap()).unwrap()
    };
    let tools = root.join(format!("{family}-wire-tools")).join("bin");
    fs::create_dir_all(&tools).unwrap();
    let (server, version) = if family == "mysql" {
        ("mysqld", "mysqld Ver 9.6.0")
    } else {
        ("mariadbd", "mariadbd Ver 12.3.2-MariaDB")
    };
    for (name, fixture) in [
        (server, format!("echo '{version}'")),
        (family, "exit 1".into()),
        ("mariadb-install-db", "exit 1".into()),
    ] {
        let path = tools.join(name);
        fs::write(&path, format!("#!/bin/sh\n{fixture}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let bin = tools.join(server).canonicalize().unwrap();
    let rows = put(&format!("{family}.scan"), &json!({"dirs":[tools]}));
    assert!(
        rows.as_array()
            .unwrap()
            .iter()
            .any(|row| row["bin"] == json!(bin))
    );
    put(
        &format!("{family}Preferences.save"),
        &json!({"selected":bin,"dirs":[tools],"notes":{}}),
    );
    let args = json!({"bin":bin});
    let target = put(&format!("{family}.ext.documentTarget"), &args);
    assert!(target["kind"].as_str().unwrap().starts_with(family));
    assert_ne!(target["errorKind"], target["slowKind"]);
    assert!(
        app.request(
            &format!("{family}.ext.documentTarget"),
            r#"{"bin":"/missing/mysqld"}"#
        )
        .is_err()
    );
    json!({"documentTarget":{"args":args,"result":target}})
}

#[cfg(not(unix))]
pub(super) fn samples(_: &AppContext, _: &Path, family: &str) -> Value {
    json!({"documentTarget":{"args":{},"result":{
        "series":"9.6","kind":format!("{family}:fixture"),"socket":"/fixture/owned.sock",
        "errorKind":format!("{family}:fixture:error"),"slowKind":format!("{family}:fixture:slow")
    }}})
}
