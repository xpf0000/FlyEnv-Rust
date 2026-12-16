use super::{Add, Paths, Result, check_active, invalid};
use flyenv_core::files;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, OpenOptions},
    io::{ErrorKind, Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Component, Path},
};
use toml_edit::{DocumentMut, InlineTable, Item, Table, value};

const LIMIT: u64 = 8 * 1024 * 1024;
pub(super) struct Snapshot {
    pub text: String,
    identity: String,
    revision: String,
}

fn parent(paths: &Paths) -> Result<&Path> {
    let path = &paths.mcp;
    let dir = path.parent().ok_or_else(invalid)?;
    if !path.is_absolute()
        || dir.parent().is_none()
        || path.components().any(|c| c == Component::ParentDir)
        || ["/etc", "/private/etc", "/opt/local"]
            .iter()
            .any(|root| path.starts_with(root))
        || (paths.fixture && !path.starts_with(&paths.home))
    {
        return Err(invalid());
    }
    // Validate the nearest existing ancestor, also for a new profile.
    for ancestor in dir.ancestors() {
        match ancestor.symlink_metadata() {
            Ok(meta) if meta.is_dir() && ancestor.canonicalize()? == ancestor => break,
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            _ => return Err(invalid()),
        }
    }
    Ok(dir)
}

pub(super) fn check_path(paths: &Paths) -> Result<()> {
    let dir = parent(paths)?;
    match paths.mcp.symlink_metadata() {
        Ok(_) => {
            files::checked_private_file(&paths.mcp, dir)?;
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(_) => return Err(invalid()),
    }
    Ok(())
}

pub(super) fn load(paths: &Paths) -> Result<Option<Snapshot>> {
    parent(paths)?;
    let file = match OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW_ANY | libc::O_NONBLOCK)
        .open(&paths.mcp)
    {
        Ok(f) => f,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(invalid()),
    };
    let meta = file.metadata()?;
    if !meta.is_file() || meta.nlink() != 1 || meta.len() > LIMIT {
        return Err(invalid());
    }
    let identity = files::file_id(&meta)?;
    let mut bytes = Vec::new();
    file.take(LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > LIMIT {
        return Err(invalid());
    }
    let revision = format!("{:x}", Sha256::digest(&bytes));
    let text = std::str::from_utf8(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes))
        .map_err(|_| invalid())?
        .to_owned();
    Ok(Some(Snapshot {
        text,
        identity,
        revision,
    }))
}

pub(super) fn commit(paths: &Paths, old: Option<Snapshot>, text: &str) -> Result<()> {
    let dir = parent(paths)?;
    if text.len() as u64 > LIMIT {
        return Err(invalid());
    }
    check_active()?;
    if let Some(old) = old {
        files::save_private_config_bound(&paths.mcp, dir, text, &old.revision, &old.identity)?;
    } else {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        if dir.canonicalize()? != dir {
            return Err(invalid());
        }
        let mut staged = tempfile::NamedTempFile::new_in(dir)?;
        staged.write_all(text.as_bytes())?;
        staged.as_file().sync_all()?;
        check_active()?;
        staged
            .persist_noclobber(&paths.mcp)
            .map_err(|_| invalid())?;
    }
    Ok(())
}

pub(super) fn codex(text: &str, entry: &Add) -> Result<String> {
    let mut doc = text.parse::<DocumentMut>().map_err(|_| invalid())?;
    for name in ["features", "mcp_servers"] {
        doc.as_table_mut()
            .entry(name)
            .or_insert(Item::Table(Table::new()))
            .as_table_like()
            .ok_or_else(invalid)?;
    }
    let features = doc["features"].as_table_like_mut().ok_or_else(invalid)?;
    if let Some(old) = features.get_mut("rmcp_client").and_then(Item::as_value_mut) {
        let decor = old.decor().clone();
        *old = toml_edit::Value::from(true);
        *old.decor_mut() = decor;
    } else if features.contains_key("rmcp_client") {
        return Err(invalid());
    } else {
        features.insert("rmcp_client", value(true));
    }
    let mut server = InlineTable::new();
    server.insert("url", entry.command_or_url.as_str().into());
    let token = entry.token.trim();
    if !token.is_empty() {
        let mut headers = InlineTable::new();
        headers.insert("Authorization", format!("Bearer {token}").into());
        server.insert("http_headers", headers.into());
    }
    let map = doc["mcp_servers"].as_table_like_mut().ok_or_else(invalid)?;
    map.insert(&entry.name, value(server));
    let out = doc.to_string();
    out.parse::<DocumentMut>().map_err(|_| invalid())?;
    Ok(out)
}
