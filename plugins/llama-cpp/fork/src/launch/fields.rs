//! Field metadata mirrors the fixed plugin's shared/launchOptions.ts.
use super::{Prepared, invalid, string};
use crate::options::{Capabilities, ParsedOption};
use flyenv_shared::{Error, Result};
use serde::Deserialize;
use serde_json::Value;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Field {
    path: String,
    flag: String,
    negative: Option<String>,
    kind: String,
    group: String,
    min: Option<f64>,
    max: Option<f64>,
    #[serde(default)]
    integer: bool,
}

static FIELDS: LazyLock<std::result::Result<Vec<Field>, serde_json::Error>> =
    LazyLock::new(|| serde_json::from_str(include_str!("fields.json")));

fn value<'a>(profile: &'a Value, path: &str, backend: &str) -> &'a Value {
    let profile = if path.starts_with("backend.") {
        &profile["backendOverrides"][backend]
    } else {
        profile
    };
    path.trim_start_matches("backend.")
        .split('.')
        .fold(profile, |base, key| &base[key])
}

fn bigger(a: &Value, b: &Value) -> bool {
    a.as_f64().zip(b.as_f64()).is_some_and(|(a, b)| a > b)
}

fn validate_relationships(profile: &Value) -> Result<()> {
    let base = &profile["base"];
    let multimodal = &profile["multimodal"];
    let chat = &profile["chat"];
    if base["contextSize"]
        .as_f64()
        .is_some_and(|v| v != 0.0 && v < 128.0)
    {
        return Err(invalid("Context size must be zero or at least 128"));
    }
    if bigger(&base["ubatchSize"], &base["batchSize"]) {
        return Err(invalid("Micro-batch cannot exceed batch size"));
    }
    if bigger(&multimodal["imageMinTokens"], &multimodal["imageMaxTokens"]) {
        return Err(invalid("Image minimum cannot exceed maximum"));
    }
    if profile["sampling"]["repeatPenalty"].as_f64() == Some(0.0) {
        return Err(invalid("Repeat penalty must be greater than zero"));
    }
    if chat["jinja"] == false && chat["template"]["kind"] == "file" {
        return Err(invalid("A custom template file requires Jinja"));
    }
    if let Some(kwargs) = chat.get("templateKwargs")
        && !kwargs.is_object()
    {
        return Err(invalid("Template parameters must be a JSON object"));
    }
    if chat["template"]["kind"] == "builtin"
        && matches!(chat["template"]["name"].as_str(), Some("qwen3" | "qwen3.5"))
        && let Some(mode) = chat["reasoning"]
            .as_str()
            .filter(|v| matches!(*v, "on" | "off"))
        && chat["templateKwargs"]["enable_thinking"]
            .as_bool()
            .is_some_and(|on| on != (mode == "on"))
    {
        return Err(invalid("Thinking mode conflicts with template parameters"));
    }
    let speculation = &profile["speculation"];
    for (field, min, max) in [
        ("maxTokens", 0, i64::MAX),
        ("minTokens", 0, i64::MAX),
        ("threads", 1, 512),
        ("size", 1, i64::MAX),
    ] {
        if let Some(value) = speculation.get(field)
            && !value.as_i64().is_some_and(|v| (min..=max).contains(&v))
        {
            return Err(invalid(format!("Invalid speculation setting {field}")));
        }
    }
    if bigger(&speculation["minTokens"], &speculation["maxTokens"]) {
        return Err(invalid("Draft minimum exceeds maximum"));
    }
    Ok(())
}

pub(super) fn device_list(input: &str) -> Result<String> {
    let mut result = Vec::new();
    for device in input.split(',').map(str::trim) {
        let bytes = device.as_bytes();
        if (1..=3).contains(&bytes.len()) && bytes.iter().all(u8::is_ascii_digit) {
            result.push(format!("MTL{device}"));
        } else if (1..=32).contains(&bytes.len())
            && bytes[0].is_ascii_alphabetic()
            && bytes
                .iter()
                .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(b))
        {
            result.push(device.into());
        } else {
            return Err(invalid("Invalid GPU device name"));
        }
    }
    Ok(result.join(","))
}

fn check_shape(field: &Field, value: &Value) -> Result<()> {
    if field.kind == "number" || field.kind == "layers" && value.is_number() {
        let Some(number) = value.as_f64() else {
            return Err(invalid(format!("Invalid {}", field.path)));
        };
        if !number.is_finite()
            || field.integer && number.fract() != 0.0
            || field.min.is_some_and(|min| min > number)
            || field.max.is_some_and(|max| max < number)
        {
            return Err(invalid(format!("Invalid {}", field.path)));
        }
    }
    if field.kind == "ratios" {
        let ratios = value
            .as_array()
            .ok_or_else(|| invalid("Invalid GPU proportions"))?;
        if ratios.iter().any(|x| !x.as_f64().is_some_and(|v| v >= 0.0))
            || !ratios.iter().any(|x| x.as_f64().is_some_and(|v| v > 0.0))
        {
            return Err(invalid(
                "GPU proportions must be non-negative with a positive total",
            ));
        }
    }
    Ok(())
}

pub(super) fn apply(
    plan: &mut Prepared,
    profile: &Value,
    caps: &Capabilities,
    projector: bool,
    form: &mut Vec<ParsedOption>,
) -> Result<()> {
    validate_relationships(profile)?;
    let fields = FIELDS
        .as_ref()
        .map_err(|error| Error::new("internal", error))?;
    let backend = plan.runtime.backend.as_str();
    // Validate persisted sibling backend values even though only Metal is launchable here.
    for backend in ["cpu", "cuda", "vulkan", "metal"] {
        for field in fields {
            let value = value(profile, &field.path, backend);
            if !value.is_null() && value != "" {
                check_shape(field, value)?;
            }
        }
    }
    for field in fields {
        let value = value(profile, &field.path, backend);
        if value.is_null() || value == "" || field.group == "multimodal" && !projector {
            continue;
        }
        let add = |form: &mut Vec<_>, flag: &str, value: Option<String>| -> Result<()> {
            form.push(caps.form_argument(flag, value).map_err(invalid)?);
            Ok(())
        };
        let flag = field.flag.as_str();
        if field.kind == "boolean" {
            let selected = value.as_bool().ok_or_else(|| invalid(&field.path))?;
            let flag = if selected {
                flag
            } else {
                field
                    .negative
                    .as_deref()
                    .ok_or_else(|| invalid(&field.path))?
            };
            add(form, flag, None)?;
            continue;
        }
        if field.path == "base.contextSize"
            && value.as_f64() == Some(0.0)
            && !caps.describes(flag, "0")
        {
            return Err(invalid("This runtime cannot verify context size 0"));
        }
        if field.kind == "layers"
            && let Some(layers) = value.as_str()
            && (!matches!(layers, "auto" | "all") || !caps.describes(flag, layers))
        {
            return Err(invalid("Unsupported GPU layer mode"));
        }
        if flag == "--flash-attn" && caps.contains(flag) && !caps.takes_value(flag) {
            if value != "on" {
                return Err(invalid(
                    "This runtime cannot represent the requested Flash Attention mode",
                ));
            }
            add(form, flag, None)?;
        } else if flag == "--load-mode" && !caps.contains(flag) {
            match value.as_str() {
                Some("mmap") => add(form, "--mmap", None)?,
                Some("mlock") => add(form, "--mlock", None)?,
                Some("mmap+mlock") => {
                    add(form, "--mmap", None)?;
                    add(form, "--mlock", None)?;
                }
                _ => return Err(invalid("Unsupported model load mode")),
            }
        } else if field.kind == "ratios" {
            let ratios = value
                .as_array()
                .ok_or_else(|| invalid("Invalid GPU proportions"))?;
            let devices = self::value(profile, "backend.gpuDevice", backend);
            if let Some(devices) = devices.as_str().filter(|s| !s.is_empty())
                && devices.split(',').count() != ratios.len()
            {
                return Err(invalid("GPU ratio count must match selected devices"));
            }
            add(
                form,
                flag,
                Some(
                    ratios
                        .iter()
                        .map(Value::to_string)
                        .collect::<Vec<_>>()
                        .join(","),
                ),
            )?;
        } else {
            let mut text = string(value)?;
            if flag == "--device" {
                text = device_list(&text)?;
            }
            add(form, flag, Some(text))?;
        }
    }
    Ok(())
}
