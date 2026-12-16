use super::*;
use std::os::unix::fs::symlink;
#[test]
fn destinations() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    for (client, expected) in [
        ("claudeCode", ".claude/CLAUDE.md"),
        ("codex", ".codex/AGENTS.md"),
        ("antigravity", ".gemini/GEMINI.md"),
        ("copilotCli", ".copilot/copilot-instructions.md"),
        ("openCode", ".config/opencode/AGENTS.md"),
        ("kimi", ".kimi-code/AGENTS.md"),
    ] {
        let result = install(&[json!(client), json!("zh")], home, |_| None).unwrap();
        assert_eq!(result["path"], json!(home.join(expected)));
        assert!(
            fs::read_to_string(home.join(expected))
                .unwrap()
                .contains(super::super::rules(true).trim())
        );
    }
    let args = [json!("copilotCli"), json!("en"), json!(home)];
    assert_eq!(
        install(&args, home, |_| None).unwrap()["path"],
        json!(
            home.canonicalize()
                .unwrap()
                .join(".github/copilot-instructions.md")
        )
    );
    fs::write(home.join("AGENTS.override.md"), "prior").unwrap();
    assert_eq!(
        install(&[json!("codex"), json!("en")], home, |_| Some(
            home.to_owned()
        ))
        .unwrap()["path"],
        json!(home.join("AGENTS.override.md"))
    );
}
#[test]
fn parallel_append_once() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("AGENTS.md");
    fs::write(&file, "prior").unwrap();
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| append(&file, "new", 4096).unwrap());
        }
    });
    assert_eq!(
        fs::read_to_string(file).unwrap(),
        format!("prior\n\n{START}\nnew\n{END}\n")
    );
}
#[test]
fn reject_preserving_original() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("AGENTS.md");
    for bytes in [
        START.as_bytes().to_vec(),
        vec![65; 32760],
        vec![255, 254],
        format!("{END}{START}").into_bytes(),
    ] {
        fs::write(&file, &bytes).unwrap();
        assert!(append(&file, "text", 32768).is_err());
        assert_eq!(fs::read(&file).unwrap(), bytes);
    }
    let link = root.path().join("link");
    symlink(&file, &link).unwrap();
    assert_eq!(append(&link, "new", 32768), Err(UNAVAILABLE));
    assert_eq!(
        install(&[json!("generic"), json!("en")], root.path(), |_| None),
        Err(INVALID)
    );
    assert_eq!(
        install(
            &[json!("codex"), json!("en"), json!("relative")],
            root.path(),
            |_| None
        ),
        Err("rules_invalid_project")
    );
}

#[test]
fn external_lock_does_not_defer_writes_past_timeout() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("AGENTS.md");
    fs::write(&path, "prior").unwrap();
    let owner = File::open(&path).unwrap();
    owner.try_lock().unwrap();
    assert_eq!(append(&path, "new", 4096), Err(UNAVAILABLE));
    drop(owner);
    assert_eq!(fs::read_to_string(&path).unwrap(), "prior");
}
