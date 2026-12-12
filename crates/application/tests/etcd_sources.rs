//! Normal macOS module routes. Never invoke a system package mutation.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::json;

#[test]
fn restrict_sources_and_require_exact_confirmation_before_managed_delete() {
    let root = tempfile::tempdir().unwrap();
    let app = AppContext::open(root.path().into()).unwrap();
    let call = |name: &str, args: serde_json::Value| app.request(name, &args.to_string());
    assert_eq!(
        call("etcd.packageCatalog", json!({"source":"port"}))
            .unwrap_err()
            .code,
        "unsupported_capability"
    );
    for confirmation in [None, Some("force delete"), Some("Force Delete ")] {
        let mut args = json!({"version":"3.6.14","confirmed":true});
        if let Some(text) = confirmation {
            args["confirmation"] = text.into()
        }
        assert_eq!(
            call("etcd.uninstall", args).unwrap_err().code,
            "confirmation"
        );
    }
    assert_eq!(
        call(
            "etcd.uninstall",
            json!({"version":"3.6.14","confirmation":"Force Delete","confirmed":false})
        )
        .unwrap_err()
        .code,
        "confirmation"
    );
    assert_eq!(
        call(
            "etcd.uninstall",
            json!({"version":"3.6.14","confirmation":"Force Delete","confirmed":true})
        )
        .unwrap_err()
        .code,
        "ownership"
    );
    assert_eq!(
        call("etcd.download", json!({"version":"../data"}))
            .unwrap_err()
            .code,
        "catalog"
    );
    app.shutdown().unwrap();
}
