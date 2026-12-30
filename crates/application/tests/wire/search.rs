//! Exercise the same registered routes for a focused smoke test and for the wire samples.
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::path::Path;

#[path = "elasticsearch.rs"]
mod elasticsearch;
#[path = "meilisearch.rs"]
mod meilisearch;

pub(super) fn add_samples(app: &AppContext, root: &Path, modules: &mut Value) {
    modules["elasticsearch"] = elasticsearch::samples(app, root);
    modules["meilisearch"] = meilisearch::samples(app, root);
    #[cfg(target_os = "macos")]
    {
        modules["zincsearch"] = zincsearch_samples(app);
    }
    #[cfg(unix)]
    {
        let query = json!({"attempted":false});
        let initiated = |args: &Value| -> bool {
            serde_json::from_str(
                &app.request("typesense.ext.brewInitiated", &args.to_string())
                    .unwrap(),
            )
            .unwrap()
        };
        assert!(!initiated(&query));
        assert!(initiated(&json!({"attempted":true})));
        let saved = initiated(&query);
        assert!(saved);
        assert!(
            app.request(
                "typesense.ext.brewInitiated",
                r#"{"attempted":false,"tap":"other/tap"}"#
            )
            .is_err()
        );
        modules["typesense"] = json!({"brewInitiated":{"args":query,"result":saved}});
    }
    #[cfg(not(unix))]
    {
        modules["typesense"] = json!({"brewInitiated":{"args":{"attempted":false},"result":false}});
    }

    #[cfg(unix)]
    let stopped = super::cancelled_transfer();
    #[cfg(unix)]
    for flag in [
        "elasticsearch",
        "meilisearch",
        "typesense",
        #[cfg(target_os = "macos")]
        "zincsearch",
    ] {
        let local = format!("{flag}.ext.localReleases");
        assert_eq!(app.request(&local, "{}").unwrap(), "[]");
        assert!(
            app.request(&local, r#"{"url":"file:///unlisted"}"#)
                .is_err()
        );
        modules[flag]["localReleases"] = json!({"args":{},"result":[
            {"version":"1.24.0","url":"https://example.com/asset","installed":false,"managed":false},
            {"version":"1.24.1","url":"https://example.com/other","installed":true,"managed":true,"removalIdentity":"snapshot"}
        ]});
        let route = format!("{flag}.ext.transfers");
        let cancel = format!("{flag}.ext.cancelTransfer");
        assert_eq!(app.request(&route, "{}").unwrap(), "[]");
        assert!(app.request(&route, r#"{"unknown":true}"#).is_err());
        assert!(
            app.request(&cancel, r#"{"version":"1.0","unknown":true}"#)
                .is_err()
        );
        assert!(app.request(&cancel, r#"{"version":"1.0"}"#).is_err());
        modules[flag]["transfers"] = json!({"args":{},"result":[stopped]});
        modules[flag]["cancelTransfer"] = json!({"args":{"version":"0.0.3"},"result":stopped});
    }
}

#[cfg(target_os = "macos")]
fn zincsearch_samples(app: &AppContext) -> Value {
    let config: Value = serde_json::from_str(
        &app.request("zincsearch.configRead", r#"{"target":"config"}"#)
            .unwrap(),
    )
    .unwrap();
    assert!(
        config["path"]
            .as_str()
            .unwrap()
            .ends_with("/zincsearch/zincsearch.env")
    );
    assert!(
        app.request("zincsearch.configRead", r#"{"target":"../../outside.env"}"#)
            .is_err()
    );
    assert!(
        app.request("zincsearch.ext.webUrl", r#"{"port":4080}"#)
            .is_err()
    );
    let url: Option<String> =
        serde_json::from_str(&app.request("zincsearch.ext.webUrl", "{}").unwrap()).unwrap();
    assert!(url.is_none());
    json!({"webUrl":{"args":{},"result":url}})
}

#[test]
#[cfg(unix)]
fn registered_search_routes() {
    let root = tempfile::tempdir().unwrap();
    let app = AppContext::open(root.path().into()).unwrap();
    let mut modules = json!({});
    add_samples(&app, root.path(), &mut modules);
    assert_eq!(
        modules["elasticsearch"]["enableDevelopment"]["result"]["enabled"],
        true
    );
    assert_eq!(modules["typesense"]["brewInitiated"]["result"], true);
    assert!(
        modules["meilisearch"]["documentTarget"]["result"]["directory"]
            .as_str()
            .unwrap()
            .ends_with("/1.24")
    );
    assert_eq!(
        modules.get("zincsearch").is_some(),
        cfg!(target_os = "macos")
    );
}
