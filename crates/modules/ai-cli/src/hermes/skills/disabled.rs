//! Edit just skills.disabled. Validate the entire resulting YAML tree before publication.
use super::*;
use serde_yaml_ng::{Mapping, Value};
use std::io::Write;

fn malformed() -> Error {
    Error::new("config", "Check skills.disabled in config.yaml")
}
fn parse(text: &str) -> Result<Value> {
    let value = serde_yaml_ng::from_str(text).map_err(|_| malformed())?;
    match value {
        Value::Null => Ok(Value::Mapping(Mapping::new())),
        Value::Mapping(_) => Ok(value),
        _ => Err(malformed()),
    }
}
fn names(doc: &Value) -> Result<Vec<String>> {
    if let Some(skills) = doc.get("skills")
        && !skills.is_null()
        && !skills.is_mapping()
    {
        return Err(malformed());
    }
    let mut items = vec![];
    if let Some(value) = doc.get("skills").and_then(|v| v.get("disabled"))
        && !value.is_null()
    {
        for item in value.as_sequence().ok_or_else(malformed)? {
            let name = item.as_str().ok_or_else(malformed)?.to_owned();
            if !items.contains(&name) {
                items.push(name);
            }
        }
    }
    Ok(items)
}
pub(super) fn read(paths: &Paths) -> Result<Vec<String>> {
    let _guard = lock(&config::EDIT)?;
    if !paths.config.join("config.yaml").try_exists()? {
        return Ok(vec![]);
    }
    let text = config_text(paths)?;
    names(&parse(&text.text)?)
}
fn config_text(paths: &Paths) -> Result<ConfigFile> {
    let root = &paths.config;
    if root.canonicalize()? != *root {
        return Err(invalid());
    }
    files::read_config(
        &files::checked_private_file(&root.join("config.yaml"), root)?,
        root,
    )
}
fn indent(s: &str) -> usize {
    s.len() - s.trim_start().len()
}
fn content(s: &str) -> bool {
    !s.trim().is_empty() && !s.trim_start().starts_with('#')
}
pub(in crate::hermes) fn patch(text: &str, name: &str, disable: bool) -> Result<String> {
    let mut expected = parse(text)?;
    let mut disabled = names(&expected)?;
    if disable {
        if !disabled.iter().any(|s| s == name) {
            disabled.push(name.into());
        }
    } else {
        disabled.retain(|item| item != name);
    }
    if !expected["skills"].is_mapping() && !expected["skills"].is_null() {
        return Err(malformed());
    }
    expected["skills"]["disabled"] =
        Value::Sequence(disabled.iter().cloned().map(Value::String).collect());
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let begin = match lines.iter().position(|s| s.starts_with("skills:")) {
        Some(i) => i,
        None => {
            lines.push("skills:".into());
            lines.len() - 1
        }
    };
    let end = (begin + 1..lines.len())
        .find(|&i| content(&lines[i]) && indent(&lines[i]) == 0)
        .unwrap_or(lines.len());
    let pad = lines[begin + 1..end]
        .iter()
        .filter(|l| content(l))
        .map(|l| indent(l))
        .min()
        .unwrap_or(2);
    let prefix = " ".repeat(pad);
    let start = (begin + 1..end)
        .find(|&i| lines[i].starts_with(&format!("{prefix}disabled:")))
        .unwrap_or(end);
    let mut stop = start;
    if start != end {
        stop += 1;
        while stop < end
            && (!content(&lines[stop])
                || indent(&lines[stop]) > pad
                || lines[stop].starts_with(&format!("{prefix}- ")))
        {
            stop += 1;
        }
    }
    let mut replacement = vec![format!(
        "{prefix}disabled:{}",
        if disabled.is_empty() { " []" } else { "" }
    )];
    for item in disabled {
        replacement.push(format!(
            "{prefix}  - {}",
            serde_json::to_string(&item).map_err(|_| malformed())?
        ));
    }
    replacement.extend(lines[start..stop].iter().filter(|l| !content(l)).cloned());
    lines.splice(start..stop, replacement);
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let next = lines.join(eol) + eol;
    if parse(&next)? != expected {
        return Err(malformed());
    }
    Ok(next)
}

pub(super) fn change(paths: &Paths, name: &str, disable: bool) -> Result<bool> {
    let _guard = lock(&config::EDIT)?;
    let root = &paths.config;
    if root.canonicalize()? != *root {
        return Err(invalid());
    }
    let path = root.join("config.yaml");
    if path.try_exists()? {
        let id = files::file_id(&path.symlink_metadata()?)?;
        let file = config_text(paths)?;
        let next = patch(&file.text, name, disable)?;
        files::save_private_config_bound(&path, root, &next, &file.revision, &id)?;
    } else {
        let mut temp = tempfile::NamedTempFile::new_in(root)?;
        temp.write_all(patch("", name, disable)?.as_bytes())?;
        temp.persist_noclobber(path).map_err(|e| e.error)?;
    }
    Ok(true)
}
