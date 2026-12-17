use super::*;
use models::LocalModel;
use serde_json::json;

type Models<'a> = BTreeMap<&'a Path, &'a LocalModel>;
type Keys<'a> = BTreeMap<String, &'a LocalModel>;

fn old_key(model: &RecordedModel) -> String {
    json!([model.repo_id, model.revision, model.path]).to_string()
}

fn key_map<'a>(snapshot: &Snapshot, models: &Models<'a>) -> Result<Keys<'a>> {
    let mut keys = BTreeMap::new();
    for (old_path, model) in models {
        let original = old_path.to_str().ok_or_else(invalid)?;
        let relative = old_path
            .strip_prefix(&snapshot.source_models_root)
            .map_err(|_| invalid())?;
        let digest = format!("{:x}", Sha256::digest(original.as_bytes()));
        keys.insert(
            json!([format!("local/{}", &digest[..20]), "local", relative]).to_string(),
            *model,
        );
        keys.insert(model.key(), *model);
    }
    for record in &snapshot.models {
        if let Some(model) = models.get(record.local_path.as_path())
            && let Some(prior) = keys.insert(old_key(record), *model)
            && prior.local_path != model.local_path
        {
            return Err(conflict(
                "Two copied files have the same original model identity",
            ));
        }
    }
    Ok(keys)
}

pub(super) fn preview_warnings(snapshot: &Snapshot, warnings: &mut BTreeSet<String>) {
    let legacy_key = snapshot
        .legacy_settings
        .as_ref()
        .and_then(|data| data["profile"]["apiKeyFile"].as_str());
    let current_key = snapshot
        .settings_v2
        .as_ref()
        .and_then(|data| data["service"]["apiKeyFile"].as_str());
    if legacy_key
        .or(current_key)
        .is_some_and(|path| !path.is_empty())
    {
        warnings.insert("Choose a new API key file after importing the service settings.".into());
    }
}

fn update_ref(reference: &mut Value, models: &Models<'_>, keys: &Keys<'_>) -> bool {
    let model = match reference["kind"].as_str() {
        Some("managed") => reference["fileKey"].as_str().and_then(|key| keys.get(key)),
        Some("external") => reference["path"]
            .as_str()
            .and_then(|path| models.get(Path::new(path))),
        _ => None,
    };
    if let Some(model) = model {
        let fingerprint = rebound_fingerprint(&reference["fingerprint"], model);
        *reference = json!({"kind":"managed", "fileKey":model.key(), "fingerprint":fingerprint});
        true
    } else {
        false
    }
}

fn rebound_fingerprint(expected: &Value, model: &LocalModel) -> Value {
    // A copied file that differs from the saved identity still requires the
    // existing model-replacement confirmation. Keep its previous key evidence.
    if !expected.is_null()
        && (expected["size"].as_u64() != Some(model.size)
            || expected["sha256"]
                .as_str()
                .is_some_and(|hash| Some(hash) != model.sha256.as_deref())
            || expected["mtimeMs"]
                .as_f64()
                .is_some_and(|mtime| Some(mtime) != model.mtime_ms))
    {
        return expected.clone();
    }
    profiles::fingerprint(model)
}

fn rewrite_profile(
    profile: &mut Value,
    model: Option<&LocalModel>,
    models: &Models<'_>,
    keys: &Keys<'_>,
    warnings: &mut BTreeSet<String>,
) -> Result<()> {
    if let Some(model) = model {
        profile["modelKey"] = json!(model.key());
        profile["fingerprint"] = rebound_fingerprint(&profile["fingerprint"], model);
    } else {
        warnings.insert("Some saved model files were absent. Their profiles were kept.".into());
    }
    for (section, mode, enabled, name, inactive) in [
        ("multimodal", "mode", "projector", "projector", "unset"),
        ("speculation", "mode", "draft", "file", "default"),
    ] {
        if profile[section][mode] == enabled
            && !update_ref(&mut profile[section][name], models, keys)
        {
            profile[section][mode] = json!(inactive);
            profile[section]
                .as_object_mut()
                .ok_or_else(invalid)?
                .remove(name);
            warnings.insert(
                "Select the projector or draft file again if it was outside the copied models."
                    .into(),
            );
        }
    }
    let template = &mut profile["chat"]["template"];
    if template["kind"] == "file" && !update_ref(&mut template["file"], models, keys) {
        *template = json!({"kind":"model"});
        warnings.insert(
            "Select the custom chat template again. Template files are not imported.".into(),
        );
    }
    rewrite_arguments(profile, models, warnings)
}

fn rewrite_arguments(
    profile: &mut Value,
    models: &Models<'_>,
    warnings: &mut BTreeSet<String>,
) -> Result<()> {
    const FILES: &[&str] = &[
        "--mmproj",
        "-mm",
        "--spec-draft-model",
        "--model-draft",
        "-md",
        "--chat-template-file",
    ];
    let source = profile["extraArgsText"].as_str().ok_or_else(invalid)?;
    let args = options::tokenize(source).map_err(|e| Error::new("invalidArguments", e))?;
    if !args
        .iter()
        .any(|arg| FILES.contains(&arg.value.split('=').next().unwrap_or_default()))
    {
        return Ok(());
    }
    let mut args = args.into_iter().peekable();
    let mut output = Vec::new();
    while let Some(arg) = args.next() {
        let (flag, inline) = arg
            .value
            .split_once('=')
            .map_or((arg.value.as_str(), None), |(flag, value)| {
                (flag, Some(value))
            });
        if !FILES.contains(&flag) {
            output.push(arg.raw.to_owned());
            continue;
        }
        let file = inline.map(str::to_owned).or_else(|| {
            if args
                .peek()
                .is_some_and(|next| next.quoted || !next.value.starts_with('-'))
            {
                args.next().map(|next| next.value)
            } else {
                None
            }
        });
        let Some(file) = file else {
            // Preserve the normal launch validator's missing-argument error.
            output.push(arg.raw.to_owned());
            continue;
        };
        if let Some(model) = models.get(Path::new(&file)) {
            output.push(flag.into());
            let path = model.local_path.to_str().ok_or_else(invalid)?;
            output.push(format!("'{}'", path.replace('\'', "'\"'\"'")));
        } else {
            warnings.insert(
                "Re-select files used by extra startup arguments outside the copied models.".into(),
            );
        }
    }
    profile["extraArgsText"] = json!(output.join(" "));
    Ok(())
}

pub(super) fn settings(
    snapshot: &Snapshot,
    records: &[(PathBuf, LocalModel)],
    warnings: &mut BTreeSet<String>,
) -> Result<profiles::Settings> {
    preview_warnings(snapshot, warnings);
    let models: Models<'_> = records
        .iter()
        .map(|(old, model)| (old.as_path(), model))
        .collect();
    let keys = key_map(snapshot, &models)?;
    let mut result = if let Some(data) = &snapshot.settings_v2 {
        let mut state = profiles::Settings::decode(data.clone())?;
        let mut updated = serde_json::Map::new();
        for key in &mut state.order {
            let mut profile = state.data["modelProfiles"][key.as_str()].clone();
            let model = keys.get(key).copied();
            rewrite_profile(&mut profile, model, &models, &keys, warnings)?;
            *key = profile["modelKey"].as_str().ok_or_else(invalid)?.into();
            if updated.insert(key.clone(), profile).is_some() {
                return Err(conflict(
                    "Two imported profiles now refer to the same model",
                ));
            }
        }
        if let Some(selected) = state.data["selectedModelKey"]
            .as_str()
            .and_then(|key| keys.get(key))
        {
            state.data["selectedModelKey"] = json!(selected.key());
        }
        state.data["modelProfiles"] = json!(updated);
        state
    } else {
        let legacy = snapshot.legacy_settings.as_ref().unwrap_or(&Value::Null);
        let models: Vec<_> = records.iter().map(|(_, model)| model.clone()).collect();
        let mut state = profiles::Settings::migrate(legacy, &models)?;
        if let Ok(selected) =
            serde_json::from_value::<RecordedModel>(legacy["selectedModel"].clone())
            && let Some(model) = keys
                .get(&old_key(&selected))
                .filter(|model| model.standalone)
        {
            state.data["selectedModelKey"] = json!(model.key());
        }
        state
    };
    let service = result.data["service"].as_object_mut().ok_or_else(invalid)?;
    service.remove("apiKeyFile");
    service.remove("modelsDirectory");
    result.data["profileOrder"] = json!(result.order);
    profiles::Settings::decode(result.data)
}

pub(super) fn selected_runtime(
    snapshot: &Snapshot,
    stage: &Path,
    root: &Path,
    available: &[runtime::Runtime],
    warnings: &mut BTreeSet<String>,
) -> Result<Option<PathBuf>> {
    let Some(selected) = &snapshot.selected_runtime else {
        return Ok(None);
    };
    let Some(item) = available.iter().find(|row| {
        row.release == selected.version
            && row
                .path
                .file_name()
                .is_some_and(|name| snapshot.source_runtimes_root.join(name) == selected.path)
    }) else {
        warnings
            .insert("The originally selected runtime was absent from the copied runtimes.".into());
        return Ok(None);
    };
    Ok(Some(root.join(
        item.bin.strip_prefix(stage).map_err(|_| invalid())?,
    )))
}
