use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::path::Path;

#[cfg(unix)]
pub(super) fn samples(app: &AppContext, root: &Path) -> Value {
    use std::{fs, os::unix::fs::PermissionsExt};
    let put = |route: &str, args: &Value| -> Value {
        serde_json::from_str(&app.request(route, &args.to_string()).unwrap()).unwrap()
    };
    let tools = root.join("pg-wire-tools");
    fs::create_dir(&tools).unwrap();
    for (name, fixture) in [
        ("pg_ctl", "echo 'pg_ctl (PostgreSQL) 18.4'\n"),
        ("postgres", "exit 1\n"),
        ("psql", "exit 1\n"),
        (
            "initdb",
            "test \"$1\" = '-D' || exit 1\nprintf '18\\n' > \"$2/PG_VERSION\"\nprintf '# wire fixture\\n' > \"$2/postgresql.conf\"\n",
        ),
    ] {
        let path = tools.join(name);
        fs::write(&path, format!("#!/bin/sh\n{fixture}")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let bin = tools.join("pg_ctl").canonicalize().unwrap();
    assert!(
        put("postgresql.scan", &json!({"dirs":[tools]}))
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["bin"] == json!(bin))
    );
    put(
        "postgresqlPreferences.save",
        &json!({"selected":bin,"dirs":[tools],"notes":{}}),
    );
    assert!(
        app.request("postgresql.ext.dataProfile", r#"{"bin":"/missing/pg_ctl"}"#)
            .is_err()
    );
    let args = json!({"bin":bin});
    assert_eq!(put("postgresql.ext.pgVectorStatus", &args), false);
    assert!(
        app.request(
            "postgresql.ext.pgVectorInstall",
            &json!({"bin":bin,"confirmed":false,"resumeOnly":false,"cols":80,"rows":24})
                .to_string()
        )
        .is_err()
    );
    let profile = put("postgresql.ext.dataProfile", &args);
    let target = put("postgresql.ext.documentTarget", &args);
    let directory = Path::new(profile["customRoot"].as_str().unwrap()).join("custom");
    let change = json!({"bin":bin,"directory":directory,"target":target["kind"]});
    let changed = put("postgresql.ext.setDataProfile", &change);
    assert_eq!(changed["directory"], json!(directory));
    assert_ne!(profile, changed);
    assert!(
        app.request(
            "postgresql.ext.initialize",
            &json!({"bin":bin,"target":target["kind"]}).to_string()
        )
        .is_err()
    );
    let final_target = put("postgresql.ext.documentTarget", &args);
    let begin = json!({"bin":bin,"target":final_target["kind"]});
    let stopped = put("postgresql.ext.pgAdminStop", &json!({}));
    let status = put("postgresql.ext.pgAdminStatus", &json!({}));
    assert!(app.request("postgresql.ext.pgAdminOpen", "{}").is_err());
    for name in ["pgAdminOpen", "pgAdminStatus", "pgAdminStop"] {
        assert!(
            app.request(&format!("postgresql.ext.{name}"), r#"{"url":"foreign"}"#)
                .is_err()
        );
    }
    let initialized = put("postgresql.ext.initialize", &begin);
    assert_eq!(initialized, final_target);
    assert_eq!(
        fs::read_to_string(directory.join("PG_VERSION")).unwrap(),
        "18\n"
    );
    json!({
        "pgVectorStatus":{"args":{"bin":"/fixture/pg_ctl"},"result":false},
        "pgVectorInstall":{"args":{"bin":"/fixture/pg_ctl","confirmed":true,"resumeOnly":false,"cols":80,"rows":24},"result":{"id":1,"pid":42,"resumed":false}},
        "pgAdminOpen":{"args":{},"result":{"url":"http://127.0.0.1:5050"}},
        "pgAdminStatus":{"args":{},"result":status},
        "pgAdminStop":{"args":{},"result":stopped},
        "dataProfile":{"args":args,"result":profile},
        "setDataProfile":{"args":change,"result":changed},
        "documentTarget":{"args":args,"result":target},
        "initialize":{"args":begin,"result":initialized}
    })
}

#[cfg(not(unix))]
pub(super) fn samples(_: &AppContext, _: &Path) -> Value {
    let status = json!({"phase":"stopped","port":null,"pid":null,"error":null});
    let stopped = status.clone();
    let profile = json!({"directory":"/fixture/postgresql18","defaultDirectory":"/fixture/postgresql18","customRoot":"/fixture/profiles"});
    let target =
        json!({"major":"18","kind":"postgresql:fixture","socketDirectory":"/fixture/socket"});
    json!({
        "pgVectorStatus":{"args":{"bin":"/fixture/pg_ctl"},"result":false},
        "pgVectorInstall":{"args":{"bin":"/fixture/pg_ctl","confirmed":true,"resumeOnly":false,"cols":80,"rows":24},"result":{"id":1,"pid":42,"resumed":false}},
        "pgAdminOpen":{"args":{},"result":{"url":"http://127.0.0.1:5050"}},
        "pgAdminStatus":{"args":{},"result":status},
        "pgAdminStop":{"args":{},"result":stopped},
        "dataProfile":{"args":{},"result":profile},
        "setDataProfile":{"args":{"bin":"/fixture/pg_ctl"},"result":profile},
        "documentTarget":{"args":{},"result":target},
        "initialize":{"args":{},"result":target}
    })
}
