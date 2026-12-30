//! Exercise the production key, kernel peer, signed request and reply path on private sockets.
use super::*;
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    os::unix::{fs::PermissionsExt, net::UnixListener},
};

fn exercise<T>(
    mut replies: impl FnMut(usize, &Value, &Path) -> Vec<u8> + Send,
    count: usize,
    action: impl FnOnce(&Endpoint) -> T,
) -> T {
    let dir = tempfile::Builder::new()
        .prefix("hlp")
        .tempdir_in("/tmp")
        .unwrap();
    let endpoint = Endpoint::fixture(&dir.path().canonicalize().unwrap());
    fs::write(&endpoint.key, [1; 32]).unwrap();
    fs::set_permissions(&endpoint.key, fs::Permissions::from_mode(0o600)).unwrap();
    let listener = UnixListener::bind(&endpoint.socket).unwrap();
    fs::set_permissions(&endpoint.socket, fs::Permissions::from_mode(0o600)).unwrap();
    listener.set_nonblocking(true).unwrap();
    std::thread::scope(|scope| {
        let key_path = &endpoint.key;
        let service = scope.spawn(move || {
            for i in 0..count {
                let until = Instant::now() + Duration::from_secs(4);
                let mut socket = loop {
                    match listener.accept() {
                        Ok((s, _)) => break s,
                        Err(e)
                            if e.kind() == std::io::ErrorKind::WouldBlock
                                && Instant::now() < until =>
                        {
                            std::thread::sleep(Duration::from_millis(5));
                        }
                        Err(e) => panic!("missing request {i}: {e}"),
                    }
                };
                socket.set_nonblocking(false).unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                let request = serde_json::Deserializer::from_reader(&socket)
                    .into_iter::<Value>()
                    .next()
                    .unwrap()
                    .unwrap();
                assert_eq!(request["clientPid"], std::process::id());
                assert_eq!(request["sig"].as_str().unwrap().len(), 64);
                socket.write_all(&replies(i, &request, key_path)).unwrap();
            }
            // Keep the listener live until the expected requests complete.
            listener
        });
        let result = action(&endpoint);
        let listener = service.join().unwrap();
        assert!(listener.accept().is_err(), "unexpected replay");
        result
    })
}

fn response(request: &Value, data: Value) -> Vec<u8> {
    json!({"key":request["key"],"code":0,"data":data})
        .to_string()
        .into_bytes()
}

#[cfg(target_os = "macos")]
#[test]
fn peer_change_before_health_is_terminal_without_sending_or_retrying() {
    use std::io::Read;
    let dir = tempfile::Builder::new()
        .prefix("hlp")
        .tempdir_in("/tmp")
        .unwrap();
    let endpoint = Endpoint::fixture(&dir.path().canonicalize().unwrap());
    fs::write(&endpoint.key, [1; 32]).unwrap();
    fs::set_permissions(&endpoint.key, fs::Permissions::from_mode(0o600)).unwrap();
    let listener = UnixListener::bind(&endpoint.socket).unwrap();
    fs::set_permissions(&endpoint.socket, fs::Permissions::from_mode(0o600)).unwrap();
    listener.set_nonblocking(true).unwrap();
    // The listener is this test process. Simulate version coming from a
    // different process, then use the real kernel identity for health.
    let version_pid = std::process::id() + 1;
    let error = wait(
        || {
            endpoint
                .call::<Value>("helper", "health", &[], Some(version_pid))
                .map(|_| ())
                .map_err(check_error)
        },
        || Duration::ZERO,
        |_| panic!("peer replacement must not retry"),
    )
    .unwrap_err();
    assert_eq!(error.code, "helper_health_invalid");
    let (mut rejected, _) = listener.accept().unwrap();
    assert_eq!(rejected.read(&mut [0]).unwrap(), 0);
    assert!(listener.accept().is_err());
}

#[test]
fn maintenance_probes_the_platform_specific_contract() {
    let count = if cfg!(target_os = "macos") { 2 } else { 1 };
    // SAFETY: getuid takes no arguments.
    let uid = unsafe { libc::getuid() };
    let valid = json!({"healthy":true,"pid":std::process::id(),"version":51,"policyUID":uid,"policyVersion":51});
    let probe = |health: Value| {
        exercise(
            |index, request, _| {
                assert_eq!(request["module"], "helper");
                assert_eq!(
                    request["function"],
                    if index == 0 { "version" } else { "health" }
                );
                response(
                    request,
                    if index == 0 {
                        json!(VERSION)
                    } else {
                        health.clone()
                    },
                )
            },
            count,
            check_endpoint,
        )
    };
    probe(valid.clone()).unwrap();
    if cfg!(target_os = "linux") {
        assert_eq!(
            exercise(|_, q, _| response(q, json!(51)), 1, check_endpoint)
                .unwrap_err()
                .code,
            "helper_version_mismatch"
        );
    }
    if cfg!(target_os = "macos") {
        let mut missing_uid = valid.clone();
        missing_uid.as_object_mut().unwrap().remove("policyUID");
        assert_eq!(
            probe(missing_uid).unwrap_err().code,
            "helper_health_invalid"
        );
        for (field, value) in [
            ("healthy", json!(false)),
            ("pid", json!(0)),
            ("pid", json!(std::process::id() + 1)),
            ("policyUID", json!(uid + 1)),
            ("policyVersion", json!(50)),
            ("version", json!(52)),
        ] {
            let mut invalid = valid.clone();
            invalid[field] = value;
            assert_eq!(probe(invalid).unwrap_err().code, "helper_health_invalid");
        }
    }
    assert_eq!(
        exercise(|_, q, _| response(q, json!(50)), 1, check_endpoint)
            .unwrap_err()
            .code,
        "helper_version_mismatch"
    );
}

#[test]
fn only_lost_probe_connections_are_retryable() {
    for (reply, code) in [
        ("", "helper_pipe_unreachable"),
        ("{}", "helper_execution_failed"),
        (
            r#"{"key":"wrong","code":0,"data":51}"#,
            "helper_execution_failed",
        ),
        (
            r#"{"key":"REQUEST","code":1,"msg":"invalid signature"}"#,
            "helper_signature_invalid",
        ),
    ] {
        assert_eq!(
            exercise(
                |_, q, _| reply
                    .replace("REQUEST", q["key"].as_str().unwrap())
                    .into_bytes(),
                1,
                check_endpoint
            )
            .unwrap_err()
            .code,
            code
        );
    }
    exercise(
        |_, _, _| unreachable!(),
        0,
        |e| {
            fs::write(&e.key, [1; 31]).unwrap();
            assert_eq!(check_endpoint(e).unwrap_err().code, "helper_key_invalid");
            fs::write(&e.key, [1; 32]).unwrap();
            fs::set_permissions(&e.key, fs::Permissions::from_mode(0o644)).unwrap();
            assert_eq!(check_endpoint(e).unwrap_err().code, "helper_key_invalid");
            let invalid = e.business_peer(&[51]).unwrap_err();
            assert_eq!(invalid.code, "helperUnavailable");
            assert_eq!(json!(invalid)["causeCode"], "helper_key_invalid");
            fs::remove_file(&e.key).unwrap();
            assert_eq!(check_endpoint(e).unwrap_err().code, "helper_key_missing");
            let missing = e.call::<Value>("host", "readHosts", &[], None).unwrap_err();
            assert_eq!(json!(missing)["causeCode"], "helper_key_missing");
        },
    );
}

#[test]
fn only_explicit_pre_dispatch_refusal_resigns_exactly_once() {
    let send = |e: &Endpoint| e.call::<Value>("host", "readHosts", &[], None);
    for (reply, code) in [
        ("", "helperUncertain"),
        ("{", "helperUncertain"),
        (
            r#"{"key":"wrong","code":1,"msg":"invalid signature"}"#,
            "helperUncertain",
        ),
        (
            r#"{"key":"REQUEST","code":1,"msg":"signature error after action"}"#,
            "helperRejected",
        ),
    ] {
        assert_eq!(
            exercise(
                |_, q, _| reply
                    .replace("REQUEST", q["key"].as_str().unwrap())
                    .into_bytes(),
                1,
                send
            )
            .unwrap_err()
            .code,
            code
        );
    }
    for allow in [true, false] {
        let mut first = Value::Null;
        let outcome = exercise(
            |i, q, key| {
                assert_eq!(q["function"], "readHosts");
                if i == 0 {
                    first = q.clone();
                    fs::write(key, [2; 32]).unwrap();
                } else {
                    for field in ["nonce", "key", "sig"] {
                        assert_ne!(first[field], q[field]);
                    }
                    if allow {
                        return response(q, json!(true));
                    }
                }
                json!({"key":q["key"],"code":1,"msg":"invalid signature"})
                    .to_string()
                    .into_bytes()
            },
            2,
            send,
        );
        if allow {
            assert_eq!(outcome.unwrap().1, true);
        } else {
            let error = outcome.unwrap_err();
            assert_eq!(error.code, "helperUnavailable");
            assert_eq!(json!(error)["causeCode"], "helper_signature_invalid");
        }
    }
}

#[test]
fn rejected_versions_and_invalid_frames_do_not_all_request_repair() {
    for (message, check, business) in [
        (
            "unsupported request",
            "helper_execution_failed",
            "helper_execution_failed",
        ),
        (
            "invalid signature",
            "helper_signature_invalid",
            "helperUnavailable",
        ),
        (
            "missing trusted roots",
            "helper_acl_invalid",
            "helper_acl_invalid",
        ),
    ] {
        let reject = |_: usize, request: &Value, _: &Path| {
            json!({"key": request["key"], "code":1, "msg":message})
                .to_string()
                .into_bytes()
        };
        assert_eq!(exercise(reject, 1, check_endpoint).unwrap_err().code, check);
        let error = exercise(reject, 1, |e| e.business_peer(&[51])).unwrap_err();
        assert_eq!(error.code, business);
        if business == "helperUnavailable" {
            assert_eq!(json!(error)["causeCode"], check);
        } else {
            assert!(json!(error).get("causeCode").is_none());
        }
    }
    let error = exercise(|_, _, _| b"{}".to_vec(), 1, |e| e.business_peer(&[51])).unwrap_err();
    assert_eq!(error.code, "helper_execution_failed");
    #[cfg(target_os = "macos")]
    assert_eq!(
        exercise(
            |i, q, _| {
                if i == 0 {
                    response(q, json!(51))
                } else {
                    json!({"key":q["key"], "code":1,"msg":"unexpected state"})
                        .to_string()
                        .into_bytes()
                }
            },
            2,
            check_endpoint
        )
        .unwrap_err()
        .code,
        "helper_health_invalid"
    );
}
