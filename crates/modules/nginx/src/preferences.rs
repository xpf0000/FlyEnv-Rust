use super::NginxModule;
use flyenv_module_api::preferences::{VersionPreferences, VersionPreferencesProvider};
use flyenv_shared::{
    Error, Result,
    preferences::{read, write},
};

impl VersionPreferencesProvider for NginxModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        let parent = self
            .root
            .parent()
            .ok_or_else(|| Error::new("preferences", "Missing application root"))?;
        read(parent, "nginx-preferences.json").map_err(|e| Error::new("preferences", e))
    }
    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        if value.dirs.iter().any(|p| !p.is_absolute()) {
            return Err(Error::new("preferences", "Scan directory must be absolute"));
        }
        let parent = self
            .root
            .parent()
            .ok_or_else(|| Error::new("preferences", "Missing application root"))?;
        write(parent, "nginx-preferences.json", value).map_err(|e| Error::new("preferences", e))
    }
}
