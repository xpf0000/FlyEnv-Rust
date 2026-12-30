//! Display preferences belong to the application. Updating a category commits
//! one patch and preserves keys for other platforms and temporarily absent modules.
use flyenv_core::user_config;
use flyenv_shared::{Error, Result, preferences};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::Path};

pub(crate) const FILE: &str = "module-visibility.json";
const CURRENT_VERSION: u32 = 1;

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Preferences {
    show_item: BTreeMap<String, bool>,
    #[serde(default)]
    onboarding_version: Option<u32>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    legacy_imports: std::collections::BTreeSet<String>,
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

pub(crate) fn valid_id(id: &str) -> bool {
    id != "settings" && !id.is_empty() && id.len() <= 160 && !id.chars().any(char::is_control)
}

impl Preferences {
    fn from_user(data: &serde_json::Value) -> Self {
        let mut prefs = Self::initial(true);
        if let Some(version) = data["moduleOnboardingVersion"].as_u64() {
            prefs.onboarding_version = Some(u32::from(version > 0));
        }
        if let Some(entries) = data["setup"]["common"]["showItem"].as_object() {
            for (key, value) in entries {
                if valid_id(key)
                    && let Some(show) = value.as_bool()
                {
                    prefs.show_item.insert(key.clone(), show);
                }
            }
        }
        prefs.legacy_imports =
            serde_json::from_value(data["flyenvNativeImports"].clone()).unwrap_or_default();
        prefs
    }

    pub(crate) fn apply_to_user(&self, data: &mut serde_json::Value) -> Result<()> {
        for (key, show) in &self.show_item {
            user_config::set(data, &["setup", "common", "showItem", key], (*show).into())?;
        }
        if !self.legacy_imports.is_empty() {
            user_config::set(
                data,
                &["flyenvNativeImports"],
                serde_json::json!(self.legacy_imports),
            )?;
        }
        let version = self.onboarding_version.unwrap_or(CURRENT_VERSION);
        if data["moduleOnboardingVersion"].as_u64().unwrap_or(0) < u64::from(version) {
            data["moduleOnboardingVersion"] = version.into();
        }
        Ok(())
    }

    fn initial(existing_user: bool) -> Self {
        Self {
            onboarding_version: Some(if existing_user { CURRENT_VERSION } else { 0 }),
            ..Default::default()
        }
    }

    #[cfg(target_os = "macos")]
    fn read_current(root: &Path) -> Result<Self> {
        crate::settings::legacy::read_consistently(root, |snapshot| match snapshot {
            Some(snapshot) => match snapshot.visibility {
                Some(bytes) => {
                    serde_json::from_str(&bytes).map_err(|error| Error::new("settings", error))
                }
                None => Ok(Self::initial(snapshot.appearance.is_some())),
            },
            None => Self::read(root),
        })
    }

    #[cfg(not(target_os = "macos"))]
    fn read_current(root: &Path) -> Result<Self> {
        Self::read(root)
    }

    fn items(self) -> Vec<VisibilityItem> {
        self.show_item
            .into_iter()
            .map(|(module, visible)| VisibilityItem { module, visible })
            .collect()
    }
    pub(crate) fn startup(self) -> ModuleStartup {
        ModuleStartup {
            onboarding_version: self.onboarding_version.unwrap_or(CURRENT_VERSION),
            visibility: self.items(),
        }
    }

    pub(crate) fn read(root: &Path) -> Result<Self> {
        if let Some(data) = user_config::read(root)? {
            return Ok(Self::from_user(&data));
        }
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
            super::settings::read_current(root).map_err(|e| Error::new("settings", e))?;
        }
        Ok(Self::initial(existing_user))
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn imported_from(&self, receipt: &str) -> bool {
        self.legacy_imports.contains(receipt)
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn onboarding_pending(&self) -> bool {
        self.onboarding_version == Some(0)
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn restore_legacy(
        &mut self,
        visible: BTreeMap<String, bool>,
        onboarding: u32,
        receipt: String,
    ) -> Vec<VisibilityItem> {
        let mut restored = Vec::new();
        for (module, visible) in visible {
            if let std::collections::btree_map::Entry::Vacant(entry) =
                self.show_item.entry(module.clone())
            {
                entry.insert(visible);
                restored.push(VisibilityItem { module, visible });
            }
        }
        self.onboarding_version = Some(
            self.onboarding_version
                .unwrap_or(CURRENT_VERSION)
                .max(onboarding),
        );
        self.legacy_imports.insert(receipt);
        restored
    }
}

pub(crate) fn get(root: &Path) -> Result<Vec<VisibilityItem>> {
    Ok(Preferences::read_current(root)?.items())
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
    if user_config::supports(root) {
        user_config::edit(root, |data| prefs.apply_to_user(data))?;
        return Ok(prefs);
    }
    preferences::write(root, FILE, prefs).map_err(|e| Error::new("settings", e))
}

pub(crate) fn locked<T>(root: &Path, action: impl FnOnce() -> Result<T>) -> Result<T> {
    let _lock = exclusive(root)?;
    #[cfg(target_os = "macos")]
    crate::settings::legacy::recover(root)?;
    action()
}

pub(crate) fn startup(root: &Path) -> Result<ModuleStartup> {
    if let Some(data) = user_config::read(root)? {
        return Ok(Preferences::from_user(&data).startup());
    }
    if root.join(FILE).try_exists()? {
        return Ok(Preferences::read_current(root)?.startup());
    }
    locked(root, || read_or_initialize(root).map(Preferences::startup))
}

fn read_or_initialize(root: &Path) -> Result<Preferences> {
    let prefs = Preferences::read(root)?;
    if root.join(FILE).try_exists()? {
        return Ok(prefs);
    }
    // Record the original distinction before any normal preferences write.
    persist(root, prefs)
}

pub(crate) fn before_appearance_save(root: &Path) -> Result<()> {
    if user_config::supports(root) {
        return Ok(());
    }
    if !root.join(FILE).try_exists()? && !root.join("settings.json").try_exists()? {
        read_or_initialize(root)?;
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
    locked(root, || complete_locked(root, request))
}

fn complete_locked(root: &Path, request: Complete) -> Result<Completion> {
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
    locked(root, || update_locked(root, patch))
}

fn update_locked(root: &Path, patch: Patch) -> Result<Vec<VisibilityItem>> {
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
