//! Skills.vue + SkillView.vue (c39c72d). Only the latest successful list
//! grants file access; the renderer supplies an opaque ID, never a path.
pub(super) mod disk;
#[cfg(test)]
mod tests;
use super::{AiCli, Client, Empty, Paths, run_cli};
use flyenv_module_api::module::ModuleOperation;
use flyenv_platform::command::check_active;
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

#[derive(Default)]
pub(super) struct Skills(Mutex<Vec<Entry>>);

pub(super) struct Entry {
    pub(super) name: String,
    pub(super) description: String,
    pub(super) path: Option<PathBuf>,
    pub(super) builtin: bool,
}

#[derive(Serialize)]
struct Row {
    id: String,
    name: String,
    description: String,
    builtin: bool,
    located: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Save {
    pub(super) id: String,
    pub(super) revision: String,
    pub(super) text: String,
}
#[derive(Serialize, Default)]
pub(super) struct Document {
    text: String,
    revision: String,
    editable: bool,
    missing: bool,
}

fn invalid() -> Error {
    Error::new(
        "skill",
        "The skill is inaccessible. Refresh the list and try again.",
    )
}

impl Entry {
    fn id(&self, index: usize) -> String {
        let mut hash = Sha256::new();
        hash.update(index.to_le_bytes());
        hash.update([u8::from(self.builtin)]);
        if let Some(path) = &self.path {
            hash.update(path.as_os_str().as_encoded_bytes());
        }
        format!("{:x}", hash.finalize())
    }
    fn row(&self, index: usize) -> Row {
        Row {
            id: self.id(index),
            name: self.name.clone(),
            description: if self.description.is_empty() {
                self.path
                    .as_deref()
                    .map(|file| file.display().to_string())
                    .unwrap_or_default()
            } else {
                self.description.clone()
            },
            builtin: self.builtin,
            located: self.path.is_some(),
        }
    }
}

fn selected<'a>(paths: &Paths, entries: &'a [Entry], id: &str) -> Result<&'a Entry> {
    entries
        .iter()
        .enumerate()
        .find_map(|(i, entry)| (entry.id(i) == id).then_some(entry))
        .filter(|entry| {
            entry
                .path
                .as_deref()
                .is_none_or(|p| disk::allowed(paths, p))
        })
        .ok_or_else(invalid)
}

impl AiCli {
    pub(super) fn skill_operations(&self) -> Vec<ModuleOperation<'_>> {
        if !matches!(self.client, Client::CopilotCli | Client::Antigravity) {
            return vec![];
        }
        let mut operations = vec![
            ModuleOperation::new("listSkills", |_: Empty| {
                let mut entries = lock(&self.skills.0)?;
                let paths = self.paths()?;
                let next = if self.client == Client::Antigravity {
                    disk::antigravity(&paths)?
                } else {
                    let output = run_cli(self.client, &paths, &["skill", "list", "--json"])?;
                    copilot(&paths, &output)?
                };
                *entries = next;
                Ok(entries
                    .iter()
                    .enumerate()
                    .map(|(i, entry)| entry.row(i))
                    .collect::<Vec<_>>())
            }),
            ModuleOperation::new("openSkillsDir", |_: Empty| {
                let paths = self.paths()?;
                let entries = lock(&self.skills.0)?;
                disk::finder(&paths, &root(self.client, &paths, &entries), false)
            }),
            ModuleOperation::new("openSkillDir", |request: Selection| {
                self.skills.show(&self.paths()?, request, false)
            }),
            ModuleOperation::new("revealSkillFile", |request: Selection| {
                self.skills.show(&self.paths()?, request, true)
            }),
            ModuleOperation::new("readSkill", |request: Selection| {
                let entries = lock(&self.skills.0)?;
                disk::read(selected(&self.paths()?, &entries, &request.id)?)
            }),
            ModuleOperation::new("saveSkill", |request: Save| {
                let entries = lock(&self.skills.0)?;
                disk::save(selected(&self.paths()?, &entries, &request.id)?, &request)
            }),
        ];
        if self.client == Client::Antigravity {
            operations.push(ModuleOperation::new("prepareSkillsDir", |_: Empty| {
                disk::prepare(&self.paths()?)
            }));
        }
        operations
    }
}

impl Skills {
    fn show(&self, paths: &Paths, request: Selection, reveal: bool) -> Result<bool> {
        let entries = lock(&self.0)?;
        let file = selected(paths, &entries, &request.id)?
            .path
            .as_deref()
            .ok_or_else(invalid)?;
        disk::finder(
            paths,
            if reveal {
                file
            } else {
                file.parent().ok_or_else(invalid)?
            },
            reveal,
        )
    }
}

fn root(client: Client, paths: &Paths, entries: &[Entry]) -> PathBuf {
    if client == Client::Antigravity {
        return paths.config.join("skills");
    }
    entries
        .iter()
        .filter_map(|entry| entry.path.as_deref())
        .find_map(|file| file.parent()?.parent())
        .map_or_else(|| paths.home.join(".copilot"), Path::to_owned)
}

fn copilot(paths: &Paths, output: &[u8]) -> Result<Vec<Entry>> {
    let Some(start) = output.iter().position(|b| matches!(b, b'[' | b'{')) else {
        return Ok(vec![]);
    };
    let value: serde_json::Value =
        serde_json::from_slice(&output[start..]).map_err(|_| invalid())?;
    let Some(rows) = value.as_array().or_else(|| value["skills"].as_array()) else {
        return Ok(vec![]);
    };
    Ok(rows
        .iter()
        .map(|row| {
            let field = |key: &str| row[key].as_str().unwrap_or_default().to_owned();
            let mut name = field("name");
            let source = field("source");
            if !source.is_empty() {
                name.push_str(&format!(" ({source})"));
            }
            let file = PathBuf::from(field("path"));
            // A CLI record alone must not grant access to an unrelated document.
            let path = (disk::allowed(paths, &file)
                && file.file_name().is_some_and(|n| n == "SKILL.md")
                && file
                    .parent()
                    .and_then(Path::parent)
                    .and_then(Path::file_name)
                    .is_some_and(|n| n == "skills"))
            .then_some(file);
            Entry {
                name,
                description: field("description"),
                path,
                builtin: false,
            }
        })
        .collect())
}
