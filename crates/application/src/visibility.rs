//! Display preferences belong to the application. Updating a category commits
//! one patch and preserves keys for other platforms and temporarily absent modules.
use flyenv_shared::{Error, Result, preferences};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::Path};

const FILE: &str = "module-visibility.json";
const CURRENT_VERSION: u32 = 1;

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Preferences {
    show_item: BTreeMap<String, bool>,
    #[serde(default)]
    onboarding_version: Option<u32>,
}

#[derive(Deserialize)]
pub(crate) struct Patch {
    modules: Vec<String>,
    visible: bool,
    #[serde(default, rename = "onboardingVersion")]
    onboarding_version: Option<u32>,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct VisibilityItem {
    module: String,
    visible: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ModuleStartup {
    onboarding_version: u32,
    visibility: Vec<VisibilityItem>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Complete {
    onboarding_version: u32,
    visibility: Option<Vec<VisibilityItem>>,
}

#[derive(Serialize)]
pub(crate) struct Completion {
    committed: bool,
    state: ModuleStartup,
}

fn valid_id(id: &str) -> bool {
    id != "settings" && !id.is_empty() && id.len() <= 160 && !id.chars().any(char::is_control)
}

impl Preferences {
    fn items(self) -> Vec<VisibilityItem> {
        self.show_item
            .into_iter()
            .map(|(module, visible)| VisibilityItem { module, visible })
            .collect()
    }
    fn startup(self) -> ModuleStartup {
        ModuleStartup {
            onboarding_version: self.onboarding_version.unwrap_or(CURRENT_VERSION),
            visibility: self.items(),
        }
    }

    fn read(root: &Path) -> Result<Self> {
        if root.join(FILE).is_symlink() {
            return Err(Error::new(
                "ownership",
                "Module visibility file must be a regular file",
            ));
        }
        if root.join(FILE).try_exists()? {
            return preferences::read(root, FILE).map_err(|e| Error::new("settings", e));
        }
        let previous = root.join("settings.json");
        if previous.is_symlink() {
            return Err(Error::new("ownership", "Invalid appearance preferences"));
        }
        let existing_user = previous.try_exists()?;
        if existing_user {
            super::settings::get(root).map_err(|e| Error::new("settings", e))?;
        }
        Ok(Self {
            show_item: BTreeMap::new(),
            onboarding_version: Some(if existing_user { CURRENT_VERSION } else { 0 }),
        })
    }
}

pub(crate) fn get(root: &Path) -> Result<Vec<VisibilityItem>> {
    Ok(Preferences::read(root)?.items())
}

struct VisibilityLock(fs::File);

impl Drop for VisibilityLock {
    fn drop(&mut self) {
        // A concurrently forked child can briefly retain the open file description.
        let _ = self.0.unlock();
    }
}

fn exclusive(root: &Path) -> Result<VisibilityLock> {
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
    guard.try_lock().map_err(|e| match e {
        fs::TryLockError::WouldBlock => Error::new("busy", "Module preferences are locked"),
        fs::TryLockError::Error(error) => Error::from(error),
    })?;
    Ok(VisibilityLock(guard))
}

fn persist(root: &Path, prefs: Preferences) -> Result<Preferences> {
    preferences::write(root, FILE, prefs).map_err(|e| Error::new("settings", e))
}

pub(crate) fn startup(root: &Path) -> Result<ModuleStartup> {
    if root.join(FILE).try_exists()? {
        return Ok(Preferences::read(root)?.startup());
    }
    let _lock = exclusive(root)?;
    let prefs = Preferences::read(root)?;
    if root.join(FILE).try_exists()? {
        return Ok(prefs.startup());
    }
    // Record the original distinction before any normal preferences write.
    Ok(persist(root, prefs)?.startup())
}

pub(crate) fn before_appearance_save(root: &Path) -> Result<()> {
    if !root.join(FILE).try_exists()? && !root.join("settings.json").try_exists()? {
        startup(root)?;
    }
    Ok(())
}

pub(crate) fn complete(root: &Path, request: Complete) -> Result<Completion> {
    if request.onboarding_version != CURRENT_VERSION {
        return Err(Error::new("argument", "Unsupported onboarding version"));
    }
    let mut ids = std::collections::BTreeSet::new();
    if let Some(items) = &request.visibility
        && (items.len() > 1024
            || items
                .iter()
                .any(|item| !valid_id(&item.module) || !ids.insert(&item.module)))
    {
        return Err(Error::new("argument", "Invalid onboarding targets"));
    }
    let _lock = exclusive(root)?;
    let mut prefs = Preferences::read(root)?;
    if prefs.onboarding_version.unwrap_or(CURRENT_VERSION) >= CURRENT_VERSION {
        return Ok(Completion {
            committed: false,
            state: prefs.startup(),
        });
    }
    if let Some(items) = request.visibility {
        prefs
            .show_item
            .extend(items.into_iter().map(|item| (item.module, item.visible)));
    }
    prefs.onboarding_version = Some(CURRENT_VERSION);
    Ok(Completion {
        committed: true,
        state: persist(root, prefs)?.startup(),
    })
}

pub(crate) fn update(root: &Path, patch: Patch) -> Result<Vec<VisibilityItem>> {
    if patch.modules.is_empty()
        || patch.modules.len() > 1024
        || patch.modules.iter().any(|id| !valid_id(id))
    {
        return Err(Error::new("argument", "Invalid visibility targets"));
    }
    let _lock = exclusive(root)?;
    let mut prefs = Preferences::read(root)?;
    if patch
        .onboarding_version
        .is_some_and(|expected| expected != prefs.onboarding_version.unwrap_or(CURRENT_VERSION))
    {
        return Err(Error::new(
            "conflict",
            "Module preferences changed since this window opened",
        ));
    }
    for module in patch.modules {
        prefs.show_item.insert(module, patch.visible);
    }
    Ok(persist(root, prefs)?.items())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn patch(ids: &[&str], visible: bool) -> Patch {
        Patch {
            modules: ids.iter().map(|id| id.to_string()).collect(),
            onboarding_version: None,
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
        held.unlock().unwrap();
        update(root, patch(&["three"], true)).unwrap();
        fs::write(root.join(FILE), b"incomplete").unwrap();
        assert!(update(root, patch(&["two"], true)).is_err());
        assert_eq!(fs::read(root.join(FILE)).unwrap(), b"incomplete");
    }
}
