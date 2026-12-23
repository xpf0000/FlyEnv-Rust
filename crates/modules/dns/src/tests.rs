use super::*;
use hickory_proto::{
    op::{Message, Query},
    rr::{Name, RData, RecordType},
};
use std::{fs, net::UdpSocket, time::Duration};

#[cfg(test)]
fn dns(root: &Path, chinese: bool) -> Dns {
    Dns::new(root, chinese, Arc::new(|| Ok(Arc::default()))).unwrap()
}
#[test]
fn localized_config_revision_and_missing_backup() {
    let root = tempfile::tempdir().unwrap();
    let app = dns(root.path(), true);
    let first = app.read().unwrap();
    assert!(first.text.contains("223.5.5.5"));
    assert_eq!(app.default_text().unwrap().unwrap(), first.text);
    app.save(r#"{"bind":"127.0.0.1","extra":true}"#, &first.revision)
        .unwrap();
    assert!(app.save("{}", &first.revision).is_err());
    fs::remove_file(app.owner.path.join(DEFAULT)).unwrap();
    drop(app);
    let app = dns(root.path(), false);
    assert!(app.read().unwrap().text.contains("extra"));
    assert!(app.default_text().unwrap().is_none());
    let file = app.read().unwrap();
    app.save("invalid", &file.revision).unwrap();
    assert!(app.status(Some(Action::Start)).is_err());
    assert!(!app.status(None).unwrap().running);
}
#[cfg(test)]
fn request(port: u16, host: &str) -> Message {
    let mut message = Message::new();
    message
        .set_id(911)
        .add_query(Query::query(Name::from_ascii(host).unwrap(), RecordType::A));
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    socket.connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    socket.send(&message.to_vec().unwrap()).unwrap();
    let mut buf = [0; 2048];
    let n = socket.recv(&mut buf).unwrap();
    Message::from_vec(&buf[..n]).unwrap()
}
#[cfg(test)]
fn lifecycle(port: u16) {
    let root = tempfile::tempdir().unwrap();
    let mut app = dns(root.path(), false);
    let initial = app.read().unwrap();
    assert!(initial.text.contains("1.1.1.1"));
    app.save(r#"{"bind":"127.0.0.1","resolveIP":{"*.dns-fixture.test":"192.0.2.4","host.dns-fixture.test":"192.0.2.5"}}"#,&initial.revision).unwrap();
    let other = UdpSocket::bind((Ipv4Addr::LOCALHOST, port)).unwrap();
    app.port = other.local_addr().unwrap().port();
    assert_eq!(
        app.status(Some(Action::Start)).err().unwrap().code,
        "portInUse"
    );
    assert!(!app.status(None).unwrap().running);
    let addr = other.local_addr().unwrap();
    drop(other);
    for action in [Action::Start, Action::Start, Action::Restart] {
        assert!(app.status(Some(action)).unwrap().running);
        for (name, octet) in [
            ("host.dns-fixture.test", 5),
            ("alpha.beta.dns-fixture.test", 4),
        ] {
            let reply = request(addr.port(), name);
            assert_eq!(reply.id(), 911);
            let record = &reply.answers()[0];
            assert_eq!(record.ttl(), 60);
            assert_eq!(
                record.data(),
                &RData::A(hickory_proto::rr::rdata::A::new(192, 0, 2, octet))
            );
        }
    }
    assert!(!app.status(Some(Action::Stop)).unwrap().running);
    assert_eq!(app.history.lock().unwrap().len(), 6);
    assert_eq!(
        app.history.lock().unwrap()[0].host,
        "alpha.beta.dns-fixture.test"
    );
    assert!(app.status(Some(Action::Start)).unwrap().running);
    app.shutdown().unwrap();
    let _rebound = UdpSocket::bind(addr).unwrap();
}
#[test]
fn loopback_restarts_and_never_touches_another_owner() {
    lifecycle(0)
}
#[test]
#[ignore = "requires available macOS loopback UDP port 53"]
fn real_loopback_dns_port() {
    lifecycle(53)
}

#[test]
fn exact_resolve_ip_key_and_actual_bind_error() {
    let root = tempfile::tempdir().unwrap();
    let mut app = dns(root.path(), false);
    let current = app.read().unwrap();
    assert!(current.text.contains("\"resolveIP\""));
    let file = app
        .save(
            r#"{"bind":"127.0.0.1","resolveIP":{"test.example":"127.0.0.1"}}"#,
            &current.revision,
        )
        .unwrap();
    assert_eq!(
        app.settings().unwrap().resolve_ip["test.example"],
        Ipv4Addr::LOCALHOST
    );
    app.port = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    app.status(Some(Action::Start)).unwrap();
    let file = app.save(r#"{"bind":"0.0.0.0"}"#, &file.revision).unwrap();
    assert_eq!(app.status(None).unwrap().bind, Some(Ipv4Addr::LOCALHOST));
    app.save("{", &file.revision).unwrap();
    assert!(app.status(Some(Action::Restart)).is_err());
    assert!(!app.status(None).unwrap().running);
    let _released = UdpSocket::bind((Ipv4Addr::LOCALHOST, app.port)).unwrap();
}
#[test]
#[ignore = "checks bind permission on macOS loopback port 53 only"]
fn macos_listener_permission() {
    let root = tempfile::tempdir().unwrap();
    let app = dns(root.path(), false);
    let current = app.read().unwrap();
    app.save(
        r#"{"bind":"127.0.0.1","resolveIP":{"test.example":"127.0.0.1"}}"#,
        &current.revision,
    )
    .unwrap();
    match app.status(Some(Action::Start)) {
        Ok(status) => {
            assert!(status.running);
            assert_eq!(request(53, "test.example").answers().len(), 1);
            app.shutdown().unwrap();
            eprintln!("local DNS query on 53 succeeded");
        }
        Err(err) => {
            assert!(matches!(err.code, "permission" | "portInUse"), "{err:?}");
            assert!(!app.status(None).unwrap().running);
            eprintln!("listener unavailable, failure reported: {err}");
        }
    }
}
