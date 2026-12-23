use super::*;
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
};

fn entry(id: &str) -> Value {
    json!({"id":id,"name":"Example","version":"1.2.3","artifact":{"url":"https://example.invalid/file","sha256":"A".repeat(64)}})
}
#[cfg(test)]
fn catalog(rows: &[Value], official: bool) -> Option<Vec<MarketItem>> {
    parse(
        &serde_json::to_vec(&json!({"plugins":rows})).unwrap(),
        if official { "first" } else { "other" },
        official,
    )
}

#[test]
fn aliases_drafts_and_future_api_are_not_interpreted_as_install_permissions() {
    let raw=br#"{"id":"p","name":"P","version":"next","description":{"zz":"first","aa":"second"},"downloadUrl":"http://127.0.0.1/package","official":true}"#;
    let single = parse(raw, "third", false).unwrap().pop().unwrap();
    assert!(single.compatible && !single.official && single.artifact_url.starts_with("http://"));
    assert_eq!(single.api_version, 0);
    assert_eq!(single.description_en, "first");
    assert_eq!(single.description_zh, "first");
    let mut legacy = entry("legacy");
    legacy["package"] = legacy["artifact"].take();
    legacy["description"] = json!({"en":"Hello","zh":"你好"});
    legacy["apiVersion"] = json!(3);
    let mut draft = entry("draft");
    draft["artifact"]["url"] = json!("");
    let rows = catalog(&[legacy, draft], true).unwrap();
    assert_eq!(rows.len(), 1);
    assert!(!rows[0].compatible);
    assert_eq!(rows[0].sha256, "A".repeat(64));
    let wire = serde_json::to_value(&rows[0]).unwrap();
    assert_eq!(wire["descriptionEn"], "Hello");
    assert_eq!(wire["descriptionZh"], "你好");
    assert_eq!(wire["apiVersion"], 3);
}

#[test]
fn a_bad_entry_invalidates_only_its_source() {
    for (key, value) in [
        ("id", json!("../other")),
        ("version", json!("")),
        ("name", json!("")),
        ("description", json!({})),
        ("description", json!({"en":""})),
        ("description", json!({"en":3})),
        ("apiVersion", json!(0)),
        ("apiVersion", json!("2")),
        ("apiVersion", json!(null)),
        ("apiVersion", json!(1.5)),
        ("artifact", json!({"url":"file:///tmp/package"})),
        (
            "artifact",
            json!({"url":"https://example.invalid","sha256":"x".repeat(64)}),
        ),
    ] {
        let mut invalid = entry("bad");
        invalid[key] = value;
        invalid["platforms"] = json!(["Windows"]);
        assert!(catalog(&[entry("ok"), invalid], true).is_none(), "{key}");
    }
}

#[test]
fn filter_platform_before_first_source_and_match_only_verified_installs() {
    let mut other = entry("foreign");
    other["platforms"] = json!(["Windows"]);
    let mut update = entry("same");
    update["version"] = json!("2.0.0");
    update["platforms"] = json!(["macOS"]);
    update["apiVersion"] = json!(2);
    let official = catalog(&[other, update], true).unwrap();
    let custom = catalog(&[entry("same"), entry("foreign"), entry("invalid")], false).unwrap();
    let item = |id: &str, version: &str, status, enabled| super::super::Item {
        id: id.into(),
        name: id.into(),
        version: version.into(),
        module: id.into(),
        api_version: 2,
        relative_path: "".into(),
        enabled_preference: Some(enabled),
        eligibility: status,
        executable: false,
    };
    let installed = Report {
        items: vec![
            item("same", "1.0.0", "metadataVerified", false),
            item("same", "0.1.0", "inactiveVersion", true),
            item("foreign", "1.2.3", "capabilitiesUnverified", true),
            item("invalid", "4", "installRecordMismatch", true),
        ],
        ..Report::default()
    };
    let rows = merge([official, custom], &installed);
    assert_eq!(rows.len(), 3);
    assert!(rows[0].official && rows[0].compatible && !rows[0].enabled);
    assert_eq!(rows[0].version, "2.0.0");
    assert_eq!(rows[0].installed, "1.0.0");
    assert_eq!(rows[1].source, "other");
    assert!(rows[1].enabled && !rows[1].official);
    assert!(rows[2].installed.is_empty() && !rows[2].enabled);
}

// No environment mutation: these fixtures may run beside other network tests.
#[cfg(test)]
fn server(body: String, status: u16) -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let handle = thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut bytes = [0u8; 4096];
        let mut size = 0;
        while !bytes[..size].windows(4).any(|v| v == b"\r\n\r\n") {
            let n = socket.read(&mut bytes[size..]).unwrap();
            assert!(n > 0);
            size += n;
        }
        write!(
            socket,
            "HTTP/1.1 {status} Fixture\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        String::from_utf8_lossy(&bytes[..size])
            .lines()
            .next()
            .unwrap()
            .to_owned()
    });
    (url, handle)
}
#[test]
fn failed_http_and_invalid_json_do_not_hide_a_working_source() -> Result<()> {
    let (official, first) = server(entry("unavailable").to_string(), 503);
    let (broken, second) = server("not json".into(), 200);
    let (third, last) = server(entry("available").to_string(), 200);
    let list = load(
        &official,
        &[broken, third.clone()],
        &Report::default(),
        None,
    )?;
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].source, third);
    assert_eq!(list[0].id, "available");
    assert!(!list[0].official);
    for handle in [first, second, last] {
        assert_eq!(handle.join().unwrap(), "GET / HTTP/1.1")
    }
    Ok(())
}
#[test]
fn explicit_proxy_applies_to_the_official_loopback_override() -> Result<()> {
    let (proxy, received) = server(entry("proxy").to_string(), 200);
    let registry = "http://127.0.0.1:1/registry.json";
    let rows = load(registry, &[], &Report::default(), Some(&proxy))?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, "proxy");
    assert!(rows[0].official);
    assert_eq!(received.join().unwrap(), format!("GET {registry} HTTP/1.1"));
    Ok(())
}
