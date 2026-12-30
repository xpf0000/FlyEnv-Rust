//! Activated only when the application has authorized the official plugin.
//! The desktop has already decoded localForage. Keep the old model bytes
//! in place and rebuild identities through this plugin's own GGUF scanner.
use super::*;
use flyenv_core::{files, user_config};
use flyenv_platform::paths::ServerPaths;
use models::LocalModel;
use serde_json::json;
use std::io::Write;

const FILE: &str = "flyenv-llama-cpp-settings-v2.json";
const CATALOGUE: &str = "models.json";

fn publish(owner: &Path, name: &str, bytes: &[u8], check: impl Fn() -> Result<()>) -> Result<()> {
    if bytes.len() as u64 > LIMIT {
        return Err(invalid());
    }
    files::create_private_file(owner, name, check, |out| {
        out.write_all(bytes)?;
        out.sync_all()?;
        Ok(())
    })
}

fn matching_files(snapshot: &Snapshot, data: &Value) -> Result<Option<Vec<(PathBuf, LocalModel)>>> {
    if snapshot.models.is_empty() {
        return Ok(Some(Vec::new()));
    }
    let root = &snapshot.source_models_root;
    if snapshot.models.len() > 5000 || !root.is_dir() || root.canonicalize()? != *root {
        return Ok(None);
    }
    let mut scanned: BTreeMap<_, _> = models::scan(root)?
        .models
        .into_iter()
        .map(|m| (m.local_path.clone(), m))
        .collect();
    let mut records = Vec::with_capacity(snapshot.models.len());
    let mut keys = BTreeSet::new();
    for (index, old) in snapshot.models.iter().enumerate() {
        let Some(mut current) = scanned.remove(&old.local_path) else {
            return Ok(None);
        };
        let saved = &data["models"][index];
        if current.repo_id != old.repo_id
            || current.revision != old.revision
            || current.path != old.path
            || !keys.insert(current.key())
            || saved["managedRoot"]
                .as_str()
                .is_some_and(|p| !p.is_empty() && Path::new(p) != root)
            || saved["size"].as_u64().is_some_and(|n| n != current.size)
            || saved["sha256"]
                .as_str()
                .is_some_and(|sha| !sha.is_empty() && Some(sha) != current.sha256.as_deref())
            || saved["mtimeMs"]
                .as_f64()
                .is_some_and(|ms| Some(ms) != current.mtime_ms)
            || models::inspect_managed(&current).is_err()
        {
            return Ok(None);
        }
        if saved["standalone"] == false {
            current.standalone = false;
        }
        records.push((old.local_path.clone(), current));
    }
    Ok(Some(records))
}

pub(crate) fn adopt(owner: &Path) -> Result<()> {
    if owner.join(FILE).is_symlink()
        || owner.join(FILE).try_exists()?
        || owner.join("legacy-import.pending.json").try_exists()?
    {
        return Ok(());
    }
    let Some(mut data) = user_config::desktop_record_for(
        owner,
        "flyenv-llama-cpp-desktop",
        &[
            "flyenv-llama-cpp-settings",
            "flyenv-llama-cpp-settings-v2",
            "flyenv-llama-cpp-models",
        ],
    )?
    else {
        return Ok(());
    };
    let Some(paths) = ServerPaths::for_profile(owner.parent().ok_or_else(invalid)?)? else {
        return Ok(());
    };
    let root = paths.server.join("llama-cpp/models");
    let v2 = data
        .get_mut("settingsV2")
        .filter(|value| !value.is_null())
        .map(Value::take);
    if let Some(v2) = &v2 {
        profiles::Settings::decode(v2.clone())?;
        if v2["service"]["modelsDirectory"]
            .as_str()
            .is_some_and(|v| !v.is_empty() && Path::new(v) != root)
        {
            return Ok(());
        }
    }
    let snapshot = Snapshot {
        format: "flyenv-llama-cpp".into(),
        version: 1,
        source_models_root: root.clone(),
        source_runtimes_root: PathBuf::new(),
        legacy_settings: if v2.is_none() {
            data.get_mut("legacySettings").map(Value::take)
        } else {
            None
        },
        settings_v2: v2,
        models: serde_json::from_value(data.get("models").cloned().unwrap_or_else(|| json!([])))
            .map_err(|_| invalid())?,
        selected_runtime: None,
    };
    // A partial target can prevent a later, explicit recovery of the rest.
    // Keep the staged records intact until the entire model set matches.
    let Some(records) = matching_files(&snapshot, &data)? else {
        return Ok(());
    };
    let mut warnings = BTreeSet::new();
    let mut settings = rebind::settings(&snapshot, &records, &mut warnings)?;
    let keys: BTreeSet<_> = records.iter().map(|(_, m)| m.key()).collect();
    if settings.order.iter().any(|key| !keys.contains(key)) {
        return Ok(());
    }
    let service = settings.data["service"]
        .as_object_mut()
        .ok_or_else(invalid)?;
    service.retain(|k, _| matches!(k.as_str(), "host" | "port" | "revision"));
    if !records.is_empty() {
        service.insert("modelsDirectory".into(), json!(root));
    }
    settings.data["profileOrder"] = json!(settings.order);
    let config = serde_json::to_vec(&settings.data).map_err(|_| invalid())?;
    let models = serde_json::to_vec(&records.iter().map(|(_, m)| m).collect::<Vec<_>>())
        .map_err(|_| invalid())?;
    let check = || {
        for (_, m) in &records {
            models::inspect_managed(m)?;
        }
        Ok(())
    };
    let catalog = owner.join(CATALOGUE);
    if catalog.is_symlink() || catalog.try_exists()? {
        files::checked_private_file(&catalog, owner)?;
        // Only a byte-identical, interrupted publication can be resumed.
        if catalog.metadata()?.len() != models.len() as u64 || fs::read(&catalog)? != models {
            return Ok(());
        }
    } else if !records.is_empty() {
        publish(owner, CATALOGUE, &models, check)?;
    }
    publish(owner, FILE, &config, check)
}
