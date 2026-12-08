use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub fn data_dir() -> Result<PathBuf, String> {
    if let Some(root) = std::env::var_os("FLYENV_POC_HOME") {
        let root = PathBuf::from(root);
        if !root.is_absolute() {
            return Err("FLYENV_POC_HOME must be absolute".into());
        }
        return Ok(root);
    }
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("Library/Application Support"));
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")));
    base.map(|base| base.join("FlyEnv-Native-PoC"))
        .ok_or_else(|| "Missing user data directory".to_string())
}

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

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct VersionPreferences {
    dirs: Vec<PathBuf>,
    notes: std::collections::BTreeMap<String, String>,
    selected: String,
}

pub fn get(root: &Path) -> Result<Settings, String> {
    let value: Settings = read(root, "settings.json")?;
    value.validate()?;
    Ok(value)
}

pub fn save(root: &Path, settings: Settings) -> Result<Settings, String> {
    settings.validate()?;
    write(root, "settings.json", settings)
}

pub fn get_versions(root: &Path) -> Result<VersionPreferences, String> {
    read(root, "nginx-preferences.json")
}

pub fn save_versions(
    root: &Path,
    settings: VersionPreferences,
) -> Result<VersionPreferences, String> {
    if settings.dirs.iter().any(|p| !p.is_absolute()) {
        return Err("Scan directory must be absolute".into());
    }
    write(root, "nginx-preferences.json", settings)
}

fn read<T: serde::de::DeserializeOwned + Default>(root: &Path, file: &str) -> Result<T, String> {
    match fs::read(root.join(file)) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| e.to_string()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e.to_string()),
    }
}

fn write<T: Serialize>(root: &Path, file: &str, settings: T) -> Result<T, String> {
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let mut tmp = tempfile::NamedTempFile::new_in(root).map_err(|e| e.to_string())?;
    serde_json::to_writer_pretty(&mut tmp, &settings).map_err(|e| e.to_string())?;
    tmp.flush()
        .and_then(|()| tmp.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    tmp.persist(root.join(file)).map_err(|e| e.to_string())?;
    Ok(settings)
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
