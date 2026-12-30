//! Confirm the wire boundary against the local read-only authoritative file.
//! Assertion messages never print system hosts contents.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::fs;
use std::os::unix::fs::{MetadataExt, symlink};

#[test]
fn a_cold_startup_receipt_does_not_initialize_a_dormant_site_store() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap().join("app");
    let app = AppContext::open(root.clone()).unwrap();
    let route = "hosts.ext.syncSiteHosts";
    assert!(!root.join("hosts").exists());
    assert_eq!(app.request(route, "{}").unwrap(), "true");
    assert!(app.request(route, r#"{"path":"other"}"#).is_err());
    assert!(!root.join("hosts").exists());
    assert!(!root.join("app.hosts.txt").exists());
}

#[test]
#[ignore = "reads the real macOS hosts file through the application boundary"]
fn actual_route_has_fixed_read_identity_and_keeps_private_registration_failures_separate() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap().join("app");
    let app = AppContext::open(root.clone()).unwrap();
    let path = "/private/etc/hosts";
    let before = fs::read(path).unwrap();
    let stat = fs::metadata(path).unwrap();
    let outside = tmp.path().join("other");
    fs::write(&outside, "unique isolated external review fixture").unwrap();
    let route = "hosts.ext.systemHostsPreview";
    for args in [
        json!({"path": outside}),
        json!({"entries":"fixture.invalid"}),
    ] {
        assert!(app.request(route, &args.to_string()).is_err());
    }
    let preview = || -> Value { serde_json::from_str(&app.request(route, "{}").unwrap()).unwrap() };
    let first = preview();
    assert_eq!(first["path"], path);
    assert!(first["content"].as_str().unwrap().as_bytes() == before);
    let registry = root.join("hosts/host.json");
    fs::remove_file(&registry).unwrap();
    symlink(&outside, &registry).unwrap();
    let partial = preview();
    assert!(partial["content"].as_str().unwrap().as_bytes() == before);
    assert!(partial["error"].is_string() && partial["merged"].is_null());
    assert!(fs::read(&outside).unwrap() == b"unique isolated external review fixture");
    fs::remove_file(&registry).unwrap();
    fs::write(&registry, "[]").unwrap();
    let restored = preview();
    assert!(restored["error"] == first["error"] && restored["merged"] == first["merged"]);
    assert!(fs::read(path).unwrap() == before);
    let after = fs::metadata(path).unwrap();
    assert_eq!(
        (stat.dev(), stat.ino(), stat.mtime(), stat.mtime_nsec()),
        (after.dev(), after.ino(), after.mtime(), after.mtime_nsec())
    );
}

#[test]
fn startup_refreshes_private_mappings_independently_of_network_and_clipboard() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap().join("app");
    let registry = root.join("hosts/host.json");
    let mappings = root.join("app.hosts.txt");
    let prefs = root.join("site-network.json");
    let rows = json!([
        {"id":1,"name":"z.test","alias":"c.test\na.test\nlocalhost\nsub.localhost"},
        {"id":2,"name":"b.test","alias":"a.test\n127.0.0.1\n::1","type":"tomcat"},
        {"id":3,"name":"skip.test","legacyReview":true}
    ]);
    fs::create_dir_all(registry.parent().unwrap()).unwrap();
    fs::write(root.join("hosts/initialized"), b"").unwrap();
    fs::write(&registry, rows.to_string()).unwrap();
    let settings = |ipv6| {
        fs::write(
            &prefs,
            json!({"enabled":false,"writeHosts":false,"ipv6":ipv6}).to_string(),
        )
        .unwrap();
    };
    let open = || AppContext::open(root.clone()).unwrap();
    settings(false);
    let app = open();
    let ipv4 =
        "127.0.0.1     a.test\n127.0.0.1     c.test\n127.0.0.1     z.test\n127.0.0.1     b.test";
    assert_eq!(fs::read_to_string(&mappings).unwrap(), ipv4);
    let first = fs::metadata(&mappings).unwrap().ino();
    let text = app.request("hosts.ext.copySiteMappings", "{}").unwrap();
    assert_eq!(
        serde_json::from_str::<String>(&text).unwrap(),
        "127.0.0.1     z.test c.test a.test localhost sub.localhost\n127.0.0.1     b.test a.test 127.0.0.1 ::1"
    );
    drop(app);
    drop(open());
    assert_eq!(fs::metadata(&mappings).unwrap().ino(), first);
    assert_eq!(fs::read_to_string(&registry).unwrap(), rows.to_string());
    settings(true);
    drop(open());
    let both = ["a.test", "c.test", "z.test", "b.test"]
        .map(|s| format!("127.0.0.1     {s}\n::1     {s}"))
        .join("\n");
    assert_eq!(fs::read_to_string(&mappings).unwrap(), both);
    fs::write(&registry, "[").unwrap();
    drop(open());
    assert_eq!(fs::read_to_string(&mappings).unwrap(), both);
    fs::write(&registry, "[]").unwrap();
    drop(open());
    assert_eq!(fs::read(&mappings).unwrap(), b"");
    fs::remove_file(&mappings).unwrap();
    let outside = tmp.path().join("unrelated");
    fs::write(&outside, b"untouched").unwrap();
    symlink(&outside, &mappings).unwrap();
    let app = open();
    assert_eq!(
        app.request("hosts.ext.copySiteMappings", "{}").unwrap(),
        "\"\""
    );
    assert_eq!(fs::read(&outside).unwrap(), b"untouched");
    assert!(mappings.is_symlink());
}
