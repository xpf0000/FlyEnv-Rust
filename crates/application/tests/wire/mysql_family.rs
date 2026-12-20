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
    let mut data = json!({"documentTarget":{"args":args,"result":target}});
    if family == "mysql" {
        data.as_object_mut()
            .unwrap()
            .extend(management(&bin).as_object().unwrap().clone());
        for op in ["generatePassword", "adminSiteStatus", "adminSiteCancel"] {
            data[op]["result"] = put(&format!("mysql.ext.{op}"), &json!({}));
        }
        assert_eq!(
            data["generatePassword"]["result"].as_str().unwrap().len(),
            16
        );
        for (op, sample) in data.as_object().unwrap() {
            let mut bad = sample["args"].clone();
            bad["unexpected"] = json!(true);
            assert!(
                app.request(&format!("mysql.ext.{op}"), &bad.to_string())
                    .is_err()
            );
        }
    } else {
        assert!(app.request("mariadb.ext.generatePassword", "{}").is_err());
    }
    data
}

#[cfg(not(unix))]
pub(super) fn samples(_: &AppContext, _: &Path, family: &str) -> Value {
    let mut data = json!({"documentTarget":{"args":{},"result":{
        "series":"9.6","kind":format!("{family}:fixture"),"socket":"/fixture/owned.sock",
        "errorKind":format!("{family}:fixture:error"),"slowKind":format!("{family}:fixture:slow")
    }}});
    if family == "mysql" {
        data.as_object_mut().unwrap().extend(
            management(Path::new("/fixture/mysqld"))
                .as_object()
                .unwrap()
                .clone(),
        );
    }
    data
}

// Shape fixtures for stateful routes. mysql_management.rs exercises their real effects.
fn management(bin: &Path) -> Value {
    let mut samples = json!({});
    let status = json!({"root":null,"state":"idle","percent":null,"error":null});
    for op in ["adminSiteInstall", "adminSiteStatus", "adminSiteCancel"] {
        samples[op] = json!({"args":{},"result":status});
    }
    samples["generatePassword"] = json!({"args":{},"result":"sample"});
    for (op, mut args, result) in [
        ("bindAdminSite", json!({}), json!("/fixture/phpMyAdmin")),
        (
            "listDatabases",
            json!({}),
            json!({"rows":[{"database":"demo","user":"usr","users":["usr"],"mark":"","hasPassword":true}],"backupDir":""}),
        ),
        ("savedPassword", json!({"user":"usr"}), json!("")),
        (
            "savePassword",
            json!({"user":"usr","password":"sample"}),
            json!(true),
        ),
        (
            "resetPassword",
            json!({"user":"usr","password":"sample"}),
            json!(true),
        ),
        (
            "saveMark",
            json!({"user":"usr","database":"demo","mark":"new"}),
            json!(true),
        ),
        (
            "saveBackupDir",
            json!({"backupDir":"/fixture"}),
            json!(true),
        ),
        (
            "openBackupDir",
            json!({"backupDir":"/fixture"}),
            json!(true),
        ),
        (
            "addDatabase",
            json!({"database":"demo","user":"usr","password":"sample","charset":"utf8mb4","collation":""}),
            json!(true),
        ),
        (
            "backupDatabases",
            json!({"databases":["demo"],"backupDir":"/fixture"}),
            json!({"files":["demo.sql"],"errors":[]}),
        ),
    ] {
        args["bin"] = json!(bin);
        args["generation"] = json!(1);
        samples[op] = json!({"args":args,"result":result});
    }
    samples
}
