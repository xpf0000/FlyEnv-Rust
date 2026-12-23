use super::NginxModule;
use flyenv_module_api::preferences::{VersionPreferences, VersionPreferencesProvider};
use flyenv_shared::{
    Error, Result, lock,
    preferences::{read, write},
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Identity {
    bin: PathBuf,
    install_dir: PathBuf,
    version: String,
}

// The legacy preferences routes still exchange exactly the shared three fields.
#[derive(Default, Deserialize, Serialize)]
pub(super) struct Profile {
    #[serde(flatten)]
    preferences: VersionPreferences,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    identity: Option<Identity>,
}

impl NginxModule {
    fn preference_root(&self) -> Result<&Path> {
        self.state
            .parent()
            .ok_or_else(|| Error::new("preferences", "Missing application root"))
    }

    pub(super) fn version_profile(&self) -> Result<Profile> {
        let mut stored: Profile = read(self.preference_root()?, "nginx-preferences.json")
            .map_err(|e| Error::new("preferences", e))?;
        stored.identity = stored
            .identity
            .filter(|id| id.bin == Path::new(&stored.preferences.selected));
        Ok(stored)
    }
}

impl VersionPreferencesProvider for NginxModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        Ok(self.version_profile()?.preferences)
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        if value.dirs.iter().any(|p| !p.is_absolute()) {
            return Err(Error::new("preferences", "Scan directory must be absolute"));
        }
        let previous = self.version_profile()?;
        let changed = previous.preferences.selected != value.selected;
        // Saving a note or directory must not silently adopt an upgraded binary.
        let identity = if changed || previous.preferences == value {
            lock(&self.versions)?
                .get(Path::new(&value.selected))
                .map(|row| Identity {
                    bin: row.bin.clone(),
                    install_dir: row.install_dir.clone(),
                    version: row.version.clone(),
                })
        } else {
            None
        };
        let stored = Profile {
            preferences: value,
            identity: identity.or(if changed { None } else { previous.identity }),
        };
        write(self.preference_root()?, "nginx-preferences.json", &stored)
            .map_err(|e| Error::new("preferences", e))?;
        Ok(stored.preferences)
    }
}
