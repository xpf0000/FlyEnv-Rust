use super::{Add, Client, Error, Paths, Result, Row, Value, argument, display};
fn failed() -> Error {
    Error::new(
        "mcpCli",
        "The client could not finish this MCP operation. Refresh the list before retrying.",
    )
}

fn run(client: Client, paths: &Paths, args: &[&str]) -> Result<Vec<u8>> {
    crate::run_cli(client, paths, args).map_err(|_| failed())
}
pub(super) fn list(client: Client, paths: &Paths) -> Result<Vec<Row>> {
    super::store::check_path(paths)?;
    let bytes = run(client, paths, &["mcp", "list", "--json"])?;
    let Some(start) = bytes.iter().position(|b| matches!(b, b'[' | b'{')) else {
        return Ok(vec![]);
    };
    let data: Value = serde_json::from_slice(&bytes[start..]).map_err(|_| failed())?;
    let mut rows = vec![];
    if let Some(values) = data.as_array() {
        for row in values {
            rows.push(display(
                client,
                row["name"].as_str().unwrap_or_default(),
                row,
            ));
        }
    } else {
        let map = if client == Client::CopilotCli {
            data.get("mcpServers").unwrap_or(&data)
        } else {
            &data
        };
        for (name, row) in map.as_object().ok_or_else(failed)? {
            rows.push(display(client, row["name"].as_str().unwrap_or(name), row));
        }
    }
    Ok(rows)
}

pub(super) fn add(client: Client, paths: &Paths, entry: &Add) -> Result<bool> {
    if entry.name.starts_with('-') {
        return Err(argument());
    }
    let words = shell_words::split(&entry.command_or_url).map_err(|_| argument())?;
    if words.first().is_none_or(|s| s.is_empty()) {
        return Err(argument());
    }
    let mut args = vec!["mcp", "add", entry.name.as_str(), "--"];
    args.extend(words.iter().map(String::as_str));
    let bytes = run(client, paths, &args)?;
    if client == Client::CopilotCli {
        let log = String::from_utf8_lossy(&bytes).to_ascii_lowercase();
        if ["error", "failed", "usage:"]
            .iter()
            .any(|s| log.contains(s))
            && !log.contains("added")
            && !log.contains("success")
        {
            return Err(failed());
        }
    }
    Ok(true)
}

pub(super) fn remove(client: Client, paths: &Paths, name: &str) -> Result<bool> {
    if name.starts_with('-') {
        return Err(argument());
    }
    run(client, paths, &["mcp", "remove", name])?;
    Ok(true)
}
