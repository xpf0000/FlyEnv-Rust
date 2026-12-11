#![cfg(unix)]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, os::unix::fs::symlink, path::Path};

fn manifest(id: &str, version: &str) -> Value {
    json!({"apiVersion":1,"id":id,"name":id,"version":version,"description":{"en":"Private fixture"},"module":{"typeFlag":id,"platform":["macOS","Linux","Windows"]},"entry":{"fork":"bin/entry.js"}})
}
fn write(root: &Path, path: &str, m: &Value) -> String {
    let p = root.join("plugins").join(path);
    fs::create_dir_all(p.join("bin")).unwrap();
    fs::write(
        p.join("bin/entry.js"),
        "throw Error('No entry may be evaluated')",
    )
    .unwrap();
    let raw = m.to_string();
    fs::write(p.join("plugin.json"), &raw).unwrap();
    raw
}
fn record(id: &str, v: &str, raw: &str) -> Value {
    let token = format!(
        "{:x}",
        Sha256::digest(format!("fixture-identity:{id}:{v}:{raw}"))
    );
    json!({"activeVersion":v,"installToken":token,"enabled":false})
}
fn state(root: &Path, v: u8, records: &Value) {
    fs::write(
        root.join("plugins.json"),
        json!({"version":v,"plugins":records,"sources":["file:ignored"]}).to_string(),
    )
    .unwrap()
}
fn catalog(app: &AppContext) -> Value {
    serde_json::from_str(&app.request("plugins.catalog", "{}").unwrap()).unwrap()
}
fn status<'a>(report: &'a Value, path: &str) -> &'a str {
    report["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["relativePath"] == format!("plugins/{path}"))
        .unwrap()["eligibility"]
        .as_str()
        .unwrap()
}
#[test]
fn local_discovery_distinguishes_preference_identity_and_runtime_without_writes() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let app = AppContext::open(root.into()).unwrap();
    assert_eq!(catalog(&app), json!({"items":[],"diagnostics":[]}));
    assert!(!root.join("plugins").exists());
    let m = manifest("sample", "2.0.0");
    let raw = write(root, "sample/2.0.0", &m);
    write(root, "sample/1.0.0", &manifest("sample", "1.0.0"));
    write(root, "sample/2.0.0.backup-ignore", &m);
    write(root, "unrecorded", &manifest("new", "1.2.3"));
    let missing = catalog(&app);
    assert_eq!(status(&missing, "sample/2.0.0"), "notInstalled");
    assert_eq!(missing["items"].as_array().unwrap().len(), 3);
    assert!(!root.join("plugins.json").exists());
    let records = json!({"sample":record("sample","2.0.0",&raw)});
    state(root, 2, &records);
    assert_eq!(
        status(&catalog(&app), "sample/2.0.0"),
        "installIdentityUnavailable"
    );
    fs::write(root.join(".plugin-install-secret"), "enc:fixture-protected").unwrap();
    assert_eq!(
        status(&catalog(&app), "sample/2.0.0"),
        "installIdentityUnavailable"
    );
    fs::write(root.join(".plugin-install-secret"), "fixture-identity").unwrap();
    let ok = catalog(&app);
    assert_eq!(status(&ok, "sample/2.0.0"), "metadataVerified");
    assert_eq!(status(&ok, "sample/1.0.0"), "inactiveVersion");
    assert!(
        ok["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["executable"] == false)
    );
    assert!(!ok.to_string().contains("fixture-identity"));
    let active = ok["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["eligibility"] == "metadataVerified")
        .unwrap();
    assert_eq!(active["enabledPreference"], false);
    fs::write(
        root.join("plugins/sample/2.0.0/plugin.json"),
        format!("{raw}\n"),
    )
    .unwrap();
    assert_eq!(
        status(&catalog(&app), "sample/2.0.0"),
        "installRecordMismatch"
    );
    state(root, 1, &json!({"sample":{"activeVersion":"2.0.0"}}));
    let before = fs::read(root.join("plugins.json")).unwrap();
    assert_eq!(
        status(&catalog(&app), "sample/2.0.0"),
        "legacyLicenseMigrationRequired"
    );
    assert_eq!(before, fs::read(root.join("plugins.json")).unwrap());
    fs::write(root.join("plugins.json"), "{invalid").unwrap();
    assert_eq!(
        app.request("plugins.catalog", "{}").unwrap_err().code,
        "plugin_state"
    );
    assert_eq!(
        fs::read_to_string(root.join("plugins.json")).unwrap(),
        "{invalid"
    );
    state(root, 2, &records);
    assert!(
        app.request("plugins.catalog", r#"{"license":true}"#)
            .is_err()
    );
    assert!(
        app.request("plugins.catalog", r#"{"path":"/tmp"}"#)
            .is_err()
    );
    assert!(app.request("sample.ext.execute", "{}").is_err());
    assert_eq!(
        status(
            &catalog(&AppContext::open(root.into()).unwrap()),
            "sample/2.0.0"
        ),
        "installRecordMismatch"
    );
}
#[test]
fn reject_incompatible_manifests_aliases_and_replaced_roots_and_report_neighbors() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("home");
    fs::create_dir(&root).unwrap();
    let app = AppContext::open(root.clone()).unwrap();
    let mut p = manifest("foreign-os", "1.2.3");
    p["module"]["platform"] = json!(["Windows"]);
    write(&root, "os", &p);
    let mut p = manifest("foreign-cpu", "1.2.3");
    p["architecture"] = json!(["ia32"]);
    write(&root, "cpu", &p);
    let mut p = manifest("reserved", "1.2.3");
    p["module"]["typeFlag"] = json!("tomcat");
    write(&root, "reserved", &p);
    let p = manifest("dup", "1.0.0");
    let raw = write(&root, "duplicate-a", &p);
    write(&root, "duplicate-b", &p);
    let mut p = manifest("future", "1.0.0");
    p["apiVersion"] = json!(99);
    write(&root, "unsupported", &p);
    let mut p = manifest("dangling", "1.0.0");
    p["entry"]["fork"] = json!("../other");
    write(&root, "traversal", &p);
    let mut p = manifest("links", "1.0.0");
    p["entry"]["fork"] = json!("foreign/file");
    write(&root, "links", &p);
    let external = temp.path().join("outside");
    fs::create_dir(&external).unwrap();
    fs::write(external.join("file"), "fixture").unwrap();
    symlink(&external, root.join("plugins/links/foreign")).unwrap();
    write(&root, "linked-manifest", &manifest("linked", "1.0.0"));
    fs::hard_link(
        root.join("plugins/linked-manifest/plugin.json"),
        external.join("linked.json"),
    )
    .unwrap();
    fs::write(root.join(".plugin-install-secret"), "fixture-identity").unwrap();
    state(&root, 2, &json!({"dup":record("dup","1.0.0",&raw)}));
    let report = catalog(&app);
    assert_eq!(status(&report, "os"), "unsupportedPlatform");
    assert_eq!(status(&report, "cpu"), "unsupportedArchitecture");
    assert_eq!(status(&report, "reserved"), "reservedModule");
    assert_eq!(status(&report, "duplicate-a"), "identityConflict");
    assert_eq!(status(&report, "duplicate-b"), "identityConflict");
    for name in ["unsupported", "traversal", "links", "linked-manifest"] {
        assert!(
            report["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["path"] == format!("plugins/{name}"))
        );
    }
    fs::rename(root.join("plugins"), root.join("original")).unwrap();
    fs::create_dir(root.join("plugins")).unwrap();
    assert_eq!(
        app.request("plugins.catalog", "{}").unwrap_err().code,
        "ownership"
    );
    fs::remove_dir(root.join("plugins")).unwrap();
    fs::rename(root.join("original"), root.join("plugins")).unwrap();
    assert_eq!(catalog(&app), report);
    fs::rename(&root, temp.path().join("old")).unwrap();
    fs::create_dir(&root).unwrap();
    assert_eq!(
        app.request("plugins.catalog", "{}").unwrap_err().code,
        "ownership"
    );
}

fn declared(id: &str, tool: &str) -> Value {
    let mut m = manifest(id, "1.0.0");
    m["apiVersion"] = json!(2);
    m["runtime"] = json!({"mode":"dedicated","dataAccess":"exclusive"});
    m["mcp"] = json!({"audit":"metadata-volatile","tools":[{"name":tool,"description":"Local fixture","method":"query","inputSchema":{"type":"object"},"readOnly":true,"risky":false}]});
    m
}

#[test]
fn dedicated_declarations_and_shared_names_never_publish_callable_tools() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::write(root.join(".plugin-install-secret"), "fixture-identity").unwrap();
    let mut records = json!({});
    for id in ["first", "second"] {
        let raw = write(root, id, &declared(id, "shared_fixture"));
        records[id] = record(id, "1.0.0", &raw);
    }
    let single = declared("sole", "unique_fixture");
    let raw = write(root, "sole", &single);
    records["sole"] = record("sole", "1.0.0", &raw);
    let mut unresolved = declared("ref", "fixture_ref");
    unresolved["mcp"]["tools"][0]["inputSchema"]["$ref"] = json!("#/$defs/missing");
    write(root, "ref", &unresolved);
    write(root, "reserved", &declared("reserved", "start_service"));
    state(root, 2, &records);
    let app = AppContext::open(root.into()).unwrap();
    let report = catalog(&app);
    assert_eq!(status(&report, "sole"), "capabilitiesUnverified");
    assert_eq!(status(&report, "first"), "identityConflict");
    assert_eq!(status(&report, "second"), "identityConflict");
    assert_eq!(report["diagnostics"].as_array().unwrap().len(), 4);
    assert!(app.request("sole.ext.query", "{}").is_err());
    assert!(
        report["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["executable"] == false)
    );
}

#[test]
#[ignore = "tests/parity/verify-original-plugin-catalog.py prepares the pinned package manifests"]
fn pinned_source_manifests_are_discovered_without_loading_their_entries() {
    let root = std::env::var_os("FLYENV_PRIVATE_PLUGIN_FIXTURE")
        .map(std::path::PathBuf::from)
        .unwrap();
    assert!(root.join(".pinned-test-root").is_file());
    let expected: Value =
        serde_json::from_slice(&fs::read(root.join("expected.json")).unwrap()).unwrap();
    let app = AppContext::with_registry(root, Default::default());
    let report = catalog(&app);
    assert_eq!(report["diagnostics"], json!([]));
    assert_eq!(
        report["items"].as_array().unwrap().len(),
        expected.as_object().unwrap().len()
    );
    for row in report["items"].as_array().unwrap() {
        assert_eq!(
            row["eligibility"],
            expected[row["id"].as_str().unwrap()],
            "{row}"
        );
        assert_eq!(row["executable"], false);
    }
}
