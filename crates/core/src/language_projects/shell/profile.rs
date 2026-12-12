use super::{read, write};
use flyenv_shared::{Error, Result};
use std::path::{Path, PathBuf};

/// Only the application's default data root can install the user's hook.
/// Development overrides and explicitly opened private roots never edit HOME.
pub(crate) fn home(root: &Path) -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let home = PathBuf::from(std::env::var_os("HOME")?);
    if !home.is_absolute() || home.parent().is_none() {
        return None;
    }
    let expected = flyenv_platform::paths::macos_default_root(&home);
    if expected != root && expected.canonicalize().ok()?.as_path() != root {
        return None;
    }
    home.canonicalize().ok()
}

pub(crate) fn quoted(path: &Path) -> Result<String> {
    let value = path
        .to_str()
        .filter(|s| !s.contains(['\n', '\r']))
        .ok_or_else(|| Error::new("path", "Invalid shell integration path"))?;
    let mut text = String::from("\"");
    for c in value.chars() {
        if matches!(c, '\\' | '"' | '$' | '`') {
            text.push('\\')
        }
        text.push(c);
    }
    text.push('"');
    Ok(text)
}

pub(super) fn installed(home: &Path, script: &Path) -> Result<bool> {
    let source = format!("source {}", quoted(script)?);
    Ok(read(&home.join(".zshrc"))?.is_some_and(|doc| doc.text.lines().any(|line| line == source)))
}

pub(super) fn install(
    script: &Path,
    list: &Path,
    home: Option<&Path>,
    confirmed: bool,
) -> Result<()> {
    let loader = include_str!("loader.zsh").replace("__FLYENV_LIST__", &quoted(list)?);
    write(script, &loader, read(script)?.as_ref())?;
    let Some(home) = home else { return Ok(()) };
    let profile = home.join(".zshrc");
    let existing = read(&profile)?;
    let content = existing.as_ref().map_or("", |doc| doc.text.as_str());
    let source = format!("source {}", quoted(script)?);
    if content.lines().any(|line| line == source) {
        return Ok(());
    }
    if !confirmed {
        return Err(Error::new("shellPermission", "Shell profile changed"));
    }
    // The shared config writer normalizes mixed line endings. Reject that
    // case before touching an existing user profile or a previous integration.
    if content.contains("\r\n") && content.replace("\r\n", "").contains('\n') {
        return Err(Error::new("encoding", "Mixed line endings in .zshrc"));
    }
    let mut updated = content.to_string();
    if !updated.is_empty() && !updated.ends_with('\n') {
        updated.push('\n')
    }
    updated.push_str(&source);
    write(&profile, &updated, existing.as_ref())
}
