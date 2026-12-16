use super::*;
use rusqlite::Connection;
use serde_json::json;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
};
use tempfile::TempDir;

fn fixture(client: Client) -> Result<(TempDir, Paths)> {
    let dir = tempfile::tempdir()?;
    let paths = Paths::fixture(client, dir.path().canonicalize()?)?;
    fs::create_dir_all(&paths.data)?;
    Ok((dir, paths))
}

fn launch(mode: Mode, id: &str, work_dir: &str) -> Launch {
    Launch {
        mode,
        id: id.into(),
        work_dir: work_dir.into(),
    }
}
fn delete_ids(client: Client, paths: &Paths, ids: &[&str]) -> Result<Deleted> {
    delete(
        client,
        paths,
        Delete {
            ids: ids.iter().copied().map(String::from).collect(),
        },
    )
}

#[test]
fn id_dedup_prefers_valid_newer_timestamp_and_retains_first_tie() {
    let row = |id: &str, title: &str, time: &str| Record {
        row: Session {
            id: id.into(),
            title: title.into(),
            updated_at: time.into(),
            ..Default::default()
        },
        source: None,
    };
    let records = vec![
        row("a", "first", "2026-08-16T10:00:00Z"),
        row("b", "older", "invalid"),
        row("b", "newest", "2026-08-16T11:00:00Z"),
        row("b", "tie", "2026-08-16T13:00:00+02:00"),
        row("b", "old", "2026-08-16T09:00:00Z"),
        row("", "empty", "2026-08-16T12:00:00Z"),
    ];
    let rows = dedupe(records, true);
    assert_eq!(
        rows.iter().map(|s| s.title.as_str()).collect::<Vec<_>>(),
        ["newest", "first"]
    );
}

#[test]
fn codex_uses_exact_metadata_id_and_first_and_last_real_messages() -> Result<()> {
    let client = Client::Codex;
    let (_home, p) = fixture(client)?;
    let dir = p.data.join("sessions/2026/05");
    fs::create_dir_all(&dir)?;
    let cwd = p.home.join("work 'space $dir");
    fs::create_dir(&cwd)?;
    let cwd = cwd.to_str().unwrap();
    let meta = |id: &str| json!({"type":"session_meta","payload":{"id":id,"cwd":cwd}});
    let prompt = |text: &str| json!({"type":"response_item","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":text}]}});
    let mut lines = vec![meta("a").to_string(), "invalid".into()];
    for text in [
        " # instructions",
        "<system>",
        "AGENTS.md",
        "x<environment_context>",
        "x<permissions instructions>",
        "first",
        "last",
    ] {
        lines.push(prompt(text).to_string());
    }
    let selected = dir.join("other.jsonl");
    let adjacent = dir.join("a.jsonl");
    fs::write(&selected, lines.join("\n"))?;
    fs::write(&adjacent, meta("a2").to_string())?;
    let rows = list(client, &p)?;
    assert_eq!(rows.len(), 2);
    let row = rows.iter().find(|s| s.id == "a").unwrap();
    assert_eq!(row.title, "first");
    assert_eq!(row.last_prompt, "last");
    let command = prepare(client, &p, launch(Mode::Last, "", cwd))?;
    assert_eq!(command.args, ["resume", "--last"]);
    assert_eq!(command.cwd, PathBuf::from(cwd));
    assert_eq!(
        prepare(client, &p, launch(Mode::Resume, "a", cwd))?.args,
        ["resume", "a"]
    );
    assert!(prepare(client, &p, launch(Mode::Last, "a", cwd)).is_err());
    assert!(prepare(client, &p, launch(Mode::New, "", "/etc")).is_err());
    let out = delete_ids(client, &p, &["a", "a", "../a", "stale", ""])?;
    assert_eq!(out.deleted_ids, ["a"]);
    assert_eq!(out.failed_ids, ["../a", "stale", ""]);
    assert!(!selected.exists() && adjacent.exists());
    Ok(())
}

#[test]
fn claude_keeps_metadata_and_does_not_follow_links_on_partial_delete() -> Result<()> {
    let c = Client::ClaudeCode;
    let (_home, p) = fixture(c)?;
    let dir = p.data.join("projects/project");
    fs::create_dir_all(dir.join("ok"))?;
    fs::write(dir.join("ok/log"), "ok")?;
    let content =
        json!({"type":"user","message":{"content":[{"type":"text","text":"X".repeat(133)}]}});
    fs::write(dir.join("ok.jsonl"), content.to_string())?;
    fs::write(
        dir.join("bad.jsonl"),
        format!(
            "{content}\n{}\n{}",
            json!({"type":"ai-title","aiTitle":"title"}),
            json!({"type":"last-prompt","lastPrompt":"prompt"})
        ),
    )?;
    let outside = p.home.join("protected");
    fs::create_dir(&outside)?;
    fs::write(outside.join("keep.jsonl"), "{}")?;
    symlink(&outside, dir.join("bad"))?;
    symlink(&outside, p.data.join("projects/link"))?;
    symlink(outside.join("keep.jsonl"), dir.join("alias.jsonl"))?;
    let rows = list(c, &p)?;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].title, "title");
    assert_eq!(rows[0].last_prompt, "prompt");
    assert_eq!(rows[1].title.len(), 80);
    assert_eq!(rows[1].last_prompt.len(), 120);
    assert_eq!(
        prepare(c, &p, launch(Mode::Resume, "ok", ""))?.args,
        ["--resume", "ok"]
    );
    let out = delete_ids(c, &p, &["bad", "ok", "bad", "alias"])?;
    assert_eq!(out.deleted_ids, ["ok"]);
    assert_eq!(out.failed_ids, ["bad", "alias"]);
    assert!(dir.join("bad.jsonl").exists() && outside.join("keep.jsonl").exists());
    assert!(!dir.join("ok").exists() && !dir.join("ok.jsonl").exists());
    Ok(())
}

#[test]
fn kimi_skips_broken_state_keeps_index_and_prepares_export() -> Result<()> {
    let c = Client::Kimi;
    let (_home, p) = fixture(c)?;
    let dir = p.data.join("sessions/bucket");
    let cwd = p.home.to_str().unwrap();
    fs::write(
        p.data.join("session_index.jsonl"),
        format!("broken\n{}", json!({"sessionId":"one","workDir":cwd})),
    )?;
    fs::create_dir_all(dir.join("one"))?;
    fs::create_dir_all(dir.join("two"))?;
    fs::write(dir.join("one/state.json"), "invalid")?;
    fs::write(
        dir.join("two/state.json"),
        r#"{"title":"new","lastActive":"2026-08-20T10:00:00Z"}"#,
    )?;
    let rows = list(c, &p)?;
    assert_eq!(rows[0].title, "new");
    assert_eq!(rows[1].title, "one");
    assert_eq!(rows[1].work_dir, cwd);
    assert_eq!(
        prepare(c, &p, launch(Mode::Export, "one", cwd))?.args,
        ["export", "one"]
    );
    assert_eq!(
        prepare(c, &p, launch(Mode::Last, "", "Unknown"))?.args,
        ["--continue"]
    );
    assert!(prepare(c, &p, launch(Mode::New, "", ""))?.args.is_empty());
    assert_eq!(
        prepare(c, &p, launch(Mode::Resume, "one", cwd))?.args,
        ["--session", "one"]
    );
    assert_eq!(delete_ids(c, &p, &["one"])?.deleted_ids, ["one"]);
    assert!(!dir.join("one").exists() && dir.join("two").exists());
    Ok(())
}

#[test]
fn copilot_bound_ids_optional_tables_and_transaction_rollback() -> Result<()> {
    let c = Client::CopilotCli;
    let (_home, p) = fixture(c)?;
    assert!(list(c, &p)?.is_empty());
    let path = p.data.join("session-store.db");
    assert!(!path.exists());
    let db = Connection::open(&path).unwrap();
    db.execute_batch("CREATE TABLE sessions(id TEXT PRIMARY KEY,cwd TEXT,summary TEXT,updated_at TEXT);
        CREATE TABLE turns(session_id TEXT,turn_index INTEGER,user_message TEXT);
        INSERT INTO sessions VALUES('a','','','2026-08-20T10:00:00Z'),('a2','','summary','2026-08-20T09:00:00Z');
        INSERT INTO turns VALUES('a',2,'last'),('a',1,'first'),('a2',1,'keep');
        CREATE TABLE checkpoints(unexpected TEXT);").unwrap();
    let state = p.data.join("session-state/a");
    fs::create_dir_all(&state)?;
    let rows = list(c, &p)?;
    assert_eq!(rows[0].title, "first");
    assert_eq!(rows[0].last_prompt, "last");
    assert_eq!(rows[1].title, "summary");
    assert_eq!(
        prepare(c, &p, launch(Mode::Resume, "a", ""))?.args,
        ["--resume=a"]
    );
    assert_eq!(delete_ids(c, &p, &["a"])?.failed_ids, ["a"]);
    assert_eq!(list(c, &p)?[0].last_prompt, "last");
    assert!(state.exists());
    db.execute_batch("DROP TABLE checkpoints; BEGIN IMMEDIATE;")
        .unwrap();
    assert_eq!(delete_ids(c, &p, &["a"])?.failed_ids, ["a"]);
    db.execute_batch("ROLLBACK;").unwrap();
    assert_eq!(delete_ids(c, &p, &["a", "a"])?.deleted_ids, ["a"]);
    assert!(!state.exists());
    let kept = list(c, &p)?;
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].last_prompt, "keep");
    Ok(())
}

#[test]
fn antigravity_reads_blob_and_uses_exact_cascade_id() -> Result<()> {
    let c = Client::Antigravity;
    let (_home, p) = fixture(c)?;
    let dir = p.data.join("conversations");
    fs::create_dir_all(&dir)?;
    let workspace = p.home.join("z space");
    fs::create_dir(&workspace)?;
    let uri = url::Url::from_directory_path(&workspace).unwrap();
    let db = Connection::open(dir.join("sample.db")).unwrap();
    db.execute_batch(
        "CREATE TABLE trajectory_meta(cascade_id TEXT);
        INSERT INTO trajectory_meta VALUES('a');
        CREATE TABLE trajectory_metadata_blob(id TEXT,data BLOB);",
    )
    .unwrap();
    let bytes = format!("\0{}\0", uri.as_str().trim_end_matches('/'));
    db.execute(
        "INSERT INTO trajectory_metadata_blob VALUES('main',?1)",
        [bytes.as_bytes()],
    )
    .unwrap();
    drop(db);
    fs::write(dir.join("a2.db"), "damaged")?;
    let rows = list(c, &p)?;
    assert_eq!(rows.len(), 2);
    let a = rows.iter().find(|s| s.id == "a").unwrap();
    assert_eq!(a.work_dir, workspace.to_str().unwrap());
    assert_eq!(
        prepare(c, &p, launch(Mode::Resume, "a", &a.work_dir))?.args,
        ["--conversation", "a"]
    );
    assert_eq!(delete_ids(c, &p, &["a"])?.deleted_ids, ["a"]);
    assert!(!dir.join("sample.db").exists() && dir.join("a2.db").is_file());
    Ok(())
}

#[test]
fn opencode_uses_only_fixture_command_and_preserves_argument_boundaries() -> Result<()> {
    let c = Client::OpenCode;
    let (_home, p) = fixture(c)?;
    fs::create_dir(p.home.join("bin"))?;
    let tool = p.home.join("bin/opencode");
    fs::write(
        &tool,
        r#"#!/bin/sh
[ "$1" = session ] || exit 2
if [ "$2" = list ]; then
  [ "$3" = --format ] && [ "$4" = json ] || exit 3
  echo 'prefix'
  echo '[{"id":"a $b","updated":1000},{"id":"a $b","updated":2000,"title":"new"},{"id":"b","created":999}]'
elif [ "$2" = delete ]; then
  [ "$#" = 3 ] && [ "$3" = 'a $b' ] || exit 4
  printf '%s' "$3" >> "$HOME/deleted"
else
  exit 5
fi
"#,
    )?;
    fs::set_permissions(&tool, fs::Permissions::from_mode(0o700))?;
    let rows = list(c, &p)?;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].title, "new");
    assert_eq!(rows[0].updated_at, "1970-01-01T00:00:02.000Z");
    assert_eq!(
        prepare(c, &p, launch(Mode::Resume, "a $b", ""))?.args,
        ["--session", "a $b"]
    );
    let out = delete_ids(c, &p, &["a $b", "b", "a $b"])?;
    assert_eq!(out.deleted_ids, ["a $b"]);
    assert_eq!(out.failed_ids, ["b"]);
    assert_eq!(fs::read_to_string(p.home.join("deleted"))?, "a $b");
    Ok(())
}

#[test]
fn kimi_duplicate_buckets_remove_only_one_folder_and_refuse_replaced_targets() -> Result<()> {
    let client = Client::Kimi;
    let (_home, p) = fixture(client)?;
    let first = p.data.join("sessions/a/same");
    let second = p.data.join("sessions/b/same");
    fs::create_dir_all(&first)?;
    fs::create_dir_all(&second)?;
    assert_eq!(list(client, &p)?.len(), 1);
    assert_eq!(
        delete_ids(client, &p, &["same", "same"])?.deleted_ids,
        ["same"]
    );
    assert!(!first.exists() && second.exists());

    let target = files::Target::folder(second.clone())?.unwrap();
    fs::rename(&second, second.with_file_name("moved"))?;
    fs::create_dir_all(&second)?;
    fs::write(second.join("state.json"), "{}")?;
    assert!(target.remove(client).is_err());
    assert!(second.join("state.json").is_file());
    Ok(())
}

#[test]
fn kimi_deletion_follows_the_visible_newer_bucket() -> Result<()> {
    let client = Client::Kimi;
    let (_home, p) = fixture(client)?;
    for (folder, year) in [("a", 2024), ("b", 2025)] {
        let dir = p.data.join("sessions").join(folder).join("same");
        fs::create_dir_all(&dir)?;
        fs::write(
            dir.join("state.json"),
            serde_json::json!({"title":folder,"updatedAt":format!("{year}-01-01T00:00:00Z")})
                .to_string(),
        )?;
    }
    assert_eq!(list(client, &p)?[0].title, "b");
    assert_eq!(delete_ids(client, &p, &["same"])?.deleted_ids, ["same"]);
    assert!(!p.data.join("sessions/b/same").exists());
    assert_eq!(list(client, &p)?[0].title, "a");
    Ok(())
}
