//! Invoke registered module routes without any install, update or mutation operation.
use flyenv_application::AppContext;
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
