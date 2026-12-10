use super::RedisModule;
use flyenv_core::version_preferences;
use flyenv_module_api::preferences::{VersionPreferences, VersionPreferencesProvider};
use flyenv_shared::{Result, lock};

impl VersionPreferencesProvider for RedisModule {
    fn get_preferences(&self) -> Result<VersionPreferences> {
        version_preferences::read(&self.owner.path)
    }

    fn save_preferences(&self, value: VersionPreferences) -> Result<VersionPreferences> {
        let _files = lock(&self.files)?;
        version_preferences::save(&self.owner.path, value, |path| {
            Ok(lock(&self.bins)?.contains_key(path))
        })
    }
}
