use super::*;
use common::{Edit, Input, apply};
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
};

fn change(text: &str, name: &str, value: &str, enabled: bool) -> Input {
    Input {
        text: text.to_owned(),
        edits: vec![Edit {
            name: name.into(),
            value: value.into(),
            enabled,
        }],
    }
}

#[test]
fn source_edits_preserve_sibling_keys_and_toml_comments() -> Result<()> {
    let raw = "# client\nmodel = \"a\"  # inline\n[mcp_servers.demo]\ncommand='keep'\n";
    let result = apply(Client::Codex, change(raw, "model", "b", true))?;
    assert_eq!(result.text, raw.replace("\"a\"", "\"b\""));
    assert_eq!(result.values[0].value, "b");
    let result = apply(Client::Codex, change(raw, "model", "", true))?;
    assert!(result.values.is_empty());
    assert!(result.text.contains("[mcp_servers.demo]"));
    let result = apply(
        Client::Kimi,
        change("telemetry = true", "telemetry", "false", true),
    )?;
    assert!(result.text.contains("telemetry = false"));
    let result = apply(
        Client::ClaudeCode,
        change(r#"{"keep":{"mode":"ok"}}"#, "cleanupPeriodDays", "7", true),
    )?;
    let json: serde_json::Value = serde_json::from_str(&result.text).unwrap();
    assert_eq!(json["keep"]["mode"], "ok");
    assert_eq!(json["cleanupPeriodDays"], 7);
    let result = apply(
        Client::Antigravity,
        change("{}", "enableTerminalSandbox", "true", true),
    )?;
    assert!(result.text.contains(": true"));
    Ok(())
}

#[test]
fn malformed_or_complex_settings_are_never_erased() {
    for (client, raw) in [
        (Client::Codex, "sensitive = ["),
        (Client::ClaudeCode, "{\"sensitive\":"),
        (Client::Antigravity, r#"{"model":{"sensitive":1}}"#),
    ] {
        let error = apply(client, change(raw, "model", "new", true))
            .err()
            .unwrap();
        assert!(!error.message.contains("sensitive"));
    }
    assert!(apply(Client::Codex, change("", "unlisted", "x", true)).is_err());
    assert!(apply(Client::OpenCode, change("{}", "model", "x", true)).is_err());
}

#[test]
fn source_revision_binds_item_path_identity_and_bytes() -> Result<()> {
    let home = tempfile::tempdir()?;
    let paths = Paths::fixture(Client::Codex, home.path().canonicalize()?)?;
    fs::create_dir_all(&paths.config)?;
    let first = &paths.files[0].1;
    let second = &paths.files[1].1;
    assert!(document(&paths, 0, None).is_err());
    assert!(!first.exists());
    fs::write(first, b"before\r\n")?;
    fs::write(second, b"before\r\n")?;
    assert!(document(&paths, 0, Some(second)).is_err());
    assert!(document(&paths, 8, None).is_err());
    let old = document(&paths, 0, Some(first))?.finish();
    assert!(save(&paths, "wrong", &old.revision.replacen("0:", "1:", 1)).is_err());
    let next = save(&paths, "edited\n", &old.revision)?;
    assert_eq!(fs::read(first)?, b"edited\r\n");
    assert_eq!(fs::read(second)?, b"before\r\n");
    assert!(save(&paths, "wrong", &old.revision).is_err());
    fs::rename(first, first.with_extension("old"))?;
    fs::write(first, b"edited\r\n")?;
    assert!(save(&paths, "wrong", &next.revision).is_err());
    let file = document(&paths, 0, None)?.finish();
    fs::write(first, b"external")?;
    assert!(save(&paths, "wrong", &file.revision).is_err());
    let file = document(&paths, 0, None)?.finish();
    fs::set_permissions(first, fs::Permissions::from_mode(0o400))?;
    assert!(save(&paths, "wrong", &file.revision).is_err());
    assert_eq!(fs::read(first)?, b"external");
    Ok(())
}

#[test]
fn linked_profile_entries_cannot_read_another_file() -> Result<()> {
    let home = tempfile::tempdir()?;
    let paths = Paths::fixture(Client::Kimi, home.path().canonicalize()?)?;
    fs::create_dir_all(&paths.config)?;
    let other = paths.home.join("other");
    fs::write(&other, b"do not read")?;
    symlink(&other, &paths.files[0].1)?;
    fs::hard_link(&other, &paths.files[1].1)?;
    assert!(document(&paths, 0, None).is_err());
    assert!(document(&paths, 1, None).is_err());
    Ok(())
}
