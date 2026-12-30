//! Import an explicitly selected snapshot of the original FlyEnv data.
mod copy;
mod desktop;
pub(super) use desktop::adopt;
mod publish;
mod rebind;

use super::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, io::Read, os::unix::fs::MetadataExt, path::Component};
use tempfile::TempDir;

const LIMIT: u64 = 16 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Snapshot {
    format: String,
    version: u8,
    source_models_root: PathBuf,
    source_runtimes_root: PathBuf,
    legacy_settings: Option<Value>,
    settings_v2: Option<Value>,
    models: Vec<RecordedModel>,
    selected_runtime: Option<SelectedRuntime>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RecordedModel {
    repo_id: String,
    revision: String,
    path: String,
    local_path: PathBuf,
}

#[derive(Deserialize)]
struct SelectedRuntime {
    path: PathBuf,
    version: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Request {
    snapshot: PathBuf,
    data_directory: PathBuf,
    models_directory: Option<PathBuf>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ResultInfo {
    models: usize,
    runtimes: usize,
    profiles: usize,
    warnings: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    selected_runtime: Option<PathBuf>,
}

#[derive(Serialize)]
pub(super) struct Preview {
    token: String,
    #[serde(flatten)]
    result: ResultInfo,
}

pub(super) struct Plan {
    dir: TempDir,
    id: String,
    snapshot: Snapshot,
    models: Option<SourceDirectory>,
    runtimes: Option<SourceDirectory>,
}

struct SourceDirectory {
    path: PathBuf,
    identity: (u64, u64),
}

impl SourceDirectory {
    fn open(path: PathBuf) -> Result<Self> {
        let metadata = path.symlink_metadata()?;
        if !metadata.is_dir() || path.canonicalize()? != path {
            return Err(conflict("The selected backup directory changed"));
        }
        Ok(Self {
            path,
            identity: (metadata.dev(), metadata.ino()),
        })
    }

    fn verify(&self) -> Result<&Path> {
        let current = Self::open(self.path.clone())?;
        if current.identity != self.identity {
            return Err(conflict("The selected backup directory changed"));
        }
        Ok(&self.path)
    }

    fn from_backup(path: PathBuf, original: &Path) -> Result<Self> {
        if path == original {
            return Err(conflict(
                "Select a backup copy of the old llama.cpp directory",
            ));
        }
        Self::open(path)
    }
}

fn invalid() -> Error {
    Error::new("legacyImport", "Invalid llama.cpp backup descriptor")
}

fn conflict(message: &str) -> Error {
    Error::new("importConflict", message)
}

fn valid_root(path: &Path) -> bool {
    path.is_absolute()
        && path.parent().is_some()
        && path
            .components()
            .all(|p| matches!(p, Component::RootDir | Component::Normal(_)))
}

fn read_snapshot(path: &Path) -> Result<(String, Snapshot)> {
    if !valid_root(path) {
        return Err(invalid());
    }
    let file = models::open_absolute_file(path).map_err(|_| invalid())?;
    let before = file.metadata()?;
    if before.len() > LIMIT || before.nlink() != 1 {
        return Err(invalid());
    }
    let mut bytes = Vec::new();
    (&file).take(LIMIT + 1).read_to_end(&mut bytes)?;
    let identity = |m: &fs::Metadata| (m.dev(), m.ino(), m.len(), m.ctime(), m.ctime_nsec());
    if bytes.len() as u64 != before.len()
        || identity(&before) != identity(&file.metadata()?)
        || identity(&before) != identity(&path.symlink_metadata()?)
    {
        return Err(invalid());
    }
    let value: Snapshot = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
    if value.format != "flyenv-llama-cpp-legacy"
        || value.version != 1
        || !valid_root(&value.source_models_root)
        || !valid_root(&value.source_runtimes_root)
        || value.models.len() > 5000
        || value.settings_v2.is_some() && value.legacy_settings.is_some()
    {
        return Err(invalid());
    }
    if let Some(data) = value.settings_v2.clone() {
        profiles::Settings::decode(data)?;
    }
    Ok((format!("{:x}", Sha256::digest(&bytes)), value))
}

fn selected_directory(path: &Path, owner: &Path) -> Result<PathBuf> {
    if !valid_root(path) {
        return Err(invalid());
    }
    let path = path.canonicalize()?;
    if !path.is_dir() || path.starts_with(owner) || owner.starts_with(&path) {
        return Err(conflict(
            "Select a backup folder outside the new application's data",
        ));
    }
    Ok(path)
}

fn optional_child(root: &Path, name: &str) -> Result<Option<PathBuf>> {
    let path = root.join(name);
    match path.symlink_metadata() {
        Ok(meta) if meta.is_dir() => Ok(Some(path)),
        Ok(_) => Err(invalid()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err.into()),
    }
}

fn count_models(root: Option<&Path>) -> Result<usize> {
    let mut pending: Vec<_> = root.into_iter().map(|path| (path.to_owned(), 0)).collect();
    let mut count = 0;
    let mut seen = 0;
    while let Some((path, depth)) = pending.pop() {
        for entry in fs::read_dir(path)? {
            flyenv_platform::command::check_active()?;
            seen += 1;
            if seen > 30_000 || depth > 12 {
                return Err(Error::new(
                    "size",
                    "The selected model backup exceeds the scan limits",
                ));
            }
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                pending.push((entry.path(), depth + 1));
            } else if kind.is_file()
                && entry
                    .path()
                    .extension()
                    .is_some_and(|v| v.eq_ignore_ascii_case("gguf"))
            {
                count += 1;
            }
        }
    }
    Ok(count)
}

fn runtime_rows(source: Option<&Path>) -> Result<Vec<runtime::Runtime>> {
    match source.and_then(Path::parent) {
        Some(parent) => runtime::scan(parent),
        None => Ok(Vec::new()),
    }
}

fn available_target(owner: &Path, runtimes: &[runtime::Runtime], has_models: bool) -> Result<()> {
    if has_models && owner.join("models").symlink_metadata().is_ok() {
        return Err(conflict("The destination already has a model directory"));
    }
    for release in runtimes {
        if runtime::target(owner, &release.release)?
            .symlink_metadata()
            .is_ok()
        {
            return Err(conflict(
                "The destination already has this llama.cpp runtime",
            ));
        }
    }
    Ok(())
}

pub(super) use publish::recover_at_startup;

impl LlamaModule {
    fn import_available(&self) -> Result<()> {
        let _ = self.status()?;
        let model = self.download.progress()?;
        if self.runtime_installing()?
            || lock(&self.service)?.has_child()
            || matches!(
                model.state,
                TransferState::Downloading | TransferState::Verifying | TransferState::Installing
            )
        {
            return Err(Error::new(
                "busy",
                "Stop the service and finish active downloads before importing",
            ));
        }
        flyenv_platform::command::check_active()?;
        Ok(())
    }

    pub(super) fn plan_legacy_import(&self, input: Request) -> Result<Preview> {
        let _operation = lock(&self.operation)?;
        self.import_available()?;
        let owner = &self.owner.path;
        let data = selected_directory(&input.data_directory, owner)?;
        if !input.snapshot.symlink_metadata()?.is_file() {
            return Err(invalid());
        }
        publish::recover(owner, &self.profiles)?;
        let (id, snapshot) = read_snapshot(&input.snapshot.canonicalize()?)?;
        self.profiles.check_legacy_target(&self.settings()?, &id)?;
        let models = match input.models_directory {
            Some(path) => Some(selected_directory(&path, owner)?),
            None => optional_child(&data, "models")?,
        };
        let models = models
            .map(|path| SourceDirectory::from_backup(path, &snapshot.source_models_root))
            .transpose()?;
        let runtimes = optional_child(&data, "runtimes")?
            .map(|path| SourceDirectory::from_backup(path, &snapshot.source_runtimes_root))
            .transpose()?;
        let rows = runtime_rows(runtimes.as_ref().map(SourceDirectory::verify).transpose()?)?;
        let models_count = count_models(models.as_ref().map(SourceDirectory::verify).transpose()?)?;
        available_target(owner, &rows, models_count != 0)?;
        let mut warnings = BTreeSet::new();
        rebind::preview_warnings(&snapshot, &mut warnings);
        if models_count == 0
            && rows.is_empty()
            && snapshot.settings_v2.is_none()
            && snapshot.legacy_settings.is_none()
        {
            return Err(Error::new(
                "legacyImport",
                "The selected backup contains no llama.cpp data",
            ));
        }
        let profiles_count = snapshot
            .settings_v2
            .as_ref()
            .and_then(|value| value["modelProfiles"].as_object())
            .map_or(models_count, |profiles| profiles.len());
        let dir = tempfile::Builder::new()
            .prefix(publish::STAGE_PREFIX)
            .rand_bytes(6)
            .tempdir_in(owner)?;
        let token = dir
            .path()
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(invalid)?
            .to_owned();
        *lock(&self.legacy_plan)? = Some(Plan {
            dir,
            id,
            snapshot,
            models,
            runtimes,
        });
        Ok(Preview {
            token,
            result: ResultInfo {
                models: models_count,
                runtimes: rows.len(),
                profiles: profiles_count,
                warnings: warnings.into_iter().collect(),
                selected_runtime: None,
            },
        })
    }

    pub(super) fn cancel_legacy_import(&self, token: &str) -> Result<bool> {
        let mut active = lock(&self.legacy_plan)?;
        if active
            .as_ref()
            .is_some_and(|plan| plan.dir.path().file_name().is_some_and(|v| v == token))
        {
            active.take();
            return Ok(true);
        }
        Ok(false)
    }

    pub(super) fn apply_legacy_import(&self, token: &str) -> Result<ResultInfo> {
        let _operation = lock(&self.operation)?;
        self.import_available()?;
        let plan = {
            let mut active = lock(&self.legacy_plan)?;
            if !active
                .as_ref()
                .is_some_and(|plan| plan.dir.path().file_name().is_some_and(|v| v == token))
            {
                return Err(Error::new(
                    "staleImport",
                    "Preview the current backup before importing",
                ));
            }
            active.take().ok_or_else(invalid)?
        };
        self.profiles
            .check_legacy_target(&self.settings()?, &plan.id)?;
        let stage = plan.dir.path();
        let model_stage = stage.join("models");
        let runtime_stage = stage.join("runtimes");
        let model_root = self.owner.path.join("models");
        let mut records = Vec::new();
        if let Some(source) = &plan.models {
            fs::create_dir(&model_stage)?;
            let mapping = copy::stage_models(
                source.verify()?,
                &model_stage,
                &plan.snapshot.source_models_root,
                &model_root,
            )?;
            source.verify()?;
            for (old, path) in mapping {
                let relative = path.strip_prefix(&model_root).map_err(|_| invalid())?;
                let new =
                    models::imported_model(&model_stage, &model_stage.join(relative), &model_root)?;
                records.push((old, new));
            }
        }
        if let Some(source) = &plan.runtimes {
            fs::create_dir(&runtime_stage)?;
            copy::stage_runtimes(source.verify()?, &runtime_stage)?;
            source.verify()?;
        }
        let runtimes = runtime::scan(stage)?;
        let mut warnings = BTreeSet::new();
        let settings = rebind::settings(&plan.snapshot, &records, &mut warnings)?;
        let profiles = settings.order.len();
        let selected = rebind::selected_runtime(
            &plan.snapshot,
            stage,
            &self.owner.path,
            &runtimes,
            &mut warnings,
        )?;
        if let Some(warning) = self.catalog.with_exclusive_scan(|| {
            available_target(&self.owner.path, &runtimes, !records.is_empty())?;
            publish::commit(
                self,
                &plan,
                !records.is_empty(),
                &runtimes,
                selected.as_deref(),
                settings,
            )
        })? {
            warnings.insert(warning);
        }
        Ok(ResultInfo {
            models: records.len(),
            runtimes: runtimes.len(),
            profiles,
            warnings: warnings.into_iter().collect(),
            selected_runtime: selected,
        })
    }
}

#[cfg(test)]
pub(crate) mod tests;
