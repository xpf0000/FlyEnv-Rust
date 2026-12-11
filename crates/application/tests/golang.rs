#![cfg(unix)]

use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{fs, os::unix::fs::PermissionsExt};

fn api(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}

#[test]
fn go_discovery_requires_companion_and_probes_with_the_runtime_environment() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let dirs = root.join("toolchains");
    for (folder, companion, script) in [
        (
            "Go 'kit'",
            true,
            r#"test "$1" = version && test "$GOROOT" = "${0%/bin/go}" && test "$GOTOOLCHAIN" = local && echo 'go version go1.27rc2 darwin/arm64'"#,
        ),
        (
            "missing formatter",
            false,
            "echo 'go version go1.28rc1 darwin/arm64'",
        ),
        ("invalid report", true, "echo 'found version go1.29.0'"),
    ] {
        let bin = dirs.join(folder).join("bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join("go"), format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(bin.join("go"), fs::Permissions::from_mode(0o755)).unwrap();
        if companion {
            fs::write(bin.join("gofmt"), "#!/bin/sh\nexit 0\n").unwrap();
            fs::set_permissions(bin.join("gofmt"), fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    let valid = dirs.join("Go 'kit'/bin/go");
    let missing = dirs.join("missing formatter/bin/go");
    let invalid = dirs.join("invalid report/bin/go");
    let app_home = root.join("app");
    let app = AppContext::open(app_home.clone()).unwrap();
    let list = api(
        &app,
        "application.installed",
        json!({"mode":"load","targets":[{"module":"golang","dirs":[dirs]}]}),
    );
    assert_eq!(list[0]["state"], "ready");
    let items = list[0]["items"].as_array().unwrap();
    assert_eq!(
        items.iter().find(|row| row["bin"] == json!(valid)).unwrap()["version"],
        "1.27rc2"
    );
    for path in [&missing, &invalid] {
        assert!(!items.iter().any(|row| row["bin"] == json!(path)));
        assert!(
            list[0]["issues"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["bin"] == json!(path))
        );
        assert!(
            app.request(
                "golangPreferences.save",
                &json!({"dirs":[dirs],"notes":{},"selected":path}).to_string()
            )
            .is_err()
        );
    }
    api(
        &app,
        "golangPreferences.save",
        json!({"dirs":[dirs],"notes":{},"selected":valid}),
    );
    drop(app);
    let reopened = AppContext::open(app_home).unwrap();
    assert_eq!(
        api(&reopened, "golangPreferences.get", json!({}))["selected"],
        json!(valid)
    );
}

#[test]
fn gvm_request_rejects_non_release_names_before_opening_a_terminal() {
    let temp = tempfile::tempdir().unwrap();
    let app = AppContext::open(temp.path().join("app")).unwrap();
    let error = app
        .request(
            "golang.ext.gvmOpen",
            &json!({"name":"go1.26.5rc1","action":"uninstall","confirmed":true,
                "cols":80,"rows":24,"resumeOnly":false})
            .to_string(),
        )
        .unwrap_err();
    assert!(
        error.message.contains("Select an official Go release"),
        "{error}"
    );
}

#[test]
#[ignore = "queries the actual official Go release metadata"]
fn gvm_catalog_uses_real_platform_binary_archives() {
    let temp = tempfile::tempdir().unwrap();
    let app = AppContext::open(temp.path().join("app")).unwrap();
    let versions = api(&app, "golang.ext.gvmReleases", json!({}));
    let versions = versions.as_array().unwrap();
    let index = |name| versions.iter().position(|row| row == name).unwrap();
    assert!(index("go1.26.5") < index("go1.26.2"));
    assert!(versions.contains(&json!("go1.25.0")));
    assert!(versions.iter().all(|name| {
        let name = name.as_str().unwrap().strip_prefix("go").unwrap();
        name.split('.').count() == 3 && name.bytes().all(|b| b.is_ascii_digit() || b == b'.')
    }));
}
