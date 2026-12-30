//! The UI deadline is independent of the authenticated pipe's lifetime.
//! A late result releases the matching write. Resource expiry alone does not.
use flyenv_shared::{Error, Result};
use sha2_11::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    path::Path,
    sync::{Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};

type Stamp = [u8; 32];
static PENDING: Mutex<BTreeSet<Stamp>> = Mutex::new(BTreeSet::new());
const GRACE: Duration = Duration::from_secs(600);

pub(super) fn stamp(
    root: &Path,
    action: &str,
    payload: Option<&serde_json::Value>,
) -> Option<Stamp> {
    let mut hash = Sha256::new();
    hash.update(root.as_os_str().as_encoded_bytes());
    if matches!(action, "loginLocal" | "loginUac" | "loginHelper") {
        let login = payload?;
        hash.update(b"\0login\0");
        hash.update([u8::from(login["enabled"].as_bool()?)]);
        hash.update(login["executable"].as_str()?.as_bytes());
    } else if matches!(action, "shellLocal" | "shellHelper" | "shellUac") {
        // There is exactly one fixed runtime per root, including when
        // Documents has moved since a timed-out submission.
        hash.update(b"\0shell");
    } else if matches!(action, "pathLocal" | "pathUac" | "pathHelper") {
        let input = payload?;
        if let Some(alias) = input["aliasDir"].as_str() {
            hash.update(b"\0alias\0");
            hash.update(alias.as_bytes());
            return Some(hash.finalize().into());
        }
        hash.update(b"\0path\0");
        hash.update(input["expectedPath"].as_str()?.as_bytes());
        hash.update(b"\0");
        for (i, entry) in input["paths"].as_array()?.iter().enumerate() {
            if i != 0 {
                hash.update(b";")
            }
            hash.update(entry.as_str()?.as_bytes());
        }
    } else if matches!(
        action,
        "certificateLocal" | "certificateUac" | "certificateHelper"
    ) {
        let item = payload?;
        if item["install"] != true {
            return None;
        }
        hash.update(b"\0certificate\0");
        hash.update(item["fingerprint"].as_str()?.as_bytes());
    } else if let Some(hosts) = payload {
        if hosts["method"] != "writeFileByRoot" && hosts["method"] != "writeBufferBase64ByRoot" {
            return None;
        }
        // The same mutation cannot be resubmitted through a different method.
        if let Some(role) = hosts.get("role") {
            hash.update(b"\0document\0");
            hash.update(role.as_str()?.as_bytes());
            hash.update(b"\0");
            hash.update(hosts["path"].as_str()?.to_ascii_lowercase().as_bytes());
            hash.update(b"\0");
        } else {
            hash.update(b"\0hosts\0");
        }
        hash.update(hosts["expected"].as_str()?.as_bytes());
        hash.update(b"\0");
        hash.update(hosts["data"].as_str()?.as_bytes());
    } else if matches!(action, "recoverUac" | "recoverHelper") {
        hash.update(b"\0directory");
    } else {
        // Maintenance has its own SID mutex. Read-only requests can be repeated.
        return None;
    }
    Some(hash.finalize().into())
}

// Validate the authenticated *business* outcome inside the worker, before
// releasing its stamp. The original caller can have already timed out.
pub(super) fn verify(
    action: &str,
    payload: Option<&serde_json::Value>,
    changed: Option<bool>,
    data: Option<&str>,
) -> Result<()> {
    let confirmed = if matches!(
        action,
        "loginLocal"
            | "loginUac"
            | "loginHelper"
            | "pathLocal"
            | "pathUac"
            | "pathHelper"
            | "shellLocal"
            | "shellHelper"
            | "shellUac"
    ) {
        changed == Some(true)
    } else if matches!(
        action,
        "certificateLocal" | "certificateUac" | "certificateHelper"
    ) {
        match payload.and_then(|value| value["install"].as_bool()) {
            Some(true) => changed == Some(true),
            Some(false) => changed.is_some(),
            None => false,
        }
    } else if payload.is_some_and(|value| {
        value["method"] == "writeBufferBase64ByRoot"
            && value["role"] == "selected-image"
            && value["expected"]
                .as_str()
                .is_some_and(|v| v.starts_with("create."))
    }) {
        data == Some("changed")
    } else if payload.is_some_and(|value| {
        value["method"] == "writeFileByRoot" || value["method"] == "writeBufferBase64ByRoot"
    }) {
        matches!(data, Some("changed" | "unchanged"))
    } else {
        true
    };
    if !confirmed {
        return Err(Error::new(
            "helperUncertain",
            "No confirmed Windows action result",
        ));
    }
    Ok(())
}

// The installer owns a longer-lived result channel. A missing receipt does
// not imply that installation failed or that a second attempt is safe.
pub(super) fn timeout(operation: &str, fallback: &str) -> Error {
    Error::new(
        "elevation_status_timeout",
        if operation == "repair" {
            "No authenticated installation result was received. The installer may still be finishing; no installation files were removed."
        } else {
            fallback
        },
    )
}

pub(super) fn run<T: Send + 'static>(
    operation: &str,
    key: Option<Stamp>,
    wait: Duration,
    action: impl FnOnce(Instant) -> Result<T> + Send + 'static,
) -> Result<T> {
    let missing = || timeout(operation, "The Windows action may still be completing");
    if let Some(key) = key
        && !flyenv_shared::lock(&PENDING)?.insert(key)
    {
        return Err(missing());
    }
    let deadline = Instant::now() + wait;
    let (send, receive) = mpsc::channel();
    let worker = thread::Builder::new()
        .name("windows-authorization".into())
        .spawn(move || {
            let result = action(deadline + GRACE);
            if let Some(key) = key
                && !matches!(&result, Err(error)
            if matches!(error.code,"elevation_status_timeout" | "helperUncertain"))
            {
                PENDING
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(&key);
            }
            // A caller which has already timed out must never get a second outcome.
            send.send(result)
        });
    if let Err(error) = worker {
        if let Some(key) = key {
            flyenv_shared::lock(&PENDING)?.remove(&key);
        }
        return Err(Error::new("elevation_launch_failed", error));
    }
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() || crate::command::check_active().is_err() {
            return Err(missing());
        }
        match receive.recv_timeout(remaining.min(Duration::from_millis(40))) {
            Ok(reply) => return reply,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(missing()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn new_previews_must_be_published_while_existing_identical_files_can_be_unchanged() {
        let mut preview = json!({"method":"writeBufferBase64ByRoot","role":"selected-image",
            "expected":"create.0123456789abcdef12345678"});
        for route in ["hostsUac", "hostsHelper"] {
            assert_eq!(
                verify(route, Some(&preview), None, Some("unchanged"))
                    .unwrap_err()
                    .code,
                "helperUncertain"
            );
            verify(route, Some(&preview), None, Some("changed")).unwrap();
        }
        preview["expected"] = json!("0123456789abcdef12345678.0123456789abcdef0000000000000000");
        verify("hostsHelper", Some(&preview), None, Some("unchanged")).unwrap();
    }

    #[test]
    fn document_receipts_bind_the_role_and_path_across_routes() {
        let dir = tempfile::tempdir().unwrap();
        let mut doc = json!({"method":"writeFileByRoot","expected":"identity","data":"value",
            "role":"php-ini","path":"C:/D/app/php/8.4/php.ini"});
        let key = stamp(dir.path(), "hostsUac", Some(&doc)).unwrap();
        assert_eq!(Some(key), stamp(dir.path(), "hostsHelper", Some(&doc)));
        doc["path"] = json!("C:/D/app/php/8.5/php.ini");
        assert_ne!(Some(key), stamp(dir.path(), "hostsHelper", Some(&doc)));
        doc["path"] = json!("C:/D/app/php/8.4/php.ini");
        doc["role"] = json!("php-error");
        assert_ne!(Some(key), stamp(dir.path(), "hostsHelper", Some(&doc)));
    }

    #[test]
    fn login_and_hosts_hold_uncertain_receipts_across_routes() {
        let dir = tempfile::tempdir().unwrap();
        let login = json!({"enabled": true, "executable": "C:\\App\\FlyEnv.exe"});
        let login_key = stamp(dir.path(), "loginLocal", Some(&login)).unwrap();
        for operation in ["loginUac", "loginHelper"] {
            assert_eq!(Some(login_key), stamp(dir.path(), operation, Some(&login)));
        }
        let mut disable = login.clone();
        disable["enabled"] = false.into();
        assert_ne!(
            Some(login_key),
            stamp(dir.path(), "loginLocal", Some(&disable))
        );
        let hosts = json!({"method":"writeFileByRoot","expected":"original","data":"replacement"});
        let hosts_key = stamp(dir.path(), "hostsExit", Some(&hosts)).unwrap();
        let wait = Duration::from_secs(2);
        for (key, operation, payload, changed, data) in [
            (login_key, "loginHelper", login, Some(false), None),
            (hosts_key, "hostsUac", hosts, None, Some("unexpected")),
        ] {
            let first = payload.clone();
            let error = run(operation, Some(key), wait, move |_| {
                verify(operation, Some(&first), changed, data)?;
                Ok(true)
            })
            .unwrap_err();
            assert_eq!(error.code, "helperUncertain");
            assert!(run::<()>(operation, Some(key), wait, |_| panic!("no duplicate")).is_err());
            assert!(PENDING.lock().unwrap().remove(&key));
            let receipt = if key == login_key {
                (Some(true), None)
            } else {
                (None, Some("unchanged"))
            };
            assert!(
                run(operation, Some(key), wait, move |_| {
                    verify(operation, Some(&payload), receipt.0, receipt.1)?;
                    Ok(true)
                })
                .unwrap()
            );
            assert!(!PENDING.lock().unwrap().contains(&key));
        }
        assert!(verify("repair", None, Some(false), None).is_ok());
        assert!(
            verify(
                "hostsHelper",
                Some(&json!({"method":"readFileByRoot"})),
                None,
                Some("id.body")
            )
            .is_ok()
        );
    }

    #[test]
    fn partial_profile_receipts_cannot_release_an_uncertain_shell_install() {
        let root = Path::new("profile");
        let request = json!({"script":"bin/flyenv.ps1"});
        let stamp_key = stamp(root, "shellLocal", Some(&request)).unwrap();
        for method in ["shellLocal", "shellUac", "shellHelper"] {
            assert_eq!(stamp(root, method, Some(&request)), Some(stamp_key));
            assert!(verify(method, Some(&request), None, None).is_err());
            assert!(verify(method, Some(&request), Some(false), None).is_err());
            assert!(verify(method, Some(&request), Some(true), None).is_ok());
        }
    }

    #[test]
    fn only_certificate_imports_reserve_the_fingerprint_across_all_methods() {
        let root = Path::new("profile");
        let query = json!({"install":false,"fingerprint":"one"});
        let add = json!({"install":true,"fingerprint":"one"});
        let key = stamp(root, "certificateHelper", Some(&add)).unwrap();
        for mode in ["certificateHelper", "certificateLocal", "certificateUac"] {
            assert_eq!(stamp(root, mode, Some(&query)), None);
            assert_eq!(stamp(root, mode, Some(&add)), Some(key));
            assert!(verify(mode, Some(&query), Some(false), None).is_ok());
            assert!(verify(mode, Some(&query), None, None).is_err());
            assert!(verify(mode, Some(&add), Some(false), None).is_err());
            assert!(verify(mode, Some(&add), Some(true), None).is_ok());
        }
    }

    #[test]
    fn uncertain_path_cannot_be_replayed_as_a_different_route_or_segmentation() {
        let root = Path::new("profile");
        let input = json!({"expectedPath":";old;", "paths":["", "a", "b", ""]});
        let original = stamp(root, "pathUac", Some(&input)).unwrap();
        let next = json!({"expectedPath":";old;", "paths":[";a;b;"]});
        assert_eq!(Some(original), stamp(root, "pathHelper", Some(&next)));
        assert_eq!(Some(original), stamp(root, "pathLocal", Some(&next)));
        let next = json!({"expectedPath":";OLD;", "paths":[";a;b;"]});
        assert_ne!(Some(original), stamp(root, "pathLocal", Some(&next)));
        assert_eq!(
            verify("pathUac", Some(&input), Some(false), None)
                .unwrap_err()
                .code,
            "helperUncertain"
        );
    }

    #[test]
    fn installer_timeout_preserves_the_original_advice_without_relabeling_business_errors() {
        for (operation, expected) in [
            (
                "repair",
                "No authenticated installation result was received. The installer may still be finishing; no installation files were removed.",
            ),
            ("hostsHelper", "The Windows action may still be completing"),
        ] {
            let failure = run(operation, None, Duration::ZERO, |_| Ok(true)).unwrap_err();
            assert_eq!(failure.code, "elevation_status_timeout");
            assert_eq!(failure.message, expected);
        }
    }

    #[test]
    fn only_verified_late_outcomes_release_pending_writes() {
        let dir = tempfile::tempdir().unwrap();
        let payload =
            json!({"method":"writeFileByRoot","expected":"original","data":"replacement"});
        let id = stamp(dir.path(), "hostsUac", Some(&payload)).unwrap();
        assert_eq!(Some(id), stamp(dir.path(), "hostsHelper", Some(&payload)));
        assert!(
            stamp(
                dir.path(),
                "hostsUac",
                Some(&json!({"method":"readFileByRoot"}))
            )
            .is_none()
        );
        let (resolve, result) = mpsc::channel();
        let wait = Duration::from_millis(20);
        let err = run("hostsUac", Some(id), wait, move |until| {
            assert!(until.saturating_duration_since(Instant::now()) > Duration::from_secs(590));
            result.recv_timeout(Duration::from_secs(5)).unwrap();
            Ok(true)
        })
        .unwrap_err();
        assert_eq!(err.code, "elevation_status_timeout");
        assert!(run::<()>("hostsUac", Some(id), wait, |_| panic!("no duplicate")).is_err());
        assert!(run("check", None, Duration::from_secs(2), |_| Ok(true)).unwrap());
        resolve.send(()).unwrap();
        let start = Instant::now();
        while PENDING.lock().unwrap().contains(&id) {
            assert!(start.elapsed() < Duration::from_secs(2));
            thread::yield_now();
        }
        assert!(!run("hostsUac", Some(id), Duration::from_secs(2), |_| Ok(false)).unwrap());
        let stale = stamp(dir.path(), "recoverUac", None);
        assert_eq!(stale, stamp(dir.path(), "recoverHelper", None));
        assert!(
            run::<()>("recoverUac", stale, Duration::from_secs(2), |_| Err(
                timeout("recoverUac", "No receipt")
            ))
            .is_err()
        );
        assert!(run::<()>("recoverUac", stale, wait, |_| panic!("no proof, no retry")).is_err());
        assert!(PENDING.lock().unwrap().remove(&stale.unwrap()));
    }
}
