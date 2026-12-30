//! Map the app-level settings from FlyEnv c39c72d that have native consumers.
use crate::settings::{EditorConfig, EditorTheme, Settings, TrayStyle};
use flyenv_shared::{Error, Result};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, PartialOrd, Ord, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Warning {
    UnsupportedLanguage,
    InvalidPreference,
    UnsupportedModules,
    #[cfg(target_os = "macos")]
    ExistingVisibility,
}

#[derive(Serialize)]
pub(super) struct Change {
    pub(super) field: &'static str,
    pub(super) from: String,
    pub(super) to: String,
}

#[derive(Default)]
pub(super) struct Changes {
    pub appearance: Vec<Change>,
    pub visibility: BTreeMap<String, bool>,
    pub onboarding: u32,
    pub warnings: BTreeSet<Warning>,
}

fn display<T: Serialize>(value: &T) -> Option<String> {
    Some(match serde_json::to_value(value).ok()? {
        Value::String(text) => text,
        Value::Null => String::new(),
        other => other.to_string(),
    })
}

impl Changes {
    fn field<T: PartialEq + Serialize>(
        &mut self,
        field: &'static str,
        target: &mut T,
        value: Option<&Value>,
        parse: impl FnOnce(&Value) -> Option<T>,
        warning: Warning,
    ) {
        let Some(value) = value else { return };
        let Some(value) = parse(value) else {
            self.warnings.insert(warning);
            return;
        };
        if value != *target {
            let (Some(from), Some(to)) = (display(target), display(&value)) else {
                self.warnings.insert(warning);
                return;
            };
            self.appearance.push(Change { field, from, to });
            *target = value;
        }
    }

    fn structured<T: DeserializeOwned + PartialEq + Serialize>(
        &mut self,
        field: &'static str,
        target: &mut T,
        value: Option<&Value>,
    ) {
        self.field(field, target, value, decoded, Warning::InvalidPreference);
    }
}

fn decoded<T: DeserializeOwned>(value: &Value) -> Option<T> {
    serde_json::from_value(value.clone()).ok()
}

fn locale(value: &Value) -> Option<String> {
    // src/lang/catalog.ts distinguishes known traditional aliases before
    // falling back to the locale's base component.
    let value = value
        .as_str()?
        .trim()
        .to_ascii_lowercase()
        .replace('_', "-");
    if matches!(value.as_str(), "zhhant" | "zh-hant" | "zh-tw" | "zh-hk")
        || value.starts_with("zh-hant-")
    {
        return None;
    }
    match value.split('-').next()? {
        "zh" => Some("zh-CN".into()),
        "en" => Some("en".into()),
        _ => None,
    }
}

fn font(value: &Value) -> Option<Option<String>> {
    let family = value.as_str()?;
    (!family.chars().any(char::is_control)).then(|| Some(family.into()))
}

fn number(value: &Value) -> Option<f64> {
    value.as_f64().filter(|n| n.is_finite() && *n >= 0.0)
}

#[cfg(target_os = "macos")]
pub(super) fn apply(raw: &str, modules: &BTreeSet<&str>, target: &mut Settings) -> Result<Changes> {
    let data: Value = serde_json::from_str(raw)
        .map_err(|_| Error::new("legacyPreferences", "The selected file is not valid JSON"))?;
    apply_value(&data, modules, target)
}

pub(crate) fn appearance(data: &Value, target: &mut Settings) -> Result<()> {
    apply_value(data, &BTreeSet::new(), target).map(|_| ())
}

fn apply_value(data: &Value, modules: &BTreeSet<&str>, target: &mut Settings) -> Result<Changes> {
    let setup = data
        .get("setup")
        .and_then(Value::as_object)
        .ok_or_else(|| {
            Error::new(
                "legacyPreferences",
                "The selected file has no FlyEnv preferences",
            )
        })?;
    let mut changes = Changes::default();
    changes.field(
        "locale",
        &mut target.locale,
        setup.get("lang"),
        locale,
        Warning::UnsupportedLanguage,
    );
    changes.field(
        "theme",
        &mut target.theme,
        setup.get("theme"),
        |value| {
            value
                .as_str()
                .filter(|text| matches!(*text, "light" | "dark" | "system"))
                .map(str::to_owned)
        },
        Warning::InvalidPreference,
    );
    changes.field(
        "trayStyle",
        &mut target.tray_style,
        setup.get("trayMenuBarStyle"),
        |value| decoded::<TrayStyle>(value).map(Some),
        Warning::InvalidPreference,
    );
    changes.field(
        "appFont",
        &mut target.app_font,
        setup.get("appFont"),
        font,
        Warning::InvalidPreference,
    );
    changes.field(
        "codeFont",
        &mut target.code_font,
        setup.get("codeFont"),
        font,
        Warning::InvalidPreference,
    );
    if let Some(editor) = setup.get("editorConfig") {
        if let Some(editor) = editor.as_object() {
            let before = changes.appearance.len();
            let existed = target.editor_config.is_some();
            let mut config = target.editor_config.take().unwrap_or(EditorConfig {
                theme: EditorTheme::Auto,
                font_size: 16.0,
                line_height: 2.0,
            });
            changes.structured("editorTheme", &mut config.theme, editor.get("theme"));
            changes.field(
                "editorFontSize",
                &mut config.font_size,
                editor.get("fontSize"),
                number,
                Warning::InvalidPreference,
            );
            changes.field(
                "editorLineHeight",
                &mut config.line_height,
                editor.get("lineHeight"),
                number,
                Warning::InvalidPreference,
            );
            if existed || changes.appearance.len() != before {
                target.editor_config = Some(config);
            }
        } else {
            changes.warnings.insert(Warning::InvalidPreference);
        }
    }
    changes.onboarding = match data.get("moduleOnboardingVersion") {
        // Real FlyEnv profiles have both sections even with default values.
        None => u32::from(
            setup.get("redis").is_some_and(Value::is_object)
                && setup
                    .get("common")
                    .and_then(|common| common.get("showItem"))
                    .is_some_and(Value::is_object),
        ),
        Some(value) => match value.as_u64() {
            Some(value) => u32::from(value > 0),
            None => {
                changes.warnings.insert(Warning::InvalidPreference);
                0
            }
        },
    };
    if let Some(entries) = setup.get("common").and_then(|value| value.get("showItem")) {
        if let Some(entries) = entries.as_object() {
            for (module, value) in entries {
                if !modules.contains(module.as_str()) {
                    changes.warnings.insert(Warning::UnsupportedModules);
                } else if let Some(visible) = value.as_bool() {
                    changes.visibility.insert(module.clone(), visible);
                } else {
                    changes.warnings.insert(Warning::InvalidPreference);
                }
            }
        } else {
            changes.warnings.insert(Warning::InvalidPreference);
        }
    }
    target
        .validate()
        .map_err(|error| Error::new("settings", error))?;
    Ok(changes)
}
