use flyenv_core::files;
use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Language {
    #[serde(rename = "type")]
    pub type_: String,
    pub show: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Group {
    pub id: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Item {
    pub id: String,
    #[serde(rename = "groupID")]
    pub group_id: String,
    pub value: String,
    #[serde(default)]
    pub json: Option<String>,
    #[serde(rename = "fromType")]
    pub from_type: String,
    #[serde(default, rename = "fromPath")]
    pub from_path: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
    #[serde(rename = "toValue")]
    pub to_value: String,
    #[serde(default, rename = "toLang")]
    pub to_lang: Option<String>,
    pub comment: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub revision: String,
    pub langs: Vec<Language>,
    pub group: Vec<Group>,
    pub items: Vec<Item>,
    pub lang_type: String,
    pub group_id: String,
    pub item_id: String,
}

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Stored {
    #[serde(default)]
    langs: Vec<Language>,
    #[serde(default)]
    group: Vec<Group>,
    #[serde(default)]
    items: Vec<Item>,
    #[serde(default)]
    lang_type: String,
    #[serde(default)]
    group_id: String,
    #[serde(default)]
    item_id: String,
}

pub const DEFAULT_LANGUAGES: &[&str] = &[
    "erlang",
    "golang",
    "java",
    "javascript",
    "perl",
    "php",
    "python",
    "ruby",
    "rust",
    "typescript",
];

fn default_stored() -> Stored {
    Stored {
        langs: DEFAULT_LANGUAGES
            .iter()
            .map(|type_| Language {
                type_: (*type_).to_string(),
                show: true,
            })
            .collect(),
        ..Stored::default()
    }
}

pub fn read(path: &Path, root: &Path) -> Result<(String, Snapshot)> {
    let document = files::read_config(path, root)?;
    let mut stored: Stored = serde_json::from_str(&document.text)
        .map_err(|error| Error::new("tools.code-library", error))?;
    if stored.langs.is_empty() {
        stored.langs = default_stored().langs;
    }
    if stored.lang_type.is_empty() {
        stored.lang_type = stored
            .langs
            .iter()
            .find(|lang| lang.show)
            .map(|lang| lang.type_.clone())
            .unwrap_or_default();
    }
    validate(&stored)?;
    Ok((
        document.revision.clone(),
        Snapshot {
            revision: document.revision,
            langs: stored.langs,
            group: stored.group,
            items: stored.items,
            lang_type: stored.lang_type,
            group_id: stored.group_id,
            item_id: stored.item_id,
        },
    ))
}

pub fn write(path: &Path, root: &Path, input: Snapshot) -> Result<Snapshot> {
    let current = files::read_config(path, root)?;
    if current.revision != input.revision {
        return Err(Error::new(
            "conflict",
            "Code Library changed. Reload before editing.",
        ));
    }
    let stored = Stored {
        langs: input.langs,
        group: input.group,
        items: input.items,
        lang_type: input.lang_type,
        group_id: input.group_id,
        item_id: input.item_id,
    };
    validate(&stored)?;
    let text =
        serde_json::to_string(&stored).map_err(|error| Error::new("tools.code-library", error))?;
    let revision = files::save_private_config(path, root, &text, &current.revision)?.revision;
    Ok(Snapshot {
        revision,
        langs: stored.langs,
        group: stored.group,
        items: stored.items,
        lang_type: stored.lang_type,
        group_id: stored.group_id,
        item_id: stored.item_id,
    })
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 80
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn validate(stored: &Stored) -> Result<()> {
    let mut languages = std::collections::BTreeSet::new();
    for lang in &stored.langs {
        if !valid_id(&lang.type_) || !languages.insert(lang.type_.clone()) {
            return Err(Error::new("argument", "Invalid or duplicate code language"));
        }
    }
    let mut groups = std::collections::BTreeSet::new();
    for group in &stored.group {
        if !valid_id(&group.id)
            || !groups.insert(group.id.clone())
            || group.name.trim().is_empty()
            || !languages.contains(&group.type_)
        {
            return Err(Error::new("argument", "Invalid code library group"));
        }
    }
    let mut items = std::collections::BTreeSet::new();
    for item in &stored.items {
        if !valid_id(&item.id)
            || !items.insert(item.id.clone())
            || item.name.trim().is_empty()
            || !languages.contains(&item.from_type)
            || (!item.group_id.is_empty() && !groups.contains(&item.group_id))
        {
            return Err(Error::new("argument", "Invalid code library item"));
        }
    }
    if !stored.lang_type.is_empty() && !languages.contains(&stored.lang_type) {
        return Err(Error::new("argument", "Invalid selected code language"));
    }
    if !stored.group_id.is_empty() && !groups.contains(&stored.group_id) {
        return Err(Error::new("argument", "Invalid selected code group"));
    }
    if !stored.item_id.is_empty() && !items.contains(&stored.item_id) {
        return Err(Error::new("argument", "Invalid selected code item"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initializes_languages_and_round_trips() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("code-library.json");
        std::fs::write(&path, b"{}").unwrap();
        let (revision, snapshot) = read(&path, root.path()).unwrap();
        assert_eq!(snapshot.langs.len(), DEFAULT_LANGUAGES.len());
        let mut next = snapshot;
        next.revision = revision;
        next.items.push(Item {
            id: "item-1".into(),
            group_id: String::new(),
            value: "console.log(1)".into(),
            json: None,
            from_type: "javascript".into(),
            from_path: None,
            to: None,
            to_value: String::new(),
            to_lang: None,
            comment: String::new(),
            name: "Example".into(),
        });
        let updated = write(&path, root.path(), next).unwrap();
        assert_ne!(updated.revision, "");
        assert_eq!(updated.items[0].name, "Example");
    }

    #[test]
    fn rejects_group_language_mismatch() {
        let stored = Stored {
            langs: vec![Language {
                type_: "rust".into(),
                show: true,
            }],
            group: vec![Group {
                id: "g".into(),
                type_: "python".into(),
                name: "x".into(),
            }],
            ..Stored::default()
        };
        assert!(validate(&stored).is_err());
    }
}
