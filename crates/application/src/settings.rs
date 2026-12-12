pub use flyenv_platform::paths::data_dir;
use flyenv_shared::preferences::{read, write};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    locale: String,
    theme: String,
    accent: String,
    #[serde(default, rename = "trayStyle", skip_serializing_if = "Option::is_none")]
    tray_style: Option<TrayStyle>,
    #[serde(default, rename = "appFont", skip_serializing_if = "Option::is_none")]
    app_font: Option<String>,
    #[serde(default, rename = "codeFont", skip_serializing_if = "Option::is_none")]
    code_font: Option<String>,
    #[serde(
        default,
        rename = "editorConfig",
        skip_serializing_if = "Option::is_none"
    )]
    editor_config: Option<EditorConfig>,
}

#[cfg(target_os = "macos")]
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FontQuery {}

#[cfg(target_os = "macos")]
#[derive(Serialize)]
pub(crate) struct FontFamilies {
    pub families: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct EditorConfig {
    theme: EditorTheme,
    font_size: f64,
    line_height: f64,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
enum EditorTheme {
    VsDark,
    VsLight,
    #[serde(alias = "hc-dark")]
    HcBlack,
    HcLight,
    Auto,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum TrayStyle {
    Classic,
    Modern,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            locale: "en".into(),
            theme: "system".into(),
            accent: "#409eff".into(),
            tray_style: None,
            app_font: None,
            code_font: None,
            editor_config: None,
        }
    }
}

impl Settings {
    pub(crate) fn is_chinese(&self) -> bool {
        self.locale == "zh-CN"
    }

    fn validate(&self) -> Result<(), String> {
        for name in [&self.app_font, &self.code_font].into_iter().flatten() {
            if name.chars().any(char::is_control) {
                return Err("Invalid font family".into());
            }
        }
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
    if !root
        .join("settings.json")
        .try_exists()
        .map_err(|e| e.to_string())?
    {
        // ConfigManager initializes a new profile with vs-dark. Existing files
        // without editorConfig keep the original renderer fallback (auto).
        return Ok(Settings {
            editor_config: Some(EditorConfig {
                theme: EditorTheme::VsDark,
                font_size: 16.0,
                line_height: 2.0,
            }),
            ..Settings::default()
        });
    }
    let value: Settings = read(root, "settings.json")?;
    value.validate()?;
    Ok(value)
}

pub fn save(root: &Path, mut settings: Settings) -> Result<Settings, String> {
    settings.validate()?;
    super::visibility::before_appearance_save(root).map_err(|e| e.message)?;
    // An older client may omit fields that have already been committed.
    // Read the actual file here so a first legacy save keeps its original shape.
    let current: Settings = read(root, "settings.json")?;
    settings.tray_style = settings.tray_style.or(current.tray_style);
    settings.app_font = settings.app_font.or(current.app_font);
    settings.code_font = settings.code_font.or(current.code_font);
    settings.editor_config = settings.editor_config.or(current.editor_config);
    settings.validate()?;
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
            tray_style: Some(TrayStyle::Classic),
            ..Settings::default()
        };
        let saved = save(root.path(), settings).unwrap();
        assert_eq!(get(root.path()).unwrap(), saved);
        let invalid = Settings {
            theme: "other".into(),
            ..Settings::default()
        };
        assert!(save(root.path(), invalid).is_err());
        assert_eq!(get(root.path()).unwrap(), saved);
        let legacy: Settings =
            serde_json::from_str(r##"{"theme":"light","locale":"en","accent":"#409eff"}"##)
                .unwrap();
        assert_eq!(
            save(root.path(), legacy).unwrap().tray_style,
            saved.tray_style
        );
    }
}
