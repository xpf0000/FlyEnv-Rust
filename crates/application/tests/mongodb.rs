#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{env, path::PathBuf};

fn call(app: &AppContext, route: &str, args: Value) -> Value {
    serde_json::from_str(
        &app.request(route, &args.to_string())
            .unwrap_or_else(|e| panic!("{route}: {e}")),
    )
    .unwrap()
}
fn bins() -> [PathBuf; 2] {
    ["FLYENV_TEST_MONGODB_7", "FLYENV_TEST_MONGODB_8"].map(|n| {
        PathBuf::from(env::var_os(n).unwrap())
            .canonicalize()
            .unwrap()
    })
}

#[test]
#[ignore = "requires two real MongoDB server installations"]
fn installed_query_detects_both_real_servers_and_restores_explicit_preference() {
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path().join("data");
    let bins = bins();
    let dirs = bins.iter().map(|b| b.parent().unwrap()).collect::<Vec<_>>();
    let a = AppContext::open(data.clone()).unwrap();
    assert!(!data.join("mongodb").exists());
    assert_eq!(
        call(&a, "mongodbPreferences.get", json!({}))["selected"],
        ""
    );
    let rows = call(
        &a,
        "application.installed",
        json!({"mode":"refresh","targets":[{"module":"mongodb","dirs":dirs}]}),
    );
    assert_eq!(rows[0]["state"], "ready");
    for b in &bins {
        assert!(
            rows[0]["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["bin"] == b.to_str().unwrap())
        );
    }
    call(
        &a,
        "mongodbPreferences.save",
        json!({"selected":bins[1],"dirs":dirs,"notes":{}}),
    );
    a.shutdown().unwrap();
    drop(a);
    let reopened = AppContext::open(data).unwrap();
    assert_eq!(
        call(&reopened, "mongodbPreferences.get", json!({}))["selected"],
        bins[1].to_str().unwrap()
    );
    reopened.shutdown().unwrap();
}
