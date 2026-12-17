use crate::options::argument_values;
use flyenv_shared::{Error, Result};
use serde_json::Value;
use std::path::Path;

fn same_path(value: &str, path: &Path) -> bool {
    let value = Path::new(value);
    value == path || value.is_absolute() && value.canonicalize().is_ok_and(|p| p == path)
}

fn configured(profile: &Value, key: &str, path: &Path) -> bool {
    let modes = [
        ("multimodal", "mode", "projector", "projector"),
        ("speculation", "mode", "draft", "file"),
    ];
    let template = &profile["chat"]["template"];
    let refs = modes
        .into_iter()
        .filter_map(|(section, field, mode, reference)| {
            (profile[section][field] == mode).then(|| &profile[section][reference])
        })
        .chain((template["kind"] == "file").then_some(&template["file"]));
    refs.into_iter()
        .any(|reference| match reference["kind"].as_str() {
            Some("managed") => reference["fileKey"] == key,
            Some("external") => reference["path"]
                .as_str()
                .is_some_and(|p| same_path(p, path)),
            _ => false,
        })
}

fn extra(profile: &Value, path: &Path) -> Result<bool> {
    let text = profile["extraArgsText"].as_str().unwrap_or_default();
    let flags = [
        "--mmproj",
        "-mm",
        "--spec-draft-model",
        "--model-draft",
        "-md",
        "--chat-template-file",
    ];
    let args = argument_values(text).map_err(|_| {
        Error::new(
            "invalidArguments",
            "Cannot verify model references while saved arguments are invalid",
        )
    })?;
    Ok(args.iter().enumerate().any(|(i, argument)| {
        let (flag, value) = argument.split_once('=').map_or_else(
            || (argument.as_str(), args.get(i + 1).map(String::as_str)),
            |(flag, value)| (flag, Some(value)),
        );
        flags.contains(&flag) && value.is_some_and(|value| same_path(value, path))
    }))
}

pub(super) fn collect(profiles: &Value, key: &str, path: &Path) -> Result<Vec<String>> {
    let profiles = profiles.as_object().ok_or_else(super::invalid)?;
    let canonical = path.canonicalize().unwrap_or_else(|_| path.to_owned());
    let mut references = Vec::new();
    for (profile_key, profile) in profiles {
        if configured(profile, key, &canonical) || extra(profile, &canonical)? {
            references.push(profile_key.clone());
        }
    }
    Ok(references)
}
