//! Own only the export for the project being saved. Never execute the document.
use super::{LanguageProject, LanguageProjects, ProjectRuntime, valid_project_id};
use crate::files;
use flyenv_shared::{Error, Result, lock};
use std::{io::Write, path::Path, sync::Mutex};

// Different language owners may publish into one working directory. Acquire only
// inside the owner's document lock, never while waiting for a project to stop.
pub(super) static EDIT: Mutex<()> = Mutex::new(());

fn export(item: &LanguageProject, runtime: &dyn ProjectRuntime) -> Result<Option<String>> {
    if item.bin_bin.is_empty() {
        return Ok(None);
    }
    // Do not interpolate paths from an imported or untrusted projects.json.
    let (version, root) = runtime.known(Path::new(&item.bin_bin))?;
    if version != item.bin_version || root != Path::new(&item.bin_path) || !root.is_absolute() {
        return Err(Error::new("selection", "Re-select the installed runtime"));
    }
    let mut parts = Vec::new();
    for dir in [root.clone(), root.join("bin"), root.join("sbin")] {
        if !dir.is_dir() {
            continue;
        }
        let path = dir
            .to_str()
            .filter(|s| !s.contains([':', '\n', '\r']))
            .ok_or_else(|| Error::new("path", "Cannot represent this directory in PATH"))?;
        // The original uses a double-quoted export. Only the final $PATH expands.
        let mut quoted = String::new();
        for c in path.chars() {
            if matches!(c, '\\' | '"' | '$' | '`') {
                quoted.push('\\');
            }
            quoted.push(c);
        }
        parts.push(quoted);
    }
    if parts.is_empty() {
        return Err(Error::new(
            "missing",
            "The selected installation directory is unavailable",
        ));
    }
    Ok(Some(format!(
        "export PATH=\"{}:$PATH\" #FlyEnv-ID-{}",
        parts.join(":"),
        item.id
    )))
}

fn merge(text: &str, id: &str, line: Option<&str>) -> Option<String> {
    let marker = format!("#FlyEnv-ID-{id}");
    let owned = |s: &str| {
        s.trim_start().starts_with("export PATH=")
            && s.trim_end()
                .strip_suffix(&marker)
                .is_some_and(|prefix| prefix.ends_with(char::is_whitespace))
    };
    if line.is_none() && !text.lines().any(owned) {
        return None;
    }
    let mut lines: Vec<_> = text.lines().filter(|s| !owned(s)).collect();
    lines.extend(line);
    Some(lines.join("\n"))
}

impl LanguageProjects {
    pub(super) fn write_environment(
        &self,
        runtime: &dyn ProjectRuntime,
        item: &LanguageProject,
    ) -> Result<()> {
        let root = &item.path;
        let path = root.join(".flyenv");
        self.permit_user_file(&path, true)?;
        if !valid_project_id(&item.id)
            || root.parent().is_none()
            || !root.is_dir()
            || root.canonicalize()? != *root
        {
            return Err(Error::new("ownership", "Project directory changed"));
        }
        let line = export(item, runtime)?;
        let _guard = lock(&EDIT)?;
        match path.symlink_metadata() {
            Ok(meta) if meta.is_file() => {
                files::checked_private_file(&path, root)?;
                let doc = files::read_config(&path, root)?;
                if let Some(text) = merge(&doc.text, &item.id, line.as_deref()) {
                    files::save_private_config(&path, root, &text, &doc.revision)?;
                }
            }
            Ok(_) => {
                return Err(Error::new(
                    "ownership",
                    "Expected a regular project .flyenv file",
                ));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let mut out = tempfile::NamedTempFile::new_in(root)?;
                if let Some(text) = line {
                    write!(out, "#!/bin/zsh\n{text}")?;
                }
                out.as_file().sync_all()?;
                if root.canonicalize()? != *root {
                    return Err(Error::new("ownership", "Project directory changed"));
                }
                out.persist_noclobber(path).map_err(|e| e.error)?;
            }
            Err(e) => return Err(e.into()),
        }
        Ok(())
    }
}
