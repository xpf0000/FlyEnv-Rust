//! Release, model and settings routes confined to the admitted plugin instance.
use super::*;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyToken {
    token: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Release {
    version: String,
    #[serde(default)]
    channel: runtime::Channel,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Channel {
    #[serde(default)]
    channel: runtime::Channel,
    #[serde(default)]
    refresh: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Probe {
    bin: PathBuf,
    #[serde(default)]
    refresh: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LogRuntime {
    bin: PathBuf,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Preview {
    bin: PathBuf,
    model_key: Option<String>,
    service: Option<Value>,
    profile: Option<Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Apply {
    bin: PathBuf,
    #[serde(default)]
    model_key: Option<String>,
    expected_service_revision: Option<u64>,
    expected_profile_revision: Option<u64>,
    expected_service_generation: Option<u64>,
    expected_running: Option<bool>,
    expected_selected_model_key: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Search {
    #[serde(default)]
    query: String,
    #[serde(default)]
    page: u32,
    #[serde(default)]
    refresh: bool,
    proxy: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Tree {
    repo_id: String,
    revision: String,
    #[serde(default)]
    refresh: bool,
    proxy: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Download {
    operation: String,
    selection: hub::Selection,
    proxy: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Id {
    operation: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Model {
    key: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SelectModel {
    key: String,
    bin: Option<PathBuf>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Restore {
    bin: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Observe {
    generation: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Deletion {
    model: models::LocalModel,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RevealModel {
    local_path: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reference {
    reference: Value,
    role: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Draft {
    value: Value,
    expected: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeyFile {
    key: String,
}

impl LlamaModule {
    pub(super) fn settings(&self) -> Result<Value> {
        self.profiles.load_with(&Value::Null, || {
            let discovered = self.catalog.refresh(None)?;
            Ok(discovered.models)
        })
    }

    fn model(&self, key: &str) -> Result<models::LocalModel> {
        self.catalog
            .records()?
            .into_iter()
            .find(|file| file.key() == key)
            .ok_or_else(|| Error::new("selection", "Select an available llama.cpp model"))
    }

    fn delete_model(&self, requested: &models::LocalModel) -> Result<Value> {
        let _guard = lock(&self.operation)?;
        let _ = self.status()?;
        if lock(&self.service)?.has_child()
            && lock(&self.running)?
                .as_ref()
                .is_none_or(|r| r.uses_model(&requested.local_path))
        {
            return Err(Error::new(
                "serviceInUse",
                "Stop the runtime using this model first",
            ));
        }
        let references = self.profiles.references(requested)?;
        if !references.is_empty() {
            return Err(Error::new("modelInUse", references.join("\n")));
        }
        self.catalog.delete(requested)?;
        match self.profiles.remove_profile(&requested.key()) {
            Ok(settings) => Ok(json!({"settings":settings})),
            Err(error) => Ok(json!({"warning":error.message})),
        }
    }

    pub(super) fn actions(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("planLegacyImport", |input: legacy::Request| {
                self.plan_legacy_import(input)
            }),
            ModuleOperation::new("applyLegacyImport", |input: LegacyToken| {
                self.apply_legacy_import(&input.token)
            }),
            ModuleOperation::new("cancelLegacyImport", |input: LegacyToken| {
                self.cancel_legacy_import(&input.token)
            }),
            ModuleOperation::new("runtimeCatalog", |input: Channel| {
                runtime::catalog_rows(&self.owner.path, input.channel, input.refresh)
            }),
            ModuleOperation::new("runtimeInstall", |input: Release| {
                self.install_runtime(&input.version, input.channel)
            }),
            ModuleOperation::new("runtimeProgress", |input: Release| {
                self.runtime_transfer(&input.version)?.snapshot()
            }),
            ModuleOperation::new("runtimeCancel", |input: Release| {
                self.runtime_transfer(&input.version)?.cancel()
            }),
            ModuleOperation::new("runtimeCapabilities", |input: Probe| {
                let item = runtime::verify(&self.owner.path, &input.bin)?;
                Ok((*self.probes.capabilities(&self.owner.path, &item)?).clone())
            }),
            ModuleOperation::new("runtimeDevices", |input: Probe| {
                let item = runtime::verify(&self.owner.path, &input.bin)?;
                let devices = self
                    .probes
                    .devices(&self.owner.path, &item, input.refresh)?;
                serde_json::to_value(devices.as_ref()).map_err(|error| Error::new("json", error))
            }),
            ModuleOperation::new("hardware", |_: Empty| flyenv_platform::hardware::read()),
            ModuleOperation::new("localModels", |_: Empty| {
                let settings = self.settings()?;
                self.catalog.refresh(configured_root(&settings))
            }),
            ModuleOperation::new("modelRoot", |_: Empty| {
                let settings = self.settings()?;
                models::resolve_root(&self.owner.path, configured_root(&settings), false)
            }),
            ModuleOperation::new("revealModel", |input: RevealModel| {
                let _guard = lock(&self.operation)?;
                let model = self
                    .catalog
                    .records()?
                    .into_iter()
                    .find(|file| file.local_path == input.local_path)
                    .ok_or_else(|| Error::new("selection", "Select a registered model file"))?;
                let file = models::inspect_managed(&model)?;
                let result = flyenv_platform::command::command_output(
                    std::process::Command::new("/usr/bin/open")
                        .arg("-R")
                        .arg(file.path),
                    Duration::from_secs(5),
                )?;
                if !result.status.success() {
                    return Err(Error::new("finder", "Finder could not reveal this model"));
                }
                Ok(true)
            }),
            ModuleOperation::new("deleteModel", |input: Deletion| {
                self.delete_model(&input.model)
            }),
            ModuleOperation::new("hubSearch", |input: Search| {
                self.hub.search(
                    &input.query,
                    input.page,
                    input.refresh,
                    input.proxy.as_deref(),
                )
            }),
            ModuleOperation::new("hubFiles", |input: Tree| {
                self.hub.files(
                    &input.repo_id,
                    &input.revision,
                    input.refresh,
                    input.proxy.as_deref(),
                )
            }),
            ModuleOperation::new("downloadModel", |input: Download| {
                let _guard = lock(&self.operation)?;
                let settings = self.settings()?;
                let root =
                    models::resolve_root(&self.owner.path, configured_root(&settings), true)?;
                self.download.start(
                    self.hub.clone(),
                    self.catalog.clone(),
                    &root,
                    &input.operation,
                    input.selection,
                    input.proxy.as_deref(),
                )
            }),
            ModuleOperation::new("modelProgress", |_: Empty| self.download.progress()),
            ModuleOperation::new("cancelModel", |input: Id| {
                self.download.cancel(&input.operation)
            }),
            ModuleOperation::new("modelDownloadRecord", |input: Id| {
                self.download.record(&input.operation)
            }),
            ModuleOperation::new("retryModelRegistration", |input: Id| {
                self.download
                    .retry_registration(&input.operation, &self.catalog)
            }),
            ModuleOperation::new("loadSettings", |_: Empty| self.settings()),
            ModuleOperation::new("saveService", |input: Draft| {
                let _guard = lock(&self.operation)?;
                self.profiles.commit_service(input.value, input.expected)
            }),
            ModuleOperation::new("saveProfile", |input: Draft| {
                let _guard = lock(&self.operation)?;
                self.profiles.commit_profile(input.value, input.expected)
            }),
            ModuleOperation::new("ensureProfile", |input: Model| {
                let _guard = lock(&self.operation)?;
                let file = self.model(&input.key)?;
                models::inspect_managed(&file)?;
                self.profiles.ensure_profile(&file)
            }),
            ModuleOperation::new("selectModel", |input: SelectModel| {
                let _guard = lock(&self.operation)?;
                if lock(&self.service)?.has_child() {
                    return Err(Error::new(
                        "serviceInUse",
                        "Use the running model switch to confirm this action",
                    ));
                }
                models::inspect_managed(&self.model(&input.key)?)?;
                if let Some(bin) = input.bin {
                    self.prepared(&bin, None, None, Some(&input.key))?;
                }
                self.profiles.select_model(&input.key)
            }),
            ModuleOperation::new("createApiKeyFile", |input: KeyFile| {
                let _guard = lock(&self.operation)?;
                self.profiles.create_api_key_file(&input.key)
            }),
            ModuleOperation::new("inspectModelReference", |input: Reference| {
                launch::inspect_reference(&input.reference, &input.role, &self.catalog.records()?)
            }),
            ModuleOperation::new("prepareLaunch", |input: Preview| {
                Ok(
                    match self.prepared(
                        &input.bin,
                        input.service,
                        input.profile,
                        input.model_key.as_deref(),
                    ) {
                        Ok(prepared) => json!({"prepared":prepared, "issues":prepared.issues}),
                        Err(error) => {
                            json!({"issues":[{"code":error.code,"severity":"blocking","message":error.message}]})
                        }
                    },
                )
            }),
            ModuleOperation::new("applyLaunch", |input: Apply| {
                let _guard = lock(&self.operation)?;
                if let Some(expected) = input.expected_service_generation {
                    let status = self.status()?;
                    use flyenv_core::service::Phase;
                    let expected_running = input.expected_running.unwrap_or(true);
                    let matches = if expected_running {
                        status.state == Phase::Running
                            && status.bin.as_deref() == Some(input.bin.as_path())
                    } else {
                        matches!(status.state, Phase::Stopped | Phase::Error)
                    };
                    if status.generation != expected || !matches {
                        return Err(Error::new(
                            "superseded",
                            "The running model changed before confirmation",
                        ));
                    }
                }
                let settings = self.settings()?;
                let key = input
                    .model_key
                    .as_deref()
                    .or_else(|| settings["selectedModelKey"].as_str());
                if input
                    .expected_selected_model_key
                    .as_deref()
                    .is_some_and(|expected| settings["selectedModelKey"].as_str() != Some(expected))
                    || input.expected_service_revision.is_some_and(|expected| {
                        settings["service"]["revision"].as_u64() != Some(expected)
                    })
                    || input.expected_profile_revision.is_some_and(|expected| {
                        key.and_then(|key| settings["modelProfiles"][key]["revision"].as_u64())
                            != Some(expected)
                    })
                {
                    return Err(Error::new(
                        "staleSettings",
                        "Settings changed before this launch",
                    ));
                }
                if let Some(key) = &input.model_key {
                    let model = self.model(key)?;
                    models::inspect_managed(&model)?;
                    self.profiles.ensure_profile(&model)?;
                }
                let prepared = self.prepared(&input.bin, None, None, input.model_key.as_deref())?;
                let status = self.apply(prepared)?;
                if let Some(key) = input.model_key {
                    if let Err(error) = self.profiles.select_model(&key) {
                        return Ok(json!({"status":status,"warning":error.message}));
                    }
                }
                Ok(json!({"status":status}))
            }),
            ModuleOperation::new("restoreLastLaunch", |input: Restore| {
                let _guard = lock(&self.operation)?;
                let previous = lock(&self.last)?.clone().ok_or_else(|| {
                    Error::new("selection", "There is no successful launch to restore")
                })?;
                self.status()?;
                if lock(&self.service)?.has_child() || input.bin != previous.bin {
                    return Err(Error::new(
                        "serviceInUse",
                        "Stop the service and select the runtime used by the last successful launch",
                    ));
                }
                self.apply(previous)
            }),
            ModuleOperation::new("launchState", |_: Empty| self.launch_state()),
            ModuleOperation::new("observeEndpoint", |input: Observe| {
                self.observe_endpoint(input.generation)
            }),
            ModuleOperation::new("listLogFiles", |input: LogRuntime| {
                self.list_log_files(&input.bin)
            }),
        ]
    }
}

fn configured_root(settings: &Value) -> Option<&Path> {
    settings["service"]["modelsDirectory"]
        .as_str()
        .filter(|v| !v.is_empty())
        .map(Path::new)
}
