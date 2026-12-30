use flyenv_shared::Result;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionPreferences {
    pub dirs: Vec<PathBuf>,
    pub notes: BTreeMap<String, String>,
    pub selected: String,
}

pub trait VersionPreferencesProvider: Send + Sync {
    /// Opt into the release-specific identity used by the installed-versions
    /// table. Import must use the same key and respect existing path-only notes.
    fn versioned_notes(&self) -> bool {
        false
    }

    fn get_preferences(&self) -> Result<VersionPreferences>;
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences>;
}
