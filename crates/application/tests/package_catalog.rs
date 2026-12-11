//! Invoke registered module routes without any install, update or mutation operation.
use flyenv_application::AppContext;
#[cfg(target_os = "macos")]
use serde_json::{Value, json};

#[test]
fn package_catalog_demands_a_registered_module_and_a_supported_source() {
    let tmp = tempfile::tempdir().unwrap();
    let app = AppContext::open(tmp.path().into()).unwrap();
    assert!(
        app.request("nginx.status", r#"{"source":"legacy-client"}"#)
            .is_ok()
    );
    for body in [r#"{}"#, r#"{"source":"shell"}"#] {
        assert_eq!(
            app.request("nginx.packageCatalog", body).unwrap_err().code,
            "argument"
        );
    }
    assert_eq!(
        app.request("unknown.packageCatalog", r#"{"source":"brew"}"#)
            .unwrap_err()
            .code,
        "unknown_module"
    );
}

#[cfg(target_os = "macos")]
#[test]
fn failed_brew_probe_preserves_manual_diagnostic_and_other_source() {
    use std::{env, fs, os::unix::fs::PermissionsExt, process::Command};
    const CHILD: &str = "FLYENV_TEST_CATALOG_FALLBACK";
    if env::var_os(CHILD).is_none() {
        let tools = tempfile::tempdir().unwrap();
        for (name, script) in [
            ("brew", "echo 'Broken Homebrew' >&2; exit 73"),
            (
                "port",
                r#"case "$1" in
version) echo 'Version: 2.10.7';;
search) printf 'nginx\t1.28.0\twww\tHigh-performance HTTP(S) server\n';;
installed) echo 'None of the specified ports are installed.';;
*) exit 74;;
esac"#,
            ),
        ] {
            let path = tools.path().join(name);
            fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let status = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "failed_brew_probe_preserves_manual_diagnostic_and_other_source",
            ])
            .env("PATH", tools.path())
            .env(CHILD, "1")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let app = AppContext::open(tmp.path().into()).unwrap();
    let managers: Value =
        serde_json::from_str(&app.request("nginx.packageManagers", "{}").unwrap()).unwrap();
    assert_eq!(managers, json!({"brew": false, "port": true}));
    let error = app
        .request("nginx.packageCatalog", r#"{"source":"brew"}"#)
        .unwrap_err();
    assert_eq!(error.code, "managerFailed");
    assert!(error.to_string().contains("Broken Homebrew"));
    let port: Value = serde_json::from_str(
        &app.request("nginx.packageCatalog", r#"{"source":"port"}"#)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(port["rows"][0]["version"], "1.28.0");
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires working Homebrew and MacPorts indexes, FLYENV_ARCH_REDIS=1"]
fn real_registered_sources_report_versions_without_changing_selections() {
    let tmp = tempfile::tempdir().unwrap();
    let app = AppContext::open(tmp.path().into()).unwrap();
    for module in ["nginx", "redis"] {
        let call = |op: &str, args: Value| -> Value {
            let reply = app
                .request(&format!("{module}.{op}"), &args.to_string())
                .unwrap();
            serde_json::from_str(&reply).unwrap()
        };
        assert_eq!(
            call("packageManagers", json!({})),
            json!({"brew":true,"port":true})
        );
        let initial = call("status", json!({}));
        for source in ["brew", "port"] {
            let result = call("packageCatalog", json!({"source":source}));
            let rows = result["rows"].as_array().unwrap();
            let base = rows.iter().find(|r| r["name"] == module).unwrap();
            assert!(base["version"].as_str().is_some_and(|v| !v.is_empty()));
            assert_eq!(base["installationKnown"], true);
            eprintln!(
                "{module}/{source} {} {}",
                result["rows"], result["warnings"]
            );
        }
        assert_eq!(call("status", json!({})), initial);
    }
    app.shutdown().unwrap();
}
