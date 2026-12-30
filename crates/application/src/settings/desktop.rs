//! ConfigManager.ts shares user.json with the Electron desktop. Apply only
//! known keys, including nested edits, leaving tool and provider data intact.
use super::{Settings, language, mapping};
use flyenv_core::user_config;
use flyenv_shared::{Error, Result};
use serde_json::Value;
use std::path::Path;

const FLAGS: &[&str] = &[
    "autoStartService",
    "autoLaunch",
    "forceStart",
    "showAIRobot",
    "showTool",
    "autoCheck",
    "autoHide",
];

fn decode(data: &Value) -> Result<Settings> {
    let Some(setup) = data.get("setup") else {
        return Ok(Settings::default());
    };
    let mut settings = Settings::default();
    mapping::appearance(data, &mut settings)?;
    if let Some(locale) = setup.get("lang").and_then(Value::as_str)
        && language::valid(locale)
        && !matches!(locale, "zh" | "zh-tw" | "zh-hk" | "zh-hant")
    {
        settings.locale = locale.into();
    }
    if let Some(accent) = setup["accent"].as_str()
        && accent
            .strip_prefix('#')
            .is_some_and(|v| v.len() == 6 && v.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        settings.accent = accent.into();
    }
    settings.auto_start_service = setup["autoStartService"].as_bool();
    settings.auto_launch = setup["autoLaunch"].as_bool();
    settings.force_start = setup["forceStart"].as_bool();
    settings.show_ai_robot = setup["showAIRobot"].as_bool();
    settings.show_tool = setup["showTool"].as_bool();
    settings.auto_check = setup["autoCheck"].as_bool();
    settings.auto_hide = setup["autoHide"].as_bool();
    settings.proxy = serde_json::from_value(setup["proxy"].clone()).ok();
    if setup["theme"].as_str().is_none_or(str::is_empty) {
        settings.theme_inherited = Some(true);
    }
    Ok(settings)
}

pub(super) fn load(root: &Path, locale: Option<&str>) -> Result<Option<Settings>> {
    let Some(data) = user_config::read(root)? else {
        return Ok(None);
    };
    let mut value = decode(&data)?;
    if let Some(code) = locale
        && data["setup"]["lang"].as_str().is_none_or(str::is_empty)
    {
        value.locale = language::system_locale(code);
    }
    Ok(Some(value))
}

pub(super) fn apply(data: &mut Value, settings: &Settings) -> Result<()> {
    let before = serde_json::to_value(decode(data)?).map_err(|e| Error::new("settings", e))?;
    let after = serde_json::to_value(settings).map_err(|e| Error::new("settings", e))?;
    for key in [
        "locale",
        "theme",
        "accent",
        "trayStyle",
        "appFont",
        "codeFont",
        "editorConfig",
        "proxy",
    ]
    .into_iter()
    .chain(FLAGS.iter().copied())
    {
        let Some(value) = after.get(key) else {
            continue;
        };
        if before.get(key) == Some(value) {
            continue;
        }
        let field = match key {
            "locale" => "lang",
            "trayStyle" => "trayMenuBarStyle",
            _ => key,
        };
        if let Some(map) = value.as_object() {
            for (part, v) in map {
                if before[key].get(part) != Some(v) {
                    user_config::set(data, &["setup", field, part], v.clone())?;
                }
            }
        } else {
            let saved = if key == "locale" && value == "zh-CN" {
                Value::String("zh".into())
            } else {
                value.clone()
            };
            user_config::set(data, &["setup", field], saved)?;
        }
    }
    Ok(())
}

pub(super) fn save(root: &Path, settings: &Settings, expected: Option<&str>) -> Result<()> {
    user_config::with_revision(root, |data, revision| {
        if revision != expected {
            return Err(Error::new(
                "conflict",
                "FlyEnv settings changed. Reload before saving.",
            ));
        }
        apply(data, settings)
    })
}
