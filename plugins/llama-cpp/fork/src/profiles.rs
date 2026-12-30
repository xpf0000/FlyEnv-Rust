//! V2 settings, adapted from plugins/llamacpp/render/profiles.ts at c39c72d.
//! The module owns this repository for as long as it holds its data directory lease.
mod references;
mod secrets;

use crate::{models::LocalModel, options::argument_values};
use flyenv_shared::{Error, Result, lock, preferences};
pub(crate) use secrets::{read_key, validate_endpoint};
use serde_json::{Map, Value, json};
use std::{
    fs::{DirBuilder, OpenOptions},
    io::{ErrorKind, Read},
    net::IpAddr,
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::Mutex,
};

const FILE: &str = "flyenv-llama-cpp-settings-v2.json";
const LIMIT: usize = 16 * 1024 * 1024;

#[derive(Clone)]
pub(crate) struct Settings {
    pub(crate) data: Value,
    pub(crate) order: Vec<String>,
}

pub(crate) struct Profiles {
    root: PathBuf,
    current: Mutex<Option<Settings>>,
}

fn invalid() -> Error {
    Error::new(
        "invalidSettings",
        "Invalid llama.cpp V2 settings; original data retained",
    )
}

fn stale(scope: &str) -> Error {
    Error::new(
        "staleSettings",
        format!("Stale {scope} draft; reload before saving"),
    )
}

fn increment(n: &Value) -> Result<u64> {
    n.as_u64()
        .and_then(|n| n.checked_add(1))
        .filter(|n| *n <= (1 << 53) - 1)
        .ok_or_else(invalid)
}

fn service_shape(service: &Value) -> Result<()> {
    let host = service["host"].as_str().ok_or_else(invalid)?;
    if (host != "localhost" && host.parse::<IpAddr>().is_err())
        || !service["port"]
            .as_u64()
            .is_some_and(|n| (1..=65535).contains(&n))
    {
        return Err(Error::new(
            "invalidService",
            "Expected localhost or an IP address and a port from 1 to 65535",
        ));
    }
    for name in ["apiKeyFile", "modelsDirectory"] {
        if let Some(value) = service.get(name).filter(|value| !value.is_null()) {
            let path = value.as_str().ok_or_else(invalid)?;
            if !path.is_empty() && (!Path::new(path).is_absolute() || path.contains('\0')) {
                return Err(Error::new("outsideRoot", "Expected an absolute path"));
            }
        }
    }
    Ok(())
}

fn model_shape(key: &str, profile: &Value) -> Result<()> {
    let parts: Vec<String> = serde_json::from_str(key).map_err(|_| invalid())?;
    if parts.len() != 3
        || parts
            .iter()
            .any(|part| part.is_empty() || part.contains('\0'))
        || profile["modelKey"] != key
        || [
            "base",
            "multimodal",
            "performance",
            "chat",
            "speculation",
            "sampling",
            "backendOverrides",
        ]
        .iter()
        .any(|section| !profile[section].is_object())
        || !matches!(
            profile["multimodal"]["mode"].as_str(),
            Some("unset" | "text" | "projector")
        )
        || !matches!(
            profile["chat"]["template"]["kind"].as_str(),
            Some("model" | "builtin" | "file")
        )
        || !matches!(
            profile["speculation"]["mode"].as_str(),
            Some("default" | "none" | "draft" | "mtp" | "ngram")
        )
        || !profile["extraArgsText"].is_string()
    {
        return Err(invalid());
    }
    Ok(())
}

pub(crate) fn fingerprint(file: &LocalModel) -> Value {
    let mut result = json!({ "size": file.size });
    if let Some(hash) = &file.sha256 {
        result["sha256"] = json!(hash);
    }
    if let Some(revision) = &file.resolved_revision {
        result["resolvedRevision"] = json!(revision);
    }
    if let Some(mtime) = file.mtime_ms {
        result["mtimeMs"] = json!(mtime);
    }
    result
}

fn default_profile(file: &LocalModel, base: &Value, revision: u64) -> Value {
    json!({
        "modelKey": file.key(),
        "fingerprint": fingerprint(file),
        "revision": revision,
        "base": base,
        "multimodal": { "mode": "unset" },
        "performance": {},
        "chat": { "template": { "kind": "model" } },
        "speculation": { "mode": "default" },
        "sampling": {},
        "extraArgsText": "",
        "backendOverrides": {
            "cpu": { "gpuLayers": 0 }, "metal": { "gpuLayers": 0 },
            "cuda": { "gpuLayers": 0 }, "vulkan": { "gpuLayers": 0 },
        }
    })
}

fn fallback(value: &Value, key: &str, default: Value) -> Value {
    value
        .get(key)
        .filter(|v| !v.is_null())
        .cloned()
        .unwrap_or(default)
}

impl Settings {
    pub(crate) fn migrate(legacy: &Value, files: &[LocalModel]) -> Result<Self> {
        if !legacy.is_object() && !legacy.is_null()
            || legacy
                .get("profile")
                .is_some_and(|value| !value.is_object() && !value.is_null())
        {
            return Err(invalid());
        }
        let p = &legacy["profile"];
        let base = json!({
            "contextSize": fallback(p, "contextSize", json!(8192)),
            "threads": fallback(p, "threads", json!(4)),
        });
        let mut service = json!({
            "host": fallback(p, "host", json!("127.0.0.1")),
            "port": fallback(p, "port", json!(8080)),
            "revision": 0,
        });
        if let Some(path) = p.get("apiKeyFile").filter(|v| !v.is_null()) {
            service["apiKeyFile"] = path.clone();
        }
        service_shape(&service)?;
        let mut profiles = Map::new();
        let mut order = Vec::new();
        let backend = match p["backend"].as_str() {
            Some(b @ ("metal" | "cuda" | "vulkan")) => b,
            _ => "cpu",
        };
        for file in files.iter().filter(|f| f.standalone) {
            let mut value = default_profile(file, &base, 0);
            let key = file.key();
            if backend != "cpu" {
                let options = &mut value["backendOverrides"][backend];
                options["gpuLayers"] = fallback(p, "gpuLayers", json!(0));
                if let Some(device) = p.get("gpuDevice").filter(|v| !v.is_null()) {
                    options["gpuDevice"] = device.clone();
                }
            }
            if !profiles.contains_key(&key) {
                order.push(key.clone());
            }
            profiles.insert(key, value);
        }
        let old_selection =
            ["repoId", "revision", "path"].map(|field| legacy["selectedModel"][field].as_str());
        let selected = match old_selection {
            [Some(repo), Some(revision), Some(path)] => {
                Some(json!([repo, revision, path]).to_string())
            }
            _ => None,
        };
        let selected = selected
            .filter(|key| profiles.contains_key(key))
            .or_else(|| order.first().cloned());
        let mut data = json!({
            "schemaVersion": 2, "revision": 0, "service": service,
            "initialBase": base, "modelProfiles": profiles,
        });
        if let Some(key) = selected {
            data["selectedModelKey"] = json!(key);
        }
        Ok(Self { data, order })
    }

    pub(crate) fn decode(mut data: Value) -> Result<Self> {
        let stored_order = data
            .as_object_mut()
            .ok_or_else(invalid)?
            .remove("profileOrder");
        if data["schemaVersion"] != 2
            || data["revision"].as_u64().is_none()
            || data["service"]["revision"].as_u64().is_none()
            || !data["initialBase"].is_object()
        {
            return Err(invalid());
        }
        let profiles = data["modelProfiles"].as_object().ok_or_else(invalid)?;
        service_shape(&data["service"])?;
        for (key, profile) in profiles {
            if profile["revision"].as_u64().is_none() {
                return Err(invalid());
            }
            model_shape(key, profile)?;
        }
        if let Some(selected) = data.get("selectedModelKey").filter(|v| !v.is_null()) {
            let key = selected.as_str().ok_or_else(invalid)?;
            if !profiles.contains_key(key) {
                return Err(invalid());
            }
        }
        let order = if let Some(order) = stored_order {
            let order: Vec<String> = serde_json::from_value(order).map_err(|_| invalid())?;
            let ordered: std::collections::HashSet<_> = order.iter().collect();
            if order.len() != profiles.len() || !profiles.keys().all(|key| ordered.contains(key)) {
                return Err(invalid());
            }
            order
        } else {
            profiles.keys().cloned().collect()
        };
        Ok(Self { data, order })
    }
}

impl Profiles {
    pub(crate) fn new(owner: &Path) -> Result<Self> {
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(owner)?;
        if !owner.symlink_metadata()?.is_dir() {
            return Err(Error::new(
                "outsideRoot",
                "Invalid llama.cpp settings directory",
            ));
        }
        Ok(Self {
            root: owner.canonicalize()?,
            current: Mutex::new(None),
        })
    }

    fn load_disk(&self) -> Result<Option<Settings>> {
        let file = match OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(self.root.join(FILE))
        {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let info = file.metadata()?;
        if !info.is_file() || info.nlink() != 1 {
            return Err(invalid());
        }
        let mut bytes = Vec::new();
        file.take((LIMIT + 1) as u64).read_to_end(&mut bytes)?;
        if bytes.len() > LIMIT {
            return Err(invalid());
        }
        let value: Value = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
        if value.is_null() {
            return Ok(None);
        }
        Settings::decode(value).map(Some)
    }

    fn write(&self, value: &Settings) -> Result<()> {
        let mut disk = value.data.clone();
        disk["profileOrder"] = json!(value.order);
        let bytes = serde_json::to_vec_pretty(&disk).map_err(|_| invalid())?;
        if bytes.len() > LIMIT {
            return Err(Error::new("size", "llama.cpp settings exceed 16 MiB"));
        }
        // preferences::write performs the same atomic sync and publication as other module settings.
        preferences::write(&self.root, FILE, disk)
            .map_err(|error| Error::new("settingsWrite", error))?;
        Ok(())
    }

    /// The caller may supply an already-authorized export of the original legacy object.
    /// This code never discovers or opens a legacy user profile.
    #[cfg(test)]
    pub(crate) fn load_legacy(&self, files: &[LocalModel], legacy: &Value) -> Result<Value> {
        self.load_with(legacy, || Ok(files.to_vec()))
    }

    #[cfg(test)]
    pub(crate) fn load(&self, files: &[LocalModel]) -> Result<Value> {
        self.load_legacy(files, &Value::Null)
    }

    pub(crate) fn load_with(
        &self,
        legacy: &Value,
        initial_models: impl FnOnce() -> Result<Vec<LocalModel>>,
    ) -> Result<Value> {
        let mut current = lock(&self.current)?;
        if let Some(data) = current.as_ref() {
            return Ok(data.data.clone());
        }
        let data = if let Some(data) = self.load_disk()? {
            data
        } else {
            let data = Settings::migrate(legacy, &initial_models()?)?;
            // An unavailable volume may be back on the next launch. A
            // read-only visit must not mask a pending desktop conversion.
            if flyenv_core::user_config::desktop_record(&self.root, "flyenv-llama-cpp-desktop")?
                .is_none()
            {
                self.write(&data)?;
            }
            data
        };
        let result = data.data.clone();
        *current = Some(data);
        Ok(result)
    }

    pub(crate) fn install_legacy(&self, mut data: Settings, import_id: &str) -> Result<()> {
        let mut current = lock(&self.current)?;
        let current_data = current.as_ref().ok_or_else(invalid)?;
        self.check_legacy_target(&current_data.data, import_id)?;
        let revision = increment(&current_data.data["revision"])?;
        data.data["revision"] = json!(revision);
        data.data["service"]["revision"] = json!(revision);
        data.data["legacyImportId"] = json!(import_id);
        for item in data.data["modelProfiles"]
            .as_object_mut()
            .ok_or_else(invalid)?
            .values_mut()
        {
            item["revision"] = json!(revision);
        }
        self.write(&data)?;
        *current = Some(data);
        Ok(())
    }

    pub(crate) fn check_legacy_target(&self, current: &Value, import_id: &str) -> Result<()> {
        if current["legacyImportId"] == import_id {
            return Err(Error::new(
                "alreadyImported",
                "This llama.cpp backup is already imported",
            ));
        }
        if current != &Settings::migrate(&Value::Null, &[])?.data {
            return Err(Error::new(
                "importConflict",
                "The destination already has llama.cpp settings",
            ));
        }
        Ok(())
    }

    pub(crate) fn legacy_commit_present(&self, import_id: &str) -> Result<bool> {
        Ok(self
            .load_disk()?
            .is_some_and(|settings| settings.data["legacyImportId"] == import_id))
    }

    fn update(&self, change: impl FnOnce(&mut Settings, u64) -> Result<bool>) -> Result<Value> {
        let mut current = lock(&self.current)?;
        let mut next = current
            .clone()
            .ok_or_else(|| Error::new("settingsUnavailable", "Load llama.cpp settings first"))?;
        let revision = increment(&next.data["revision"])?;
        if change(&mut next, revision)? {
            next.data["revision"] = json!(revision);
            self.write(&next)?;
            let result = next.data.clone();
            *current = Some(next);
            return Ok(result);
        }
        Ok(next.data)
    }

    pub(crate) fn commit_service(&self, mut service: Value, expected: u64) -> Result<Value> {
        self.update(|next, _| {
            if next.data["service"]["revision"].as_u64() != Some(expected) {
                return Err(stale("service"));
            }
            service_shape(&service)?;
            if let Some(root) = service["modelsDirectory"]
                .as_str()
                .filter(|root| !root.is_empty())
            {
                crate::models::validate_custom_root(Path::new(root))?;
            }
            service["revision"] = json!(increment(&next.data["service"]["revision"])?);
            next.data["service"] = service;
            Ok(true)
        })
    }

    pub(crate) fn commit_profile(&self, mut profile: Value, expected: u64) -> Result<Value> {
        self.update(|next, _| {
            let key = profile["modelKey"].as_str().ok_or_else(invalid)?.to_owned();
            let old = &next.data["modelProfiles"][&key];
            if old["revision"].as_u64() != Some(expected) {
                return Err(stale("model"));
            }
            model_shape(&key, &profile)?;
            let extra = profile["extraArgsText"].as_str().ok_or_else(invalid)?;
            argument_values(extra).map_err(|error| Error::new("invalidArguments", error))?;
            profile["revision"] = json!(increment(&old["revision"])?);
            next.data["modelProfiles"][&key] = profile;
            Ok(true)
        })
    }

    pub(crate) fn ensure_profile(&self, model: &LocalModel) -> Result<Value> {
        if !model.standalone {
            return Err(Error::new("invalidModel", "Select a standalone GGUF model"));
        }
        self.update(|next, revision| {
            let key = model.key();
            if next.data["modelProfiles"].get(&key).is_some() {
                return Ok(false);
            }
            let profile = default_profile(model, &next.data["initialBase"], revision);
            model_shape(&key, &profile)?;
            next.data["modelProfiles"][&key] = profile;
            next.order.push(key);
            Ok(true)
        })
    }

    pub(crate) fn select_model(&self, key: &str) -> Result<Value> {
        self.update(|next, _| {
            if next.data["modelProfiles"].get(key).is_none() {
                return Err(Error::new("missing", "Unknown model profile"));
            }
            if next.data["selectedModelKey"] == key {
                return Ok(false);
            }
            next.data["selectedModelKey"] = json!(key);
            Ok(true)
        })
    }

    pub(crate) fn remove_profile(&self, key: &str) -> Result<Value> {
        self.update(|next, _| {
            let removed = next.data["modelProfiles"]
                .as_object_mut()
                .ok_or_else(invalid)?
                .remove(key);
            if removed.is_none() {
                return Ok(false);
            }
            next.order.retain(|k| k != key);
            if next.data["selectedModelKey"] == key {
                if let Some(first) = next.order.first() {
                    next.data["selectedModelKey"] = json!(first);
                } else if let Some(data) = next.data.as_object_mut() {
                    data.remove("selectedModelKey");
                }
            }
            Ok(true)
        })
    }

    pub(crate) fn references(&self, model: &LocalModel) -> Result<Vec<String>> {
        let current = lock(&self.current)?;
        let data = current
            .as_ref()
            .ok_or_else(|| Error::new("settingsUnavailable", "Load llama.cpp settings first"))?;
        references::collect(&data.data["modelProfiles"], &model.key(), &model.local_path)
    }

    pub(crate) fn create_api_key_file(&self, key: &str) -> Result<PathBuf> {
        secrets::create(&self.root, key)
    }
}

#[cfg(test)]
mod tests;
