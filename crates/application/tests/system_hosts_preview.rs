//! Confirm the wire boundary against the local read-only authoritative file.
//! Assertion messages never print system hosts contents.
#![cfg(target_os = "macos")]
use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::fs;
use std::os::unix::fs::{MetadataExt, symlink};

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
