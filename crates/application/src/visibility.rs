//! Display preferences belong to the application. Updating a category commits
//! one patch and preserves keys for other platforms and temporarily absent modules.
use flyenv_shared::{Error, Result, preferences};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::Path};

const FILE: &str = "module-visibility.json";

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Preferences {
    show_item: BTreeMap<String, bool>,
}

#[derive(Deserialize)]
pub(crate) struct Patch {
    modules: Vec<String>,
    visible: bool,
}

#[derive(Serialize)]
pub(crate) struct VisibilityItem {
    module: String,
    visible: bool,
}

impl Preferences {
    fn items(self) -> Vec<VisibilityItem> {
        self.show_item
            .into_iter()
            .map(|(module, visible)| VisibilityItem { module, visible })
            .collect()
    }
    fn read(root: &Path) -> Result<Self> {
        if root.join(FILE).is_symlink() {
            return Err(Error::new(
                "ownership",
                "Module visibility file must be a regular file",
            ));
        }
        preferences::read(root, FILE).map_err(|e| Error::new("settings", e))
    }
}

pub(crate) fn get(root: &Path) -> Result<Vec<VisibilityItem>> {
    Ok(Preferences::read(root)?.items())
}

pub(crate) fn update(root: &Path, patch: Patch) -> Result<Vec<VisibilityItem>> {
    if patch.modules.is_empty()
        || patch.modules.len() > 1024
        || patch.modules.iter().any(|id| {
            id == "settings" || id.is_empty() || id.len() > 160 || id.chars().any(char::is_control)
        })
    {
        return Err(Error::new("argument", "Invalid visibility targets"));
    }
    fs::create_dir_all(root)?;
    let path = root.join("module-visibility.lock");
    if path.is_symlink() {
        return Err(Error::new("ownership", "Invalid visibility lock"));
    }
    let guard = fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)?;
    guard.try_lock().map_err(|e| Error::new("busy", e))?;
    let mut prefs = Preferences::read(root)?;
    for module in patch.modules {
        prefs.show_item.insert(module, patch.visible);
    }
    Ok(preferences::write(root, FILE, prefs)
        .map_err(|e| Error::new("settings", e))?
        .items())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn patch(ids: &[&str], visible: bool) -> Patch {
        Patch {
            modules: ids.iter().map(|id| id.to_string()).collect(),
            visible,
        }
    }
    #[test]
    fn separate_groups_and_stale_clients_preserve_existing_preferences() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        assert!(get(root).unwrap().is_empty());
        update(root, patch(&["one", "future-plugin"], false)).unwrap();
        update(root, patch(&["two"], false)).unwrap();
        update(root, patch(&["one"], true)).unwrap();
        let saved = Preferences::read(root).unwrap().show_item;
        assert!(saved["one"] && !saved["future-plugin"] && !saved["two"]);
        assert!(update(root, patch(&["two", "settings"], true)).is_err());
        assert_eq!(saved, Preferences::read(root).unwrap().show_item);
        let held = fs::File::options()
            .write(true)
            .open(root.join("module-visibility.lock"))
            .unwrap();
        held.lock().unwrap();
        assert!(matches!(update(root, patch(&["three"], true)),Err(e) if e.code=="busy"));
        drop(held);
        update(root, patch(&["three"], true)).unwrap();
        fs::write(root.join(FILE), b"incomplete").unwrap();
        assert!(update(root, patch(&["two"], true)).is_err());
        assert_eq!(fs::read(root.join(FILE)).unwrap(), b"incomplete");
    }
}
