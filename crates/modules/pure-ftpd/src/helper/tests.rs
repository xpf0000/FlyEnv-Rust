//! Fixed fixture files and a test-owned Unix peer. These tests never construct Darwin.
use super::*;
use serde_json::json;
use std::{
    fs,
    io::{Read, Write},
    os::unix::{
        fs::{PermissionsExt, symlink},
        net::UnixListener,
    },
    thread,
    time::{Duration, Instant},
};

fn fixture() -> Result<(tempfile::TempDir, Endpoint, UnixListener)> {
    let home =
        tempfile::Builder::new()
            .prefix("ftp-peer-")
            .tempdir_in(if cfg!(target_os = "macos") {
                "/private/tmp"
            } else {
                "/tmp"
            })?;
    let key = home.path().join("fixture.key");
    fs::write(&key, [0; 32])?;
    fs::set_permissions(key, fs::Permissions::from_mode(0o600))?;
    let socket = home.path().join("peer.sock");
    let listener = UnixListener::bind(&socket)?;
    fs::set_permissions(socket, fs::Permissions::from_mode(0o600))?;
    listener.set_nonblocking(true)?;
    let endpoint = Endpoint::fixture(home.path());
    Ok((home, endpoint, listener))
}

#[cfg(test)]
fn serve(
    listener: &UnixListener,
    functions: &[&str],
    mut respond: impl FnMut(&Value) -> Option<Value>,
) {
    let mut nonces = std::collections::HashSet::new();
    for &function in functions {
        #[cfg(target_os = "linux")]
        if function == "health" {
            continue;
        }
        let until = Instant::now() + Duration::from_secs(5);
        let mut stream = loop {
            match listener.accept() {
                Ok((s, _)) => break s,
                Err(error)
                    if error.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < until =>
                {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(error) => panic!("fixture missing {function}: {error}"),
            }
        };
        stream.set_nonblocking(false).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut bytes = Vec::new();
        let mut buffer = [0; 1024];
        let request: Value = loop {
            let count = stream.read(&mut buffer).unwrap();
            assert!(count > 0 && bytes.len() < 1_048_576);
            bytes.extend_from_slice(&buffer[..count]);
            if let Ok(value) = serde_json::from_slice(&bytes) {
                break value;
            }
        };
        assert_eq!(request["function"], function);
        assert!(nonces.insert(request["nonce"].as_str().unwrap().to_owned()));
        assert_eq!(request["sig"].as_str().unwrap().len(), 64);
        assert_eq!(request["clientPid"], std::process::id());
        if matches!(function, "version" | "health") {
            assert_eq!(request["module"], "helper");
            assert_eq!(request["args"], json!([]));
        } else {
            assert_eq!(request["module"], "ftp");
        }
        if let Some(reply) = respond(&request) {
            let bytes = serde_json::to_vec(&reply).unwrap();
            for chunk in bytes.chunks(13) {
                stream.write_all(chunk).unwrap()
            }
        }
    }
}

#[cfg(test)]
fn success(r: &Value) -> Value {
    // SAFETY: getuid has no arguments or failure mode.
    let uid = unsafe { libc::getuid() };
    let data = match r["function"].as_str().unwrap() {
        "version" => json!(50),
        "health" => {
            json!({"healthy":true,"policyUID":uid,"policyVersion":50,"version":50,"pid":std::process::id()})
        }
        "start" => {
            assert_eq!(
                r["args"],
                json!([{"bin":"/test/pure-ftpd","config":"Bind 127.0.0.1,2121","users":""}])
            );
            json!(32123)
        }
        "stop" => {
            assert_eq!(r["args"], json!([]));
            json!(0)
        }
        "refreshUsers" => {
            assert_eq!(r["args"], json!([{"users":"fixture"}]));
            json!(true)
        }
        _ => panic!("unexpected request"),
    };
    json!({"key":r["key"],"code":0,"data":data})
}

#[test]
fn signed_health_precedes_each_fixed_ftp_action() -> Result<()> {
    let (_home, endpoint, listener) = fixture()?;
    let peer = thread::spawn(move || {
        serve(
            &listener,
            &[
                "version",
                "health",
                "start",
                "version",
                "health",
                "refreshUsers",
                "version",
                "health",
                "stop",
            ],
            |r| Some(success(r)),
        )
    });
    assert_eq!(
        endpoint.start(Path::new("/test/pure-ftpd"), "Bind 127.0.0.1,2121", "")?,
        32123
    );
    endpoint.refresh("fixture")?;
    assert_eq!(endpoint.stop()?, None);
    peer.join().unwrap();
    Ok(())
}

#[test]
fn invalid_credentials_or_oversized_inputs_never_connect() -> Result<()> {
    let (home, endpoint, listener) = fixture()?;
    let key = home.path().join("fixture.key");
    let oversized = "\n".repeat(600 * 1024);
    assert_eq!(
        endpoint.refresh(&oversized).unwrap_err().code,
        "helperInput"
    );
    fs::write(&key, [0; 31])?;
    assert_eq!(endpoint.stop().unwrap_err().code, "helperUnavailable");
    fs::remove_file(&key)?;
    assert!(endpoint.stop().is_err());
    fs::write(home.path().join("other"), [0; 32])?;
    symlink("other", &key)?;
    assert!(endpoint.stop().is_err());
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    Ok(())
}

#[test]
#[cfg(target_os = "macos")]
fn health_mismatch_stops_before_ftp_dispatch() -> Result<()> {
    for (name, value) in [
        ("policyVersion", json!(49)),
        ("version", json!(49)),
        ("healthy", json!(false)),
        ("pid", json!(0)),
        ("policyUID", Value::Null),
    ] {
        let (_home, endpoint, listener) = fixture()?;
        let peer = thread::spawn(move || {
            serve(&listener, &["version", "health"], |r| {
                let mut result = success(r);
                if r["function"] == "health" {
                    result["data"][name] = value.clone();
                }
                Some(result)
            })
        });
        assert_eq!(endpoint.stop().unwrap_err().code, "helperUnavailable");
        peer.join().unwrap();
    }
    Ok(())
}

#[test]
fn no_replay_or_sensitive_detail_after_mutating_request() -> Result<()> {
    for mode in ["closed", "wrong-key", "malformed", "rejected"] {
        let (_home, endpoint, listener) = fixture()?;
        let peer = thread::spawn(move || {
            serve(&listener, &["version", "health", "stop"], |r| {
                if r["function"] != "stop" {
                    return Some(success(r));
                }
                match mode {
                    "closed" => None,
                    "wrong-key" => Some(json!({"key":"different","code":0,"data":123})),
                    "malformed" => Some(json!({"key":r["key"],"code":0,"data":-1})),
                    _ => Some(json!({"key":r["key"],"code":1,"msg":"private-example"})),
                }
            });
            listener
        });
        let err = endpoint.stop().unwrap_err();
        assert_eq!(
            err.code,
            if mode == "rejected" {
                "helperRejected"
            } else {
                "helperUncertain"
            }
        );
        assert!(!err.message.contains("private-example"));
        assert_eq!(
            peer.join().unwrap().accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
    Ok(())
}

#[test]
fn existing_job_conflicts_are_distinct_from_other_start_failures() -> Result<()> {
    for (msg, code) in [
        (
            "FTP is already managed; stop before starting",
            "helperConflict",
        ),
        (
            "FTP job already exists; explicit administrator migration required: private-example",
            "helperConflict",
        ),
        (
            "FTP is already managed; stop before starting extra",
            "helperRejected",
        ),
        ("private-example", "helperRejected"),
        (
            "unsupported or invalid root FTP option: private-example",
            "helperInput",
        ),
        ("invalid or duplicate FTP account", "helperInput"),
        ("FTP requires executable Mach-O, not script", "helperInput"),
        (
            "FTP startup not verified; managed intent retained: private-example",
            "helperRejected",
        ),
    ] {
        let (_home, endpoint, listener) = fixture()?;
        let peer = thread::spawn(move || {
            serve(&listener, &["version", "health", "start"], |r| {
                if r["function"] == "start" {
                    Some(json!({"key": r["key"], "code": 1, "msg": msg}))
                } else {
                    Some(success(r))
                }
            })
        });
        let err = endpoint
            .start(Path::new("/test/pure-ftpd"), "Bind 127.0.0.1,2121", "")
            .unwrap_err();
        assert_eq!(err.code, code);
        assert!(!err.message.contains("private-example"));
        peer.join().unwrap();
    }
    Ok(())
}

#[test]
fn malformed_probe_does_not_request_installation_or_send_a_business_request() -> Result<()> {
    let (_home, endpoint, listener) = fixture()?;
    let peer = thread::spawn(move || {
        serve(&listener, &["version"], |_| {
            Some(json!({"key":"different", "code":0,"data":51}))
        });
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    });
    assert_eq!(
        endpoint.refresh("test").unwrap_err().code,
        "helper_execution_failed"
    );
    peer.join().unwrap();
    Ok(())
}
