pub use flyenv_platform::paths::data_dir;
mod desktop;
pub(crate) mod language;
#[cfg(target_os = "macos")]
pub(crate) mod legacy;
#[path = "settings/legacy/mapping.rs"]
mod mapping;
#[cfg(target_os = "macos")]
pub(crate) mod sources;
use flyenv_shared::preferences::{read, write};
use serde::{Deserialize, Serialize};
use std::path::Path;

mod proxy;

const FILE: &str = "settings.json";

#[derive(Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
struct ProxySettings {
    on: bool,
    fast_proxy: String,
    proxy: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ProxyPatch {
    on: Option<bool>,
    fast_proxy: Option<String>,
    proxy: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    locale: String,
    theme: String,
    accent: String,
    #[serde(default, rename = "trayStyle", skip_serializing_if = "Option::is_none")]
    tray_style: Option<TrayStyle>,
    #[serde(
        default,
        rename = "autoStartService",
        skip_serializing_if = "Option::is_none"
    )]
    auto_start_service: Option<bool>,
    #[serde(
        default,
        rename = "autoLaunch",
        skip_serializing_if = "Option::is_none"
    )]
    auto_launch: Option<bool>,
    #[serde(
        default,
        rename = "themeInherited",
        skip_serializing_if = "Option::is_none"
    )]
    theme_inherited: Option<bool>,
    #[serde(
        default,
        rename = "forceStart",
        skip_serializing_if = "Option::is_none"
    )]
    force_start: Option<bool>,
    #[serde(
        default,
        rename = "showAIRobot",
        skip_serializing_if = "Option::is_none"
    )]
    show_ai_robot: Option<bool>,
    #[serde(default, rename = "showTool", skip_serializing_if = "Option::is_none")]
    show_tool: Option<bool>,
    #[serde(default, rename = "autoCheck", skip_serializing_if = "Option::is_none")]
    auto_check: Option<bool>,
    #[serde(default, rename = "autoHide", skip_serializing_if = "Option::is_none")]
    auto_hide: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    proxy: Option<ProxySettings>,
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EditorPatch {
    theme: Option<EditorTheme>,
    font_size: Option<f64>,
    line_height: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Patch {
    locale: Option<String>,
    theme: Option<String>,
    accent: Option<String>,
    tray_style: Option<TrayStyle>,
    auto_start_service: Option<bool>,
    auto_launch: Option<bool>,
    system_locale: Option<String>,
    force_start: Option<bool>,
    #[serde(rename = "showAIRobot")]
    show_ai_robot: Option<bool>,
    show_tool: Option<bool>,
    auto_check: Option<bool>,
    auto_hide: Option<bool>,
    proxy: Option<ProxyPatch>,
    app_font: Option<String>,
    code_font: Option<String>,
    editor_config: Option<EditorPatch>,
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

impl crate::AppContext {
    pub(crate) fn settings_operation(
        &self,
        operation: &str,
        body: &str,
    ) -> flyenv_shared::Result<String> {
        use crate::routes::{encode, parse};
        use flyenv_shared::Error;
        let value = match operation {
            "languages" => {
                parse::<crate::licensing::Empty>(body)?;
                return encode(language::list(&self.root)?);
            }
            "language" => return encode(language::pack(&self.root, parse(body)?)?),
            // Prior clients could send any well-formed JSON to get.
            "get" => desktop(&self.root, serde_json::from_str(body).ok())
                .map_err(|e| Error::new("settings", e))?,
            "save" => save(&self.root, parse(body)?)?,
            "patch" => patch(&self.root, parse(body)?)?,
            _ => return Err(Error::new("settings", "Unknown settings request")),
        };
        value.publish_network(&self.admission.network)?;
        encode(value)
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            locale: "en".into(),
            theme: "system".into(),
            accent: "#409eff".into(),
            tray_style: None,
            auto_start_service: None,
            auto_launch: None,
            theme_inherited: None,
            force_start: None,
            show_ai_robot: None,
            show_tool: None,
            auto_check: None,
            auto_hide: None,
            proxy: None,
            app_font: None,
            code_font: None,
            editor_config: None,
        }
    }
}

impl Settings {
    pub(crate) fn publish_network(
        &self,
        profile: &flyenv_core::download::NetworkProfile,
    ) -> flyenv_shared::Result<()> {
        let pairs = self
            .proxy
            .as_ref()
            .filter(|proxy| proxy.on && !proxy.proxy.is_empty())
            .map(|proxy| proxy::assignments(&proxy.proxy))
            .transpose()?
            .unwrap_or_default();
        profile.set_proxy(pairs);
        Ok(())
    }

    pub(crate) fn is_chinese(&self) -> bool {
        self.locale == "zh-CN"
    }

    fn validate(&self) -> Result<(), String> {
        for name in [&self.app_font, &self.code_font].into_iter().flatten() {
            if name.chars().any(char::is_control) {
                return Err("Invalid font family".into());
            }
        }
        if !language::valid(&self.locale)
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

fn initial() -> Settings {
    // ConfigManager initializes a new profile with vs-dark. Existing files
    // without editorConfig keep the original renderer fallback (auto).
    Settings {
        editor_config: Some(EditorConfig {
            theme: EditorTheme::VsDark,
            font_size: 16.0,
            line_height: 2.0,
        }),
        ..Settings::default()
    }
}

#[cfg(target_os = "macos")]
pub fn get(root: &Path) -> Result<Settings, String> {
    if let Some(settings) = desktop::load(root, None).map_err(|e| e.message)? {
        return Ok(settings);
    }
    legacy::read_consistently(root, |snapshot| {
        let result = if let Some(snapshot) = snapshot {
            decode(snapshot.appearance.as_deref().map(str::as_bytes))
        } else {
            read_current(root)
        };
        result.map_err(|error| flyenv_shared::Error::new("settings", error))
    })
    .map_err(|error| error.message)
}

#[cfg(not(target_os = "macos"))]
pub fn get(root: &Path) -> Result<Settings, String> {
    if let Some(value) = desktop::load(root, None).map_err(|e| e.message)? {
        return Ok(value);
    }
    read_current(root)
}

pub(crate) fn read_current(root: &Path) -> Result<Settings, String> {
    match std::fs::read(root.join(FILE)) {
        Ok(bytes) => decode(Some(&bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(initial()),
        Err(error) => Err(error.to_string()),
    }
}

fn decode(bytes: Option<&[u8]>) -> Result<Settings, String> {
    let Some(bytes) = bytes else {
        return Ok(initial());
    };
    let value: Settings = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    value.validate()?;
    Ok(value)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReadOptions {
    system_locale: Option<String>,
}

pub(crate) fn desktop(root: &Path, options: Option<ReadOptions>) -> Result<Settings, String> {
    let locale = options.and_then(|options| options.system_locale);
    if let Some(value) = desktop::load(root, locale.as_deref()).map_err(|e| e.message)? {
        return Ok(value);
    }
    let mut value = get(root)?;
    if let Some(code) = locale
        && !root.join(FILE).exists()
    {
        value.locale = language::system_locale(&code);
        value.theme_inherited = Some(true);
    }
    Ok(value)
}

fn desktop_revision(root: &Path) -> flyenv_shared::Result<Option<String>> {
    if flyenv_core::user_config::supports(root) {
        return flyenv_core::user_config::revision(root);
    }
    Ok(None)
}

pub fn save(root: &Path, settings: Settings) -> flyenv_shared::Result<Settings> {
    super::visibility::locked(root, || {
        save_locked(root, settings, desktop_revision(root)?)
            .map_err(|error| flyenv_shared::Error::new("settings", error))
    })
}

pub(crate) fn patch(root: &Path, patch: Patch) -> flyenv_shared::Result<Settings> {
    super::visibility::locked(root, || {
        let mapped = |error| flyenv_shared::Error::new("settings", error);
        // Resolve first-launch defaults under the same lock as the write.
        // A delayed edit from another window must not replace a newer choice.
        let expected = desktop_revision(root)?;
        let mut current = desktop(
            root,
            Some(ReadOptions {
                system_locale: patch.system_locale,
            }),
        )
        .map_err(mapped)?;
        current.locale = patch.locale.unwrap_or(current.locale);
        if let Some(theme) = patch.theme {
            current.theme = theme;
            current.theme_inherited = None;
        }
        current.accent = patch.accent.unwrap_or(current.accent);
        current.tray_style = patch.tray_style.or(current.tray_style);
        current.auto_launch = patch.auto_launch.or(current.auto_launch);
        current.auto_start_service = patch.auto_start_service.or(current.auto_start_service);
        current.force_start = patch.force_start.or(current.force_start);
        current.show_ai_robot = patch.show_ai_robot.or(current.show_ai_robot);
        current.show_tool = patch.show_tool.or(current.show_tool);
        current.auto_check = patch.auto_check.or(current.auto_check);
        current.auto_hide = patch.auto_hide.or(current.auto_hide);
        if let Some(change) = patch.proxy {
            let proxy = current.proxy.get_or_insert_with(ProxySettings::default);
            proxy.on = change.on.unwrap_or(proxy.on);
            if let Some(fast) = change.fast_proxy {
                proxy.fast_proxy = fast;
            }
            if let Some(command) = change.proxy {
                proxy.proxy = command;
            }
        }
        current.app_font = patch.app_font.or(current.app_font);
        current.code_font = patch.code_font.or(current.code_font);
        if let Some(editor) = patch.editor_config {
            let current = current.editor_config.get_or_insert(EditorConfig {
                theme: EditorTheme::Auto,
                font_size: 16.0,
                line_height: 2.0,
            });
            if let Some(theme) = editor.theme {
                current.theme = theme;
            }
            current.font_size = editor.font_size.unwrap_or(current.font_size);
            current.line_height = editor.line_height.unwrap_or(current.line_height);
        }
        save_locked(root, current, expected).map_err(mapped)
    })
}
fn save_locked(
    root: &Path,
    mut settings: Settings,
    expected: Option<String>,
) -> Result<Settings, String> {
    settings.validate()?;
    super::visibility::before_appearance_save(root).map_err(|e| e.message)?;
    // An older client may omit fields that have already been committed.
    // Read the actual file here so a first legacy save keeps its original shape.
    let original = flyenv_core::user_config::supports(root);
    let current: Settings = if original {
        get(root)?
    } else {
        read(root, FILE)?
    };
    settings.tray_style = settings.tray_style.or(current.tray_style);
    settings.auto_launch = settings.auto_launch.or(current.auto_launch);
    settings.auto_start_service = settings.auto_start_service.or(current.auto_start_service);
    settings.force_start = settings.force_start.or(current.force_start);
    settings.show_ai_robot = settings.show_ai_robot.or(current.show_ai_robot);
    settings.show_tool = settings.show_tool.or(current.show_tool);
    settings.auto_check = settings.auto_check.or(current.auto_check);
    settings.auto_hide = settings.auto_hide.or(current.auto_hide);
    settings.proxy = settings.proxy.or(current.proxy);
    settings.app_font = settings.app_font.or(current.app_font);
    settings.code_font = settings.code_font.or(current.code_font);
    settings.editor_config = settings.editor_config.or(current.editor_config);
    settings.validate()?;
    if original {
        desktop::save(root, &settings, expected.as_deref()).map_err(|e| e.message)?;
        return Ok(settings);
    }
    write(root, FILE, settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_defaults_are_read_only_and_never_override_an_explicit_choice() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let read_options = || {
            Some(ReadOptions {
                system_locale: Some("zh-Hant".into()),
            })
        };
        let first = desktop(root, read_options()).unwrap();
        assert_eq!(first.locale, "zh-CN");
        assert_eq!(first.theme_inherited, Some(true));
        assert_eq!(desktop(root, None).unwrap(), initial());
        assert!(!root.join(FILE).exists());
        let edit = |json| patch(root, serde_json::from_str(json).unwrap()).unwrap();
        let stored = edit(r#"{"systemLocale":"zh-CN","showTool":false}"#);
        assert_eq!(stored.locale, "zh-CN");
        assert_eq!(stored.theme_inherited, Some(true));
        edit(r#"{"locale":"fr","theme":"system"}"#);
        let other = edit(r#"{"systemLocale":"zh-CN","forceStart":true}"#);
        assert_eq!(other.locale, "fr");
        assert_eq!(other.theme_inherited, None);
        assert_eq!(other.show_tool, Some(false));
        assert_eq!(other.force_start, Some(true));
        assert_eq!(desktop(root, read_options()).unwrap(), other);
    }

    #[test]
    fn service_autostart_is_opt_in_and_survives_older_settings_clients() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        assert_eq!(get(root).unwrap().auto_start_service, None);
        for value in [true, false] {
            let patch_value = serde_json::json!({"autoStartService": value, "autoLaunch": !value});
            patch(root, serde_json::from_value(patch_value).unwrap()).unwrap();
            let legacy = Settings::default();
            assert_eq!(save(root, legacy).unwrap().auto_start_service, Some(value));
            patch(root, serde_json::from_str(r#"{"theme":"dark"}"#).unwrap()).unwrap();
            assert_eq!(get(root).unwrap().auto_start_service, Some(value));
            assert_eq!(get(root).unwrap().auto_launch, Some(!value));
        }
        assert!(serde_json::from_str::<Patch>(r#"{"autoStartService":"yes"}"#).is_err());
    }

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
