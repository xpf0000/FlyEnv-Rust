use super::*;
use std::{fs, os::unix::fs::symlink};

#[test]
fn validate_all_saved_ids_and_preserve_content() {
    let mut catalog = json!({"version":1,"folders":[{"id":"a","name":"one","path":"relative (checked on open)","commands":[{"id":"b","description":"ls","command":" pwd\nls\n"}]}]});
    validate(&catalog).unwrap();
    catalog["folders"][0]["commands"][0]["id"] = json!("a");
    assert!(validate(&catalog).is_err());
    catalog["folders"][0]["commands"][0]["id"] = json!("b");
    for value in [json!(" "), json!(null), json!("pwd\u{0}"), json!(4)] {
        catalog["folders"][0]["commands"][0]["command"] = value;
        assert!(validate(&catalog).is_err())
    }
}

#[test]
fn malformed_data_never_becomes_first_use() {
    let home = tempfile::tempdir().unwrap();
    assert_eq!(
        read(home.path()).unwrap(),
        json!({"version":1,"folders":[]})
    );
    for raw in ["{", "null", "{}"] {
        fs::write(home.path().join(FILE), raw).unwrap();
        assert_eq!(read(home.path()).unwrap_err().code, "invalidCatalog");
        assert_eq!(fs::read_to_string(home.path().join(FILE)).unwrap(), raw);
    }
}
#[test]
fn rejects_before_os_dispatch() {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join("file");
    fs::write(&path, "fixture").unwrap();
    for input in [
        json!({"path":path}),
        json!({"path":""}),
        json!({"path":"."}),
        json!({"path":home.path().join("missing")}),
    ] {
        assert_eq!(terminal(&input).unwrap_err().code, "invalidDirectory")
    }
    for command in [json!(null), json!(false), json!("\0"), json!("\n\t")] {
        assert_eq!(
            terminal(&json!({"path":home.path(),"command":command}))
                .unwrap_err()
                .code,
            "invalidCommand"
        )
    }
}

#[test]
fn directory_quotes_and_multiline_are_guarded_in_a_private_shell() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let target = root.join("folder's \"test\" $HOME & \\ safe");
    fs::create_dir(&target).unwrap();
    let link = root.join("alias");
    symlink(&target, &link).unwrap();
    assert_eq!(
        shell(&json!({"path":link})).unwrap(),
        format!("cd -- '{}'", link.display())
    );
    let input = json!({"path":target,"command":"pwd -P > first\nprintf 'ok' > second"});
    let script = terminal(&input).unwrap();
    assert!(script.starts_with("tell application \"Terminal\"\nactivate\ndo script \"if cd -- '"));
    assert!(script.contains(r#"folder'\\''s \"test\" $HOME & \\ safe"#));
    let cmd = shell(&input).unwrap();
    let run = || {
        Command::new("/bin/sh")
            .current_dir(&root)
            .arg("-c")
            .arg(&cmd)
            .output()
            .unwrap()
    };
    assert!(run().status.success());
    assert_eq!(
        fs::read_to_string(target.join("first")).unwrap().trim(),
        target.to_str().unwrap()
    );
    assert_eq!(fs::read_to_string(target.join("second")).unwrap(), "ok");
    fs::rename(&target, root.join("moved")).unwrap();
    assert!(!run().status.success());
    assert!(!root.join("first").exists() && !root.join("second").exists());
}

#[test]
fn missing_link_target_is_not_first_use() {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join(FILE);
    symlink(home.path().join("missing"), &path).unwrap();
    assert_eq!(read(home.path()).unwrap_err().code, "invalidCatalog");
    assert!(path.is_symlink());
}
#[test]
fn cancellation_stops_only_the_launcher() {
    let token = flyenv_platform::command::Cancellation::default();
    let child = spawn(Command::new("/bin/sleep").arg("15"), "launchFailed").unwrap();
    let start = Instant::now();
    token.cancel();
    token.run(|| {
        assert_eq!(
            wait(child, "launchFailed").unwrap_err().code,
            "launchUnknown"
        );
        assert!(spawn(Command::new("/bin/sleep").arg("1"), "launchFailed").is_err());
    });
    assert!(start.elapsed() < Duration::from_secs(2));
}
