use super::{CustomTool, CustomTools, Preferences, Tools};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use flyenv_core::files;
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Source {
    path: PathBuf,
    #[serde(default)]
    built_in_ids: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Approval {
    path: PathBuf,
    revision: String,
    source_revision: String,
    #[serde(default)]
    built_in_ids: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Preview {
    revision: String,
    source_revision: String,
    links: Vec<CustomTool>,
    favorites: usize,
    conflicts: usize,
}

#[derive(Deserialize)]
struct LegacyTools {
    like: Option<Vec<String>>,
    custom: Option<Vec<Value>>,
}

fn invalid_backup() -> Error {
    Error::new("legacyTools", "Choose a valid original FlyEnv tools file")
}

fn import_conflict() -> Error {
    Error::new("importConflict", "The backup or current tools changed")
}

impl Tools {
    fn read_legacy_copy(&self, path: &Path) -> Result<String> {
        if !path.is_absolute() {
            return Err(Error::new(
                "argument",
                "Choose an absolute backup file path",
            ));
        }
        let root = self
            .owner
            .path
            .parent()
            .ok_or_else(|| Error::new("internal", "Missing tools parent"))?;
        let parent = path
            .parent()
            .ok_or_else(|| Error::new("argument", "Choose a regular backup file"))?
            .canonicalize()?;
        if parent.starts_with(root.canonicalize()?) {
            return Err(Error::new(
                "argument",
                "Choose a backup outside FlyEnv's data directory",
            ));
        }
        let source = parent.join(
            path.file_name()
                .ok_or_else(|| Error::new("argument", "Choose a regular backup file"))?,
        );
        files::import_config(&source)
    }

    pub(super) fn preview_legacy(&self, input: Source) -> Result<Preview> {
        let source = self.read_legacy_copy(&input.path)?;
        let _guard = lock(&self.files)?;
        let (revision, preferences) = self.current_preferences()?;
        let (preview, _) = merge(&source, revision, preferences, &input.built_in_ids)?;
        Ok(preview)
    }

    pub(super) fn apply_legacy(&self, input: Approval) -> Result<CustomTools> {
        let source = self.read_legacy_copy(&input.path)?;
        if source_revision(&source) != input.source_revision {
            return Err(import_conflict());
        }
        let _guard = lock(&self.files)?;
        let path = self.owner.path.join("app.tools.json");
        let exists = path.try_exists()?;
        let (revision, preferences) = self.current_preferences()?;
        if revision != input.revision {
            return Err(import_conflict());
        }
        let (preview, preferences) = merge(&source, revision, preferences, &input.built_in_ids)?;
        let revision = if preview.links.is_empty() && preview.favorites == 0 {
            preview.revision
        } else {
            let revision = if exists {
                preview.revision.clone()
            } else {
                self.file()?;
                self.read(&path)?.0
            };
            let text =
                serde_json::to_string(&preferences).map_err(|error| Error::new("tools", error))?;
            files::save_private_config(&path, &self.owner.path, &text, &revision)?.revision
        };
        Ok(CustomTools::from_preferences(revision, preferences))
    }

    fn current_preferences(&self) -> Result<(String, Preferences)> {
        let path = self.owner.path.join("app.tools.json");
        if !path.try_exists()? {
            return Ok(("empty".into(), Preferences::default()));
        }
        self.read(&path)
    }
}

fn source_revision(text: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(text.as_bytes()))
}

fn merge(
    source: &str,
    revision: String,
    mut target: Preferences,
    built_in_ids: &[String],
) -> Result<(Preview, Preferences)> {
    let object: Value = serde_json::from_str(source).map_err(|_| invalid_backup())?;
    if object.get("like").is_none() && object.get("custom").is_none() {
        return Err(invalid_backup());
    }
    let legacy: LegacyTools = serde_json::from_value(object).map_err(|_| invalid_backup())?;

    let existing: HashMap<_, _> = target
        .custom
        .iter()
        .filter_map(|value| {
            Some((
                value.get("id")?.as_str()?,
                value.get("component").and_then(Value::as_str),
            ))
        })
        .collect();
    let mut links = Vec::new();
    let mut added = Vec::new();
    let mut conflicts = HashSet::new();
    let mut ids = HashSet::new();
    for value in legacy.custom.unwrap_or_default() {
        let link: CustomTool =
            serde_json::from_value(value.clone()).map_err(|_| invalid_backup())?;
        if link.id.is_empty()
            || link.id.len() > 80
            || !link
                .id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
            || link.label.trim().is_empty()
            || link.component.trim().is_empty()
            || !ids.insert(link.id.clone())
        {
            return Err(invalid_backup());
        }
        if built_in_ids.iter().any(|id| id == &link.id) {
            conflicts.insert(link.id);
            continue;
        }
        match existing.get(link.id.as_str()) {
            Some(component) if *component != Some(link.component.as_str()) => {
                conflicts.insert(link.id);
            }
            Some(_) => {}
            None => {
                links.push(link);
                added.push(value);
            }
        }
    }
    target.custom.extend(added);

    // The original registry includes three tools explicitly withdrawn from V1.
    let removed_tools = ["CodeLibrary", "CodePlay", "SiteSucker"];
    let mut favorites: HashSet<_> = target.like.iter().cloned().collect();
    let before = target.like.len();
    target
        .like
        .extend(legacy.like.unwrap_or_default().into_iter().filter(|id| {
            !id.trim().is_empty()
                && !removed_tools.contains(&id.as_str())
                && !conflicts.contains(id)
                && favorites.insert(id.clone())
        }));
    let preview = Preview {
        revision,
        source_revision: source_revision(source),
        links,
        favorites: target.like.len() - before,
        conflicts: conflicts.len(),
    };
    Ok((preview, target))
}

#[cfg(test)]
mod tests;
