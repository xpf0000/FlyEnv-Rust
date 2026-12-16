use super::{Client, HashMap, Paths, Result, failed};
use serde::Serialize;
use serde_json::Value;
use std::{
    fs::OpenOptions,
    io::{ErrorKind, Read},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Row {
    pub plugin_id: String,
    pub name: String,
    pub description: String,
    pub marketplace_name: String,
    pub install_count: u64,
    pub installed: bool,
    pub enabled: bool,
}
fn entry(p: &Value, standalone: bool) -> Option<Row> {
    let id = ["pluginId", "id", "name"]
        .iter()
        .find_map(|k| p[*k].as_str())?;
    if id.trim().is_empty() || id.starts_with('-') || id.chars().any(char::is_control) {
        return None;
    }
    let mut parts = id.split('@');
    let base = parts.next().unwrap_or_default();
    let market = parts.next().unwrap_or_default();
    let count = &p["installCount"];
    Some(Row {
        plugin_id: id.into(),
        name: if standalone {
            if base.is_empty() { id } else { base }
        } else {
            p["name"].as_str().unwrap_or(base)
        }
        .into(),
        description: p["description"].as_str().unwrap_or_default().into(),
        marketplace_name: if standalone {
            market
        } else {
            p["marketplaceName"].as_str().unwrap_or(market)
        }
        .into(),
        install_count: count
            .as_u64()
            .or_else(|| count.as_str()?.trim().parse().ok())
            .unwrap_or_default()
            .min((1 << 53) - 1),
        installed: false,
        enabled: false,
    })
}
pub(super) fn parse(client: Client, bytes: &[u8]) -> Result<Vec<Row>> {
    let codex = client == Client::Codex;
    let Some(start) = bytes.iter().position(|b| *b == b'{' || codex && *b == b'[') else {
        return Ok(vec![]);
    };
    let data: Value = serde_json::from_slice(&bytes[start..]).map_err(|_| failed())?;
    let installed = data["installed"].as_array().into_iter().flatten();
    let available = data["available"].as_array().into_iter().flatten();
    let mut rows: Vec<Row> = vec![];
    let mut index: HashMap<String, usize> = HashMap::new();
    // Preserve JS Map insertion order. Claude merges state into catalog metadata.
    // Codex's grouped fallback still uses each row's explicit installed flag.
    let (first, last) = if codex {
        (installed, available)
    } else {
        (available, installed)
    };
    for (p, standalone) in data
        .as_array()
        .into_iter()
        .flatten()
        .chain(first)
        .map(|p| (p, false))
        .chain(last.map(|p| (p, !codex)))
    {
        let Some(mut item) = entry(p, standalone) else {
            continue;
        };
        if codex {
            item.installed = p["installed"] == true;
            item.enabled = p["enabled"] == true;
        } else if standalone {
            item.installed = true;
            item.enabled = p["enabled"] != false;
        }
        if let Some(&i) = index.get(&item.plugin_id) {
            if standalone {
                rows[i].installed = true;
                rows[i].enabled = item.enabled;
            } else if !codex || item.installed {
                rows[i] = item
            }
        } else {
            index.insert(item.plugin_id.clone(), rows.len());
            rows.push(item);
        }
    }
    Ok(rows)
}
#[derive(Serialize)]
pub(super) struct Marketplace {
    pub name: String,
    pub source: String,
}
pub(super) fn marketplaces(paths: &Paths) -> Result<Vec<Marketplace>> {
    const LIMIT: u64 = 8 * 1024 * 1024;
    let path = paths.config.join("plugins/known_marketplaces.json");
    let file = match OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW_ANY | libc::O_NONBLOCK)
        .open(path)
    {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]),
        Err(_) => return Err(failed()),
    };
    let meta = file.metadata()?;
    if !meta.is_file() || meta.nlink() != 1 || meta.len() > LIMIT {
        return Err(failed());
    }
    let mut bytes = Vec::new();
    file.take(LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > LIMIT {
        return Err(failed());
    }
    let data: Value = serde_json::from_slice(&bytes).map_err(|_| failed())?;
    Ok(data
        .as_object()
        .ok_or_else(failed)?
        .iter()
        .map(|(name, row)| {
            let source = &row["source"];
            let source = ["repo", "url", "source"]
                .iter()
                .filter_map(|k| source[*k].as_str())
                .find(|s| !s.is_empty())
                .unwrap_or_default();
            Marketplace {
                name: name.clone(),
                source: source.into(),
            }
        })
        .collect())
}
