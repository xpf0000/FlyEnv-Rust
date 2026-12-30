//! Shared suggestions and the active settings in a specific PHP installation
//! are independent. Only the latter writes php.ini.
use super::ini;
#[cfg(unix)]
use super::{PhpModule, document};
#[cfg(unix)]
use flyenv_module_api::module::ConfigProvider;
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

const FILE: &str = "disable-functions.json";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Row {
    pub(super) bin: PathBuf,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Edit {
    pub(super) bin: PathBuf,
    previous: Vec<String>,
    selected: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Candidates {
    previous: Vec<String>,
    candidates: Vec<String>,
}
#[derive(Serialize)]
pub(super) struct Settings {
    selected: Vec<String>,
    candidates: Vec<String>,
}

fn selected(text: &str) -> Vec<String> {
    ini::directive(text, "disable_functions")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

fn valid(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .enumerate()
            .all(|(i, c)| c == b'_' || c.is_ascii_alphabetic() || (i != 0 && c.is_ascii_digit()))
}

fn candidates(root: &Path) -> Result<Vec<String>> {
    if root.join(FILE).symlink_metadata().is_ok() {
        flyenv_core::files::checked_private_file(&root.join(FILE), root)?;
        return flyenv_shared::preferences::read(root, FILE)
            .map_err(|e| Error::new("preferences", e));
    }
    Ok(include_str!("disable-functions.txt")
        .lines()
        .map(str::to_owned)
        .collect())
}

fn changed() -> Error {
    Error::new(
        "conflict",
        "Disabled functions changed. Reopen this panel before saving.",
    )
}

pub(super) fn settings(root: &Path, text: &str) -> Result<Settings> {
    Ok(Settings {
        selected: selected(text),
        candidates: candidates(root)?,
    })
}

impl Edit {
    pub(super) fn apply(&self, text: &str) -> Result<String> {
        if selected(text) != self.previous {
            return Err(changed());
        }
        // Retain existing non-standard values without accepting new ini syntax.
        if self.selected.iter().any(|name| {
            !valid(name)
                && (!self.previous.contains(name)
                    || name.contains(['\r', '\n', ';', '#', '"', '\'']))
        }) {
            return Err(Error::new("argument", "Invalid PHP function name"));
        }
        let next = patch(text, &self.selected.join(","));
        if selected(&next) != self.selected {
            return Err(Error::new("config", "Could not update disable_functions"));
        }
        Ok(next)
    }
}

pub(super) fn store_candidates<T>(root: &Path, files: &Mutex<T>, edit: Candidates) -> Result<bool> {
    let _guard = lock(files)?;
    if candidates(root)? != edit.previous {
        return Err(changed());
    }
    let mut seen = std::collections::HashSet::new();
    if edit
        .candidates
        .iter()
        .any(|name| !valid(name) || !seen.insert(name))
    {
        return Err(Error::new("argument", "Invalid or duplicate PHP function"));
    }
    flyenv_shared::preferences::write(root, FILE, edit.candidates)
        .map_err(|e| Error::new("preferences", e))?;
    Ok(true)
}

#[cfg(unix)]
impl PhpModule {
    fn disabled_file(&self, bin: &Path) -> Result<flyenv_module_api::files::ConfigFile> {
        let kind = self.paths(bin)?.target(document::Document::Ini).kind;
        self.read_target(&kind)
    }

    pub(super) fn disabled(&self, row: Row) -> Result<Settings> {
        let file = self.disabled_file(&row.bin)?;
        settings(&self.owner.path, &file.text)
    }

    pub(super) fn save_disabled(&self, edit: Edit) -> Result<bool> {
        let file = self.disabled_file(&edit.bin)?;
        let next = edit.apply(&file.text)?;
        if next != file.text {
            ConfigProvider::save(self, &next, &file.revision)?;
        }
        Ok(true)
    }

    pub(super) fn save_candidates(&self, edit: Candidates) -> Result<bool> {
        store_candidates(&self.owner.path, &self.files, edit)
    }
}

// Update the effective key, preserving other sections, comments and line endings.
fn patch(text: &str, value: &str) -> String {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut section = "";
    let mut offset = 0;
    let (mut global, mut php, mut header) = (None, None, None);
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim();
        if let Some((name, _)) = trimmed.strip_prefix('[').and_then(|s| s.split_once(']')) {
            section = name.trim();
            if section == "PHP" {
                header = Some(offset + line.len())
            }
        } else if matches!(section, "" | "PHP")
            && let Some((key, raw)) = line.split_once('=')
            && key.trim() == "disable_functions"
        {
            let start = offset + key.len() + 1;
            let end = start + raw.split(';').next().unwrap_or_default().trim_end().len();
            if section == "PHP" {
                php = Some(start..end)
            } else {
                global = Some(start..end)
            }
        }
        offset += line.len();
    }
    let mut result = text.to_owned();
    if let Some(range) = php.or(global) {
        let gap = if text[range.end..].starts_with(';') {
            " "
        } else {
            ""
        };
        result.replace_range(range, &format!(" {value}{gap}"));
    } else {
        let pos = header.unwrap_or(text.len());
        let gap = if pos > 0 && !text[..pos].ends_with('\n') {
            newline
        } else {
            ""
        };
        let title = if header.is_none() {
            format!("[PHP]{newline}")
        } else {
            String::new()
        };
        result.insert_str(
            pos,
            &format!("{gap}{title}disable_functions = {value}{newline}"),
        );
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edit_only_effective_key_and_keep_line_endings() {
        let text = "disable_functions = old\r\n[PHP]\r\ndisable_functions = first\r\ndisable_functions = a,b ; note\r\n[other]\r\ndisable_functions_new=2\r\ndisable_functions=keep";
        assert_eq!(selected(text), ["a", "b"]);
        assert_eq!(patch(text, "a,c"), text.replace("a,b", "a,c"));
        assert!(selected(&patch(text, "")).is_empty());
        for before in [
            "",
            "[PHP]",
            "; disable_functions = none\n[other]\n",
            "[PHP]\n[other]\n",
        ] {
            assert_eq!(selected(&patch(before, "a,b")), ["a", "b"]);
        }
    }
}
