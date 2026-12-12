//! Terminal.app is replaced at the native dispatch boundary for every test.
#![cfg(target_os = "macos")]
#[path = "fixtures/project_opener.rs"]
mod project_opener;

use flyenv_application::AppContext;
use flyenv_shared::Error;
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    time::Duration,
};

const RUN: &str = "fixture.ext.projectTerminal";

fn project(dir: &Path) -> Value {
    json!({"id":"test","comment":"","path":dir,"binBin":"","binVersion":"","binPath":"",
        "isService":true,"commandType":"command","runCommand":"exec /bin/sleep 15","runFile":"",
        "projectPort":3000,"additionalProjectPorts":[3010],"configPath":[],"logPath":[],
        "pidPath":"","isSudo":false,"envVarType":"none","envVar":"","envFile":"","runInTerminal":true})
}

fn call(app: &AppContext, op: &str, body: &str) -> Value {
    serde_json::from_str(&app.request(&format!("fixture.ext.{op}"), body).unwrap()).unwrap()
}

fn register(app: &AppContext, root: &Path, row: &Value) -> String {
    fs::write(root.join("fixture/projects.json"), json!([row]).to_string()).unwrap();
    let list = call(app, "projects", "{}");
    assert_eq!(list["items"][0]["runInTerminal"], false);
    json!({"id":row["id"],"revision":list["revision"]}).to_string()
}

#[test]
fn terminal_intent_is_one_shot_and_does_not_own_a_pid() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let (ready, received) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    let wait = Mutex::new(wait);
    let app = project_opener::app(&root, None, move |cmd| {
        assert_eq!(cmd.get_program(), "/usr/bin/osascript");
        ready.send(()).unwrap();
        wait.lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(5))
            .unwrap();
        Ok(())
    });
    let row = project(&root);
    let args = register(&app, &root, &row);
    let file = root.join("fixture/projects.json");
    let original = fs::read(&file).unwrap();
    std::thread::scope(|scope| {
        let pending = scope.spawn(|| app.request(RUN, &args));
        received.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(app.request(RUN, &args).unwrap_err().code, "busy");
        release.send(()).unwrap();
        assert_eq!(pending.join().unwrap().unwrap(), "true");
    });
    let state = &call(&app, "projectStatuses", "{}")[0];
    assert_eq!(state["state"], "stopped");
    assert!(state["pid"].is_null());
    assert_eq!(state["generation"], 0);
    assert!(!root.join("fixture/project-logs").exists());
    assert_eq!(fs::read(&file).unwrap(), original);
    let id = r#"{"id":"test"}"#;
    let started = call(&app, "projectStart", id);
    assert_eq!(started["state"], "running");
    assert_eq!(app.request(RUN, &args).unwrap_err().code, "running");
    assert_eq!(call(&app, "projectStatuses", "{}")[0], started);
    assert_eq!(call(&app, "projectStop", id)["state"], "stopped");
    assert!(received.try_recv().is_err());
    app.shutdown().unwrap();
    assert_eq!(app.request(RUN, &args).unwrap_err().code, "closed");
}

#[test]
fn stale_or_unsupported_registrations_never_dispatch_or_clear_a_pid_file() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let app = project_opener::app(&root, None, |_| panic!("unexpected terminal dispatch"));
    let stale = r#"{"id":"test","revision":"old"}"#;
    assert!(app.request(RUN, stale).is_err());
    assert!(!root.join("fixture/projects.json").exists());
    let base = project(&root);
    let body = register(&app, &root, &base);
    let mut forged: Value = serde_json::from_str(&body).unwrap();
    for key in [
        "command",
        "path",
        "envVar",
        "binBin",
        "runCommand",
        "isSudo",
    ] {
        forged[key] = json!("untrusted");
        assert_eq!(
            app.request(RUN, &forged.to_string()).unwrap_err().code,
            "argument"
        );
        forged.as_object_mut().unwrap().remove(key);
    }
    forged["id"] = json!("other");
    assert_eq!(
        app.request(RUN, &forged.to_string()).unwrap_err().code,
        "missing"
    );
    assert_eq!(call(&app, "projectStatuses", "{}"), json!([]));
    let pid = root.join("keep.pid");
    fs::write(&pid, "12345").unwrap();
    for (field, value, code) in [
        ("isService", json!(false), "argument"),
        ("isSudo", json!(true), "unsupported_config"),
        ("pidPath", json!(pid), "unsupported_config"),
        ("commandType", json!("file"), "argument"),
        ("runCommand", json!("  "), "argument"),
        ("binBin", json!("/unverified"), "selection"),
        ("id", json!("../invalid"), "projects"),
    ] {
        let mut row = base.clone();
        row[field] = value;
        let args = register(&app, &root, &row);
        assert_eq!(app.request(RUN, &body).unwrap_err().code, "conflict");
        assert_eq!(app.request(RUN, &args).unwrap_err().code, code);
    }
    let dir = root.join("dir");
    std::os::unix::fs::symlink(&root, &dir).unwrap();
    let args = register(&app, &root, &project(&dir));
    assert_eq!(app.request(RUN, &args).unwrap_err().code, "ownership");
    assert_eq!(fs::read_to_string(pid).unwrap(), "12345");
    assert!(!root.join("fixture/project-terminal").exists());
}

#[test]
fn cleanup_does_not_change_the_dispatch_result_or_replay_it() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let attempts = Arc::new(AtomicUsize::new(0));
    let counter = attempts.clone();
    let app = project_opener::app(&root, None, move |cmd| {
        let n = counter.fetch_add(1, Ordering::Relaxed);
        let path = Path::new(cmd.get_args().next().unwrap());
        assert_eq!(
            fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        if n >= 2 {
            // Preserve the original inode and prevent the normal unlink.
            fs::rename(path, path.with_extension("moved")).unwrap();
            fs::create_dir(path).unwrap();
        }
        if n.is_multiple_of(2) {
            Err(Error::new("terminal", "dispatch failed"))
        } else {
            Ok(())
        }
    });
    let args = register(&app, &root, &project(&root));
    let cache = root.join("fixture/project-terminal");
    for n in 0usize..4 {
        let result = app.request(RUN, &args);
        if n.is_multiple_of(2) {
            assert_eq!(result.unwrap_err().message, "dispatch failed");
        } else {
            assert_eq!(result.unwrap(), "true");
        }
        assert_eq!(attempts.load(Ordering::Relaxed), n + 1);
        for entry in fs::read_dir(&cache).unwrap() {
            assert!(n >= 2);
            let path = entry.unwrap().path();
            if path.is_file() {
                assert_eq!(fs::metadata(path).unwrap().len(), 0);
            }
        }
    }
}

#[test]
fn shutdown_seals_admission_and_waits_for_terminal_cleanup() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let (signal, progress) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    let wait = Mutex::new(wait);
    let app = project_opener::app(&root, None, move |_| {
        signal.send(()).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while flyenv_platform::command::check_active().is_ok() {
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(5));
        }
        signal.send(()).unwrap();
        wait.lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(5))
            .unwrap();
        Err(Error::new("closing", "dispatch interrupted"))
    });
    let args = register(&app, &root, &project(&root));
    std::thread::scope(|scope| {
        let pending = scope.spawn(|| app.request(RUN, &args));
        progress.recv_timeout(Duration::from_secs(5)).unwrap();
        let shutting_down = scope.spawn(|| app.shutdown());
        progress.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(app.request(RUN, &args).unwrap_err().code, "closing");
        assert!(!shutting_down.is_finished());
        release.send(()).unwrap();
        assert_eq!(pending.join().unwrap().unwrap_err().code, "closing");
        shutting_down.join().unwrap().unwrap();
    });
    assert_eq!(app.request(RUN, &args).unwrap_err().code, "closed");
    assert_eq!(
        fs::read_dir(root.join("fixture/project-terminal"))
            .unwrap()
            .count(),
        0
    );
}
