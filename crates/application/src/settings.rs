pub use flyenv_platform::paths::data_dir;
use flyenv_shared::preferences::{read, write};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    locale: String,
    theme: String,
    accent: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            locale: "en".into(),
            theme: "system".into(),
            accent: "#409eff".into(),
        }
    }
}

impl Settings {
    pub(crate) fn is_chinese(&self) -> bool {
        self.locale == "zh-CN"
    }

    fn validate(&self) -> Result<(), String> {
        if !matches!(self.locale.as_str(), "en" | "zh-CN")
            || !matches!(self.theme.as_str(), "system" | "light" | "dark")
            || !self
                .accent
                .strip_prefix('#')
                .is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
        {
            return Err("Invalid appearance settings".into());
        }
        Ok(())
    }
}

pub fn get(root: &Path) -> Result<Settings, String> {
    let value: Settings = read(root, "settings.json")?;
    value.validate()?;
    Ok(value)
}

pub fn save(root: &Path, settings: Settings) -> Result<Settings, String> {
    settings.validate()?;
    super::visibility::before_appearance_save(root).map_err(|e| e.message)?;
    write(root, "settings.json", settings)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_before_replacing_existing_settings() {
        let root = tempfile::tempdir().unwrap();
        let settings = Settings {
            theme: "dark".into(),
            locale: "zh-CN".into(),
            accent: "#3467ac".into(),
        };
        let saved = save(root.path(), settings).unwrap();
        assert_eq!(get(root.path()).unwrap(), saved);
        let invalid = Settings {
            theme: "other".into(),
            ..Settings::default()
        };
        assert!(save(root.path(), invalid).is_err());
        assert_eq!(get(root.path()).unwrap(), saved);
    }
}
