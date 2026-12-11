use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::{fs, path::Path};
use tempfile::tempdir;

fn read(app: &AppContext, cursor: &Value) -> Value {
    let bytes = app
        .request("application.log", &json!({ "cursor": cursor }).to_string())
        .unwrap();
    serde_json::from_str(&bytes).unwrap()
}

#[test]
fn visible_journal_records_real_service_failures_without_recording_input() {
    let temp = tempdir().unwrap();
    let home = temp.path().canonicalize().unwrap();
    let app = AppContext::open(home.clone()).unwrap();
    let log = home.join("app.log");
    assert_eq!(read(&app, &Value::Null)["exists"], false);
    assert!(!log.exists());
    assert!(
        app.request("application.log", r#"{"path":"elsewhere"}"#)
            .is_err()
    );
    let supplied = "secret-marker-in-an-unverified-filename";
    let args = json!({"bin": home.join(supplied)}).to_string();
    let failure = app.request("redis.start", &args).unwrap_err();
    let first = read(&app, &Value::Null);
    let line = first["text"].as_str().unwrap();
    assert!(
        line.contains(&format!("[error] : redis start: failed ({})", failure.code)),
        "{line}"
    );
    assert!(!line.contains(supplied));
    assert_eq!(line, fs::read_to_string(&log).unwrap());
    assert_eq!(app.application_log_for_reveal().unwrap(), log);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(log.metadata().unwrap().permissions().mode() & 0o777, 0o600);
    }
    let old_id = &first["cursor"]["id"];
    let old = home.join("previous.log");
    fs::rename(&log, &old).unwrap();
    fs::write(&log, "historic line without a final newline").unwrap();
    let replaced = read(&app, &first["cursor"]);
    assert_eq!(replaced["reset"], true);
    assert_eq!(
        app.request("application.clearLog", &json!({"id": old_id}).to_string())
            .unwrap_err()
            .code,
        "conflict"
    );
    app.request("redis.stop", "{}").unwrap();
    let incremental = read(&app, &replaced["cursor"]);
    assert_eq!(incremental["reset"], false);
    assert!(incremental["text"].as_str().unwrap().starts_with("\n["));
    assert!(
        incremental["text"]
            .as_str()
            .unwrap()
            .contains("[info] : redis stop: stopped")
    );
    app.request(
        "application.clearLog",
        &json!({"id": &incremental["cursor"]["id"]}).to_string(),
    )
    .unwrap();
    assert!(fs::read(&log).unwrap().is_empty());
    assert_eq!(fs::read_to_string(old).unwrap(), line);
    drop(app);
    let reopened = AppContext::open(home.clone()).unwrap();
    let history = "旧记录\n".repeat(18_000);
    fs::write(&log, &history).unwrap();
    let mut cursor = Value::Null;
    let mut displayed = String::new();
    loop {
        let chunk = read(&reopened, &cursor);
        let part = chunk["text"].as_str().unwrap();
        if part.is_empty() {
            break;
        }
        assert!(part.len() <= 65536);
        displayed.push_str(part);
        cursor = chunk["cursor"].clone();
    }
    assert_eq!(displayed, history);
}

#[cfg(unix)]
#[test]
fn outside_aliases_are_refused_by_read_reveal_append_and_clear() {
    use std::os::unix::fs::symlink;
    let private = tempdir().unwrap();
    let outside = tempdir().unwrap();
    let foreign = outside.path().join("foreign");
    fs::write(&foreign, "protected").unwrap();
    let app = AppContext::open(private.path().to_path_buf()).unwrap();
    let path = private.path().join("app.log");
    let assert_protected = |path: &Path| {
        assert!(app.request("application.log", "{}").is_err());
        assert!(app.application_log_for_reveal().is_err());
        assert!(
            app.request("application.clearLog", r#"{"id":"previous"}"#)
                .is_err()
        );
        let _ = app.request("redis.start", r#"{"bin":"/unverified"}"#);
        assert_eq!(fs::read_to_string(&foreign).unwrap(), "protected");
        fs::remove_file(path).unwrap();
    };
    symlink(&foreign, &path).unwrap();
    assert_protected(&path);
    fs::hard_link(&foreign, &path).unwrap();
    assert_protected(&path);

    let assigned = private.path().join("assigned");
    fs::create_dir(&assigned).unwrap();
    let pinned = AppContext::open(assigned.clone()).unwrap();
    fs::rename(&assigned, private.path().join("previous-root")).unwrap();
    symlink(outside.path(), &assigned).unwrap();
    assert!(pinned.request("application.log", "{}").is_err());
    assert!(pinned.application_log_for_reveal().is_err());
    assert!(!outside.path().join("app.log").exists());
}

#[test]
fn concurrent_writers_keep_records_and_a_locked_journal_does_not_block_service_control() {
    let temp = tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let path = root.join("app.log");
    std::thread::scope(|scope| {
        for index in 0..12 {
            let (file, home) = (&path, &root);
            scope.spawn(move || {
                flyenv_core::files::append_log_line(file, home, &format!("entry {index}")).unwrap();
            });
        }
    });
    let contents = fs::read_to_string(&path).unwrap();
    assert_eq!(contents.lines().count(), 12);
    for index in 0..12 {
        assert!(
            contents
                .lines()
                .any(|line| line == format!("entry {index}"))
        );
    }
    let app = AppContext::open(root.clone()).unwrap();
    fs::write(
        root.join("settings.json"),
        r##"{"locale":"zh-CN","theme":"dark","accent":"#409eff"}"##,
    )
    .unwrap();
    let held = fs::File::open(&path).unwrap();
    held.lock().unwrap();
    let error = app
        .request("redis.start", r#"{"bin":"/unverified"}"#)
        .unwrap_err();
    assert_ne!(error.code, "inUse");
    assert_eq!(fs::read_to_string(&path).unwrap(), contents);
    drop(held);
    app.request("redis.stop", "{}").unwrap();
    assert!(
        fs::read_to_string(&path)
            .unwrap()
            .contains("redis 停止: 已停止")
    );
}
