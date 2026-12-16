//! MCP adapters from the six macOS clients at c39c72d. The only IPC output
//! for a server is the display row. Headers and CLI diagnostics stay local.
mod cli;
mod json;
mod store;
#[cfg(test)]
mod tests;

use super::{AiCli, Client, Empty, config, paths::Paths};
use flyenv_module_api::module::ModuleOperation;
use flyenv_platform::command::check_active;
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    name: String,
    #[serde(rename = "type")]
    kind: String,
    command_or_url: String,
    scope: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Add {
    name: String,
    #[serde(rename = "type")]
    kind: String,
    command_or_url: String,
    token: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Remove {
    name: String,
}

fn invalid() -> Error {
    Error::new(
        "mcpConfig",
        "The MCP configuration is invalid or inaccessible.",
    )
}
fn argument() -> Error {
    Error::new("argument", "Invalid MCP name, type or command.")
}

impl AiCli {
    pub(super) fn mcp_operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("listMcp", |_: Empty| list(self.client, &self.paths()?)),
            ModuleOperation::new("addMcp", |entry: Add| {
                add(self.client, &self.paths()?, entry)
            }),
            ModuleOperation::new("removeMcp", |entry: Remove| {
                remove(self.client, &self.paths()?, &entry.name)
            }),
        ]
    }
}

fn list(client: Client, paths: &Paths) -> Result<Vec<Row>> {
    if matches!(client, Client::Codex | Client::CopilotCli) {
        return cli::list(client, paths);
    }
    let Some(file) = store::load(paths)? else {
        return Ok(Vec::new());
    };
    json::list(client, &file.text)
}

fn name_ok(name: &str) -> bool {
    !name.trim().is_empty() && !name.chars().any(char::is_control)
}

fn add(client: Client, paths: &Paths, mut entry: Add) -> Result<bool> {
    entry.name = entry.name.trim().to_owned();
    entry.command_or_url = entry.command_or_url.trim().to_owned();
    let local = match (client, entry.kind.as_str()) {
        (Client::OpenCode, "local") => true,
        (Client::OpenCode, "remote") => false,
        (Client::OpenCode, _) => return Err(argument()),
        (Client::Kimi | Client::ClaudeCode, "sse") | (_, "http") => false,
        (Client::Kimi, _) => return Err(argument()),
        (_, "stdio") => true,
        _ => return Err(argument()),
    };
    if !name_ok(&entry.name)
        || entry.command_or_url.is_empty()
        || entry.command_or_url.chars().any(char::is_control)
        || entry.token.chars().any(char::is_control)
    {
        return Err(argument());
    }
    // A CLI writer may change the same file as ConfigProvider. Mutations own
    // the editor gate through completion, including the external exit status.
    let _guard = lock(&config::EDIT)?;
    check_active()?;
    if local && client != Client::Antigravity {
        store::check_path(paths)?;
        return cli::add(client, paths, &entry);
    }
    let file = store::load(paths)?;
    let next = if client == Client::Codex {
        store::codex(file.as_ref().map_or("", |f| &f.text), &entry)?
    } else {
        let row = server(client, &entry)?;
        json::edit(
            client,
            file.as_ref().map_or("{}", |f| &f.text),
            &entry.name,
            Some(row),
        )?
    };
    store::commit(paths, file, &next)?;
    Ok(true)
}

fn server(client: Client, entry: &Add) -> Result<Value> {
    let url = &entry.command_or_url;
    let mut row = match client {
        Client::Kimi if entry.kind == "sse" => json!({"url":url,"transport":"sse"}),
        Client::Kimi => json!({"url":url}),
        Client::CopilotCli => json!({"tools":["*"],"type":"http","url":url,"source":"user"}),
        Client::ClaudeCode => json!({"type":"http","url":url}),
        Client::OpenCode => json!({"type":"remote","url":url}),
        Client::Antigravity if entry.kind == "stdio" => {
            let mut words = url.split(' ').filter(|w| !w.is_empty());
            return Ok(
                json!({"command":words.next().ok_or_else(argument)?,"args":words.collect::<Vec<_>>() }),
            );
        }
        Client::Antigravity => json!({"serverUrl":url}),
        Client::Codex => return Err(argument()),
    };
    let token = entry.token.trim();
    // Claude and OpenCode have no token control in MCP.vue. Their original
    // remote writer still explicitly supplies an empty Bearer header.
    if !token.is_empty() || matches!(client, Client::ClaudeCode | Client::OpenCode) {
        row["headers"] = json!({"Authorization":format!("Bearer {token}")});
    }
    Ok(row)
}

fn remove(client: Client, paths: &Paths, name: &str) -> Result<bool> {
    if !name_ok(name) {
        return Err(argument());
    }
    let _guard = lock(&config::EDIT)?;
    check_active()?;
    if matches!(
        client,
        Client::ClaudeCode | Client::Codex | Client::CopilotCli
    ) {
        store::check_path(paths)?;
        return cli::remove(client, paths, name);
    }
    if let Some(file) = store::load(paths)? {
        let next = json::edit(client, &file.text, name, None)?;
        if next != file.text {
            store::commit(paths, Some(file), &next)?;
        }
    }
    Ok(true)
}

fn display(client: Client, name: &str, row: &Value) -> Row {
    let scope = match client {
        Client::CopilotCli => row["source"]
            .as_str()
            .or_else(|| row["scope"].as_str())
            .unwrap_or("user"),
        Client::OpenCode => "global",
        Client::Antigravity => "shared",
        _ => "user",
    };
    let transport = if client == Client::Codex {
        &row["transport"]
    } else {
        &Value::Null
    };
    let url = match client {
        Client::Antigravity => row["serverUrl"]
            .as_str()
            .or_else(|| row["url"].as_str())
            .or_else(|| row["httpUrl"].as_str()),
        Client::CopilotCli => row["url"].as_str().or_else(|| row["httpUrl"].as_str()),
        _ => transport["url"].as_str().or_else(|| row["url"].as_str()),
    };
    let kind = if client == Client::Kimi {
        if row["transport"] == "sse" {
            "sse"
        } else {
            "http"
        }
    } else {
        transport["type"]
            .as_str()
            .or_else(|| row["type"].as_str())
            .unwrap_or(match (client, url.is_some_and(|v| !v.is_empty())) {
                (Client::OpenCode, true) => "remote",
                (_, true) => "http",
                (Client::CopilotCli | Client::OpenCode, false) => "local",
                _ => "stdio",
            })
    };
    let command_or_url = if let Some(url) = url {
        url.to_owned()
    } else if client == Client::Kimi {
        String::new()
    } else {
        let command = if transport["command"].is_string() {
            transport
        } else {
            row
        };
        let words = if client == Client::OpenCode && command["command"].is_array() {
            command["command"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
        } else {
            command["command"]
                .as_str()
                .into_iter()
                .chain(
                    command["args"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str),
                )
                .filter(|s| !s.is_empty())
                .collect()
        };
        words.join(" ")
    };
    Row {
        name: name.into(),
        kind: kind.into(),
        scope: scope.into(),
        command_or_url,
    }
}
