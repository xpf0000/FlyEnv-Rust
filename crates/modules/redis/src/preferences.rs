use super::RedisModule;
use flyenv_core::files::checked_private_file;
use flyenv_module_api::preferences::{VersionPreferences, VersionPreferencesProvider};
use flyenv_shared::{Error, Result, lock, preferences};
use std::path::Path;

const FILE: &str = "preferences.json";

impl VersionPreferencesProvider for RedisModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        let root = &self.owner.path;
        if root.canonicalize()? != *root {
            return Err(Error::new("ownership", root.display()));
        }
        let path = root.join(FILE);
        if path.is_symlink() || path.try_exists()? {
            checked_private_file(&path, root)?;
        }
        preferences::read(root, FILE).map_err(|error| Error::new("preferences", error))
    }

    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        if value.dirs.iter().any(|dir| !dir.is_absolute()) {
            return Err(Error::new("preferences", "Scan directory must be absolute"));
        }
        let _files = lock(&self.files)?;
        let saved = self.get_preferences()?;
        // A removed installation can remain the user's saved choice while notes or directories change.
        // A new choice must come from verified discovery. Service actions recheck the program.
        if !value.selected.is_empty()
            && value.selected != saved.selected
            && !lock(&self.bins)?.contains_key(Path::new(&value.selected))
        {
            return Err(Error::new("selection", "Select a scanned Redis executable"));
        }
        preferences::write(&self.owner.path, FILE, value)
            .map_err(|error| Error::new("preferences", error))
    }
}
