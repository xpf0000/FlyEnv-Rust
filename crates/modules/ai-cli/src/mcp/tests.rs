use super::*;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
};
use tempfile::{TempDir, tempdir};

fn fixture(client: Client) -> Result<(TempDir, Paths)> {
    let home = tempdir()?;
    let paths = Paths::fixture(client, home.path().canonicalize()?)?;
    Ok((home, paths))
}

fn remote(kind: &str, token: &str) -> Add {
    Add {
        name: "preview".into(),
        kind: kind.into(),
        command_or_url: "http://127.0.0.1:7682".into(),
        token: token.into(),
    }
}
#[cfg(test)]
fn save(paths: &Paths, text: impl AsRef<[u8]>) -> Result<()> {
    fs::create_dir_all(paths.mcp.parent().unwrap())?;
    fs::write(&paths.mcp, text)?;
    Ok(())
}

fn script(paths: &Paths, name: &str, body: &str) -> Result<()> {
    let bin = paths.home.join("bin");
    fs::create_dir_all(&bin)?;
    let path = bin.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n"))?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700))?;
    Ok(())
}

#[test]
fn invalid_inputs_never_replace_existing_data() -> Result<()> {
    for client in [
        Client::Antigravity,
        Client::ClaudeCode,
        Client::Kimi,
        Client::CopilotCli,
        Client::OpenCode,
    ] {
        let (_home, p) = fixture(client)?;
        let kind = if client == Client::OpenCode {
            "remote"
        } else {
            "http"
        };
        for bytes in [
            b"".as_slice(),
            b"null",
            b"[1]",
            b"{invalid",
            b"{,}",
            b"{\"key\":\"\xff\"}",
            br#"{"mcp":[],"mcpServers":null}"#,
        ] {
            save(&p, bytes)?;
            assert!(add(client, &p, remote(kind, "example")).is_err());
            assert_eq!(fs::read(&p.mcp)?, bytes);
        }
    }
    Ok(())
}

#[test]
fn kimi_omits_empty_headers_updates_then_removes_only_one_server() -> Result<()> {
    let client = Client::Kimi;
    let (_home, p) = fixture(client)?;
    assert!(remove(client, &p, "absent")?);
    assert!(!p.mcp.exists());
    assert!(add(client, &p, remote("stdio", "")).is_err());
    assert!(add(client, &p, remote("http", " "))?);
    assert_eq!(p.mcp.metadata()?.permissions().mode() & 0o077, 0);
    let text = fs::read_to_string(&p.mcp)?;
    assert!(!text.contains("headers"));
    assert!(add(client, &p, remote("sse", " fake-credential "))?);
    assert!(fs::read_to_string(&p.mcp)?.contains("Bearer fake-credential"));
    let rows = list(client, &p)?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind, "sse");
    assert_eq!(rows[0].scope, "user");
    assert!(
        !serde_json::to_string(&rows)
            .unwrap()
            .contains("fake-credential")
    );
    assert!(remove(client, &p, "preview")?);
    assert!(list(client, &p)?.is_empty());
    Ok(())
}

#[test]
fn antigravity_uses_server_url_shared_scope_and_legacy_aliases() -> Result<()> {
    let client = Client::Antigravity;
    let (_home, p) = fixture(client)?;
    save(
        &p,
        r#"{"mcpServers":{"z":{"serverUrl":"https://example.test/z"},"a":{"httpUrl":"https://example.test/a"}}}"#,
    )?;
    let rows = list(client, &p)?;
    assert_eq!(rows[0].name, "z");
    assert_eq!(rows[0].scope, "shared");
    assert_eq!(rows[1].command_or_url, "https://example.test/a");
    assert!(add(client, &p, remote("http", ""))?);
    assert!(fs::read_to_string(&p.mcp)?.contains("serverUrl"));
    let mut entry = remote("stdio", "");
    entry.command_or_url = "node   test --flag".into();
    add(client, &p, entry)?;
    assert_eq!(list(client, &p)?[2].command_or_url, "node test --flag");
    remove(client, &p, "preview")?;
    assert_eq!(list(client, &p)?.len(), 2);
    Ok(())
}

#[test]
fn jsonc_splicing_preserves_comment_urls_and_sibling_connections() -> Result<()> {
    let c = Client::OpenCode;
    let (_home, mut p) = fixture(c)?;
    p.mcp.set_extension("jsonc");
    save(
        &p,
        r#"{ // Keep 文
      "model":"https://example.test/a//b",
      "mcp":{"existing":{"type":"local","command":["npx","tool"]}, /* , */},
    }"#,
    )?;
    add(c, &p, remote("remote", ""))?;
    let rows = list(c, &p)?;
    assert_eq!(rows[0].command_or_url, "npx tool");
    assert_eq!(rows[1].scope, "global");
    let text = fs::read_to_string(&p.mcp)?;
    assert!(text.contains("Bearer "));
    remove(c, &p, "existing")?;
    assert_eq!(list(c, &p)?[0].name, "preview");
    remove(c, &p, "preview")?;
    assert!(list(c, &p)?.is_empty());
    let text = fs::read_to_string(&p.mcp)?;
    for preserved in ["// Keep 文", "https://example.test/a//b", "/* , */"] {
        assert!(text.contains(preserved))
    }
    Ok(())
}

#[test]
fn claude_http_and_sse_follow_the_original_empty_bearer_contract() -> Result<()> {
    let c = Client::ClaudeCode;
    let (_home, p) = fixture(c)?;
    save(&p, r#"{"untouched":1}"#)?;
    add(c, &p, remote("sse", ""))?;
    let rows = list(c, &p)?;
    assert_eq!(rows[0].kind, "http");
    let data: Value = serde_json::from_slice(&fs::read(p.mcp)?).unwrap();
    assert_eq!(data["untouched"], 1);
    assert_eq!(
        data["mcpServers"]["preview"]["headers"]["Authorization"],
        "Bearer "
    );
    Ok(())
}

#[test]
fn codex_preserves_comments_and_rejects_invalid_server_maps() -> Result<()> {
    let client = Client::Codex;
    let (_home, p) = fixture(client)?;
    for invalid in ["mcp_servers=[]", "features='no'", "a = ["] {
        save(&p, invalid)?;
        assert!(add(client, &p, remote("http", "")).is_err());
        assert_eq!(fs::read_to_string(&p.mcp)?, invalid);
    }
    save(
        &p,
        "model='preview' # keep\n[features]\nrmcp_client=false # existing\n[mcp_servers.first]\ncommand='test'\n",
    )?;
    add(client, &p, remote("http", " secret "))?;
    let text = fs::read_to_string(&p.mcp)?;
    for value in [
        "# keep",
        "# existing",
        "Bearer secret",
        "[mcp_servers.first]",
    ] {
        assert!(text.contains(value));
    }
    let doc = text.parse::<toml_edit::DocumentMut>().unwrap();
    assert_eq!(doc["features"]["rmcp_client"].as_bool(), Some(true));
    add(client, &p, remote("http", ""))?;
    assert!(!fs::read_to_string(&p.mcp)?.contains("http_headers"));
    Ok(())
}

#[test]
fn codex_and_copilot_list_real_argv_and_never_return_headers() -> Result<()> {
    let (_home, p) = fixture(Client::Codex)?;
    script(
        &p,
        "codex",
        r#"test "$*" = 'mcp list --json' || exit 4
echo 'notice'
echo '[{"name":"test","transport":{"type":"streamable_http","url":"https://example.test","http_headers":{"Authorization":"Bearer fake-credential"}}}]'"#,
    )?;
    let rows = list(Client::Codex, &p)?;
    assert_eq!(rows[0].kind, "streamable_http");
    assert_eq!(rows[0].command_or_url, "https://example.test");
    assert!(
        !serde_json::to_string(&rows)
            .unwrap()
            .contains("fake-credential")
    );

    let (_home, p) = fixture(Client::CopilotCli)?;
    script(
        &p,
        "copilot",
        r#"echo '{"mcpServers":{"test":{"source":"user","scope":"other","url":"http://127.0.0.1"}}}'"#,
    )?;
    let rows = list(Client::CopilotCli, &p)?;
    assert_eq!(rows[0].scope, "user");
    add(Client::CopilotCli, &p, remote("http", "sample"))?;
    let data: Value = serde_json::from_slice(&fs::read(p.mcp)?).unwrap();
    let server = &data["mcpServers"]["preview"];
    assert_eq!(server["tools"], json!(["*"]));
    assert_eq!(server["headers"]["Authorization"], "Bearer sample");
    Ok(())
}

#[test]
fn stdio_preserves_literal_arguments_and_checks_copilot_exit_markers() -> Result<()> {
    let c = Client::CopilotCli;
    let (_home, p) = fixture(c)?;
    let mut entry = remote("stdio", "");
    entry.command_or_url = "node 'two words' 'literal $value'".into();
    script(
        &p,
        "copilot",
        r#"printf '%s\n' "$@" > calls
echo 'usage: fake-credential' >&2"#,
    )?;
    let error = add(c, &p, entry).unwrap_err();
    assert!(!error.message.contains("fake-credential"));
    assert_eq!(
        fs::read_to_string(p.home.join("calls"))?,
        "mcp\nadd\npreview\n--\nnode\ntwo words\nliteral $value\n"
    );
    script(
        &p,
        "copilot",
        r#"test "$*" = "mcp remove preview" || exit 1"#,
    )?;
    assert!(remove(c, &p, "preview")?);
    Ok(())
}

#[test]
fn only_a_unique_unlinked_profile_can_be_updated() -> Result<()> {
    let c = Client::Kimi;
    let (_home, p) = fixture(c)?;
    let sibling = p.home.join("other");
    fs::write(&sibling, "{}")?;
    fs::create_dir_all(&p.config)?;
    symlink(&sibling, &p.mcp)?;
    assert!(add(c, &p, remote("http", "")).is_err());
    fs::remove_file(&p.mcp)?;
    fs::hard_link(&sibling, &p.mcp)?;
    assert!(add(c, &p, remote("http", "")).is_err());
    fs::remove_file(&p.mcp)?;
    save(&p, "{}")?;
    let prior = store::load(&p)?;
    save(&p, r#"{"changed":true}"#)?;
    assert!(store::commit(&p, prior, "{}").is_err());
    assert_eq!(fs::read_to_string(&p.mcp)?, r#"{"changed":true}"#);
    assert_eq!(fs::read_to_string(sibling)?, "{}");
    Ok(())
}

#[test]
fn antigravity_flat_connections_preserve_unrelated_settings() -> Result<()> {
    let client = Client::Antigravity;
    let (_home, p) = fixture(client)?;
    save(
        &p,
        r#"{"theme":"dark","demo":{"command":"node"},"extra":{"active":true}}"#,
    )?;
    assert_eq!(list(client, &p)?.len(), 1);
    assert!(remove(client, &p, "extra").is_err());
    add(client, &p, remote("http", ""))?;
    assert_eq!(list(client, &p)?.len(), 2);
    remove(client, &p, "demo")?;
    assert_eq!(list(client, &p)?[0].name, "preview");
    remove(client, &p, "preview")?;
    let remaining: serde_json::Value = serde_json::from_str(&fs::read_to_string(p.mcp)?).unwrap();
    assert_eq!(
        remaining,
        serde_json::json!({"theme":"dark","extra":{"active":true}})
    );
    Ok(())
}
