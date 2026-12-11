//! Pure desktop tool operations and the user's private tool preferences.
mod converters;

use flyenv_core::files;
use flyenv_module_api::module::{ModuleManifest, ModuleOperation, SoftwareModule};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "tools",
    capabilities: &[],
};

#[derive(Debug, Default, Deserialize, Serialize)]
struct Preferences {
    #[serde(default)]
    like: Vec<String>,
    #[serde(default)]
    custom: Vec<Value>,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}

#[derive(Serialize)]
struct Favorites {
    revision: String,
    items: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Favorite {
    id: String,
    revision: String,
    liked: bool,
}

pub struct Tools {
    owner: ManagedDirectory,
    files: Mutex<()>,
}

impl Tools {
    pub fn new(root: &Path) -> Result<Self> {
        let owner = ManagedDirectory::open(root, MANIFEST.type_flag)?;
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            files: Mutex::new(()),
        })
    }

    fn file(&self) -> Result<PathBuf> {
        let path = self.owner.path.join("app.tools.json");
        if !path.is_symlink() && !path.try_exists()? {
            let mut file = tempfile::NamedTempFile::new_in(&self.owner.path)?;
            file.write_all(br#"{"like":[],"custom":[]}"#)?;
            file.as_file().sync_all()?;
            file.persist_noclobber(&path).map_err(|error| error.error)?;
        }
        files::checked_private_file(&path, &self.owner.path)
    }

    fn read(&self, path: &Path) -> Result<(String, Preferences)> {
        let document = files::read_config(path, &self.owner.path)?;
        let data =
            serde_json::from_str(&document.text).map_err(|error| Error::new("tools", error))?;
        Ok((document.revision, data))
    }

    fn favorite(&self, input: Favorite) -> Result<Favorites> {
        if input.id.is_empty()
            || input.id.len() > 80
            || !input
                .id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        {
            return Err(Error::new("argument", "Invalid tool ID"));
        }
        let _guard = lock(&self.files)?;
        let path = self.file()?;
        let (mut revision, mut preferences) = self.read(&path)?;
        if input.revision != revision {
            return Err(Error::new(
                "conflict",
                "Favorites changed. Reload before editing.",
            ));
        }
        let had = preferences.like.iter().any(|id| id == &input.id);
        if had != input.liked {
            if input.liked {
                preferences.like.push(input.id);
            } else {
                preferences.like.retain(|id| id != &input.id);
            }
            let text =
                serde_json::to_string(&preferences).map_err(|error| Error::new("tools", error))?;
            revision =
                files::save_private_config(&path, &self.owner.path, &text, &revision)?.revision;
        }
        Ok(Favorites {
            revision,
            items: preferences.like,
        })
    }
}

impl SoftwareModule for Tools {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }

    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("favorites", |_: Empty| {
                let _guard = lock(&self.files)?;
                let (revision, data) = self.read(&self.file()?)?;
                Ok(Favorites {
                    revision,
                    items: data.like,
                })
            }),
            ModuleOperation::new("setFavorite", |args| self.favorite(args)),
            ModuleOperation::new("convertBase64", converters::convert),
            ModuleOperation::new("parseUrl", converters::url),
            ModuleOperation::new("convertUriComponent", converters::uri_component),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn favorites_keep_legacy_data_and_reject_a_stale_edit() {
        let root = tempfile::tempdir().unwrap();
        let tools = Tools::new(root.path()).unwrap();
        let file = tools.file().unwrap();
        std::fs::write(&file, br#"{"like":["previous-tool"],"custom":[{"id":"old-custom","label":"Existing"}],"extra":"keep"}"#).unwrap();
        let (before, _) = tools.read(&file).unwrap();
        let after = tools
            .favorite(Favorite {
                id: "url-parse".into(),
                revision: before.clone(),
                liked: true,
            })
            .unwrap();
        assert_eq!(after.items, ["previous-tool", "url-parse"]);
        let error = tools
            .favorite(Favorite {
                id: "previous-tool".into(),
                revision: before,
                liked: false,
            })
            .err()
            .unwrap();
        assert_eq!(error.code, "conflict");
        drop(tools);
        let restored = Tools::new(root.path()).unwrap();
        let (_, preferences) = restored.read(&file).unwrap();
        assert_eq!(preferences.like, after.items);
        assert_eq!(preferences.custom[0]["id"], "old-custom");
        assert_eq!(preferences.extra["extra"], "keep");
    }
}
