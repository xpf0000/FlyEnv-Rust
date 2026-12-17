use super::{
    Hub, HubFile, Selection, client, invalid, net_error, official_asset, resolver, same_hub, send,
};
use crate::{
    gguf::{self, Role},
    models::{Catalogue, LocalModel, ModelStage, download_path, is_shard, milliseconds},
};
use flyenv_core::download::{
    InstallContext, Progress, Transfer, TransferState, runtime, write_verified_file,
};
use flyenv_shared::{Error, Result, lock};
use reqwest::{Client, Response, header::LOCATION};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const MAX_MODEL_BYTES: u64 = 512 * 1024 * 1024 * 1024;

#[derive(Clone)]
struct Completion {
    operation: String,
    model: LocalModel,
    registration_error: Option<String>,
}

/// One operation owns the model download and published record. Runtime version
/// installs have their own Transfer owners.
#[derive(Default)]
pub struct Download {
    transfer: Arc<Transfer>,
    control: Mutex<()>,
    completed: Arc<Mutex<Option<Completion>>>,
}

impl Download {
    pub fn start(
        &self,
        hub: Arc<Hub>,
        catalogue: Arc<Catalogue>,
        root: &Path,
        operation: &str,
        selection: Selection,
        proxy: Option<&str>,
    ) -> Result<Progress> {
        selection.validate()?;
        let proxy = proxy.filter(|url| !url.is_empty()).map(str::to_owned);
        validate_operation(operation)?;
        let root = std::fs::canonicalize(root)?;
        let target = download_path(
            &root,
            &selection.repo_id,
            &selection.revision,
            &selection.path,
        )?;
        self.start_job(catalogue, &root, operation, &target, move |root, ctx| {
            let rt = runtime()?;
            rt.block_on(ctx.cancellable(async {
                let info = hub
                    .files_async(
                        &selection.repo_id,
                        &selection.revision,
                        false,
                        proxy.as_deref(),
                    )
                    .await?
                    .into_iter()
                    .find(|file| file.selection.path == selection.path)
                    .ok_or_else(|| {
                        invalid("The selected GGUF file is not in the public Hub repository")
                    })?;
                if info.size > MAX_MODEL_BYTES {
                    return Err(Error::new("size", "Model exceeds the download limit"));
                }
                let client = client(proxy.as_deref(), false)?;
                let (response, revision) = asset(&client, &info.selection, proxy.is_some()).await?;
                install(root, ctx, info, response, revision, proxy.is_some()).await
            }))
        })
    }

    pub fn progress(&self) -> Result<Progress> {
        let mut progress = self.transfer.snapshot()?;
        if let Some(record) = lock(&self.completed)?.as_ref()
            && progress.state == TransferState::Installed
            && record.operation == progress.version
        {
            progress.warning.clone_from(&record.registration_error);
        }
        Ok(progress)
    }

    pub fn cancel(&self, operation: &str) -> Result<Progress> {
        let _control = lock(&self.control)?;
        self.require_operation(operation)?;
        self.transfer.cancel()
    }

    pub fn shutdown(&self, wait: Duration) -> Result<()> {
        let _control = lock(&self.control)?;
        self.transfer.shutdown(wait)
    }

    pub fn record(&self, operation: &str) -> Result<Option<LocalModel>> {
        let _control = lock(&self.control)?;
        self.require_operation(operation)?;
        Ok(lock(&self.completed)?
            .as_ref()
            .filter(|r| r.operation == operation)
            .map(|r| r.model.clone()))
    }

    pub fn retry_registration(&self, operation: &str, catalogue: &Catalogue) -> Result<LocalModel> {
        let _control = lock(&self.control)?;
        self.require_operation(operation)?;
        self.transfer.while_idle(|| {
            let mut result = lock(&self.completed)?;
            let result = result
                .as_mut()
                .filter(|r| r.operation == operation)
                .ok_or_else(|| {
                    invalid("The completed model is no longer available for registration")
                })?;
            if result.registration_error.is_some() {
                catalogue.record_download(result.model.clone())?;
                result.registration_error = None;
            }
            Ok(result.model.clone())
        })
    }

    fn require_operation(&self, operation: &str) -> Result<()> {
        validate_operation(operation)?;
        if self.transfer.snapshot()?.version != operation {
            return Err(Error::new(
                "staleOperation",
                "The model download is no longer current",
            ));
        }
        Ok(())
    }

    pub(super) fn start_job(
        &self,
        catalogue: Arc<Catalogue>,
        root: &Path,
        operation: &str,
        target: &Path,
        work: impl FnOnce(&Path, &InstallContext) -> Result<LocalModel> + Send + 'static,
    ) -> Result<Progress> {
        let _control = lock(&self.control)?;
        validate_operation(operation)?;
        let root = root.to_owned();
        let id = operation.to_owned();
        let completed = Arc::clone(&self.completed);
        {
            let mut completed = lock(&completed)?;
            if completed
                .as_ref()
                .is_some_and(|record| record.registration_error.is_some())
            {
                return Err(Error::new(
                    "modelCatalogue",
                    "Retry catalogue registration before another model download",
                ));
            }
            let current = self.transfer.snapshot()?;
            if current.version == operation
                && matches!(
                    current.state,
                    TransferState::Downloading
                        | TransferState::Verifying
                        | TransferState::Installing
                )
            {
                return Err(Error::new(
                    "busy",
                    "A model download with this operation ID is already active",
                ));
            }
            // Clear any old success before reusing the same operation ID. The
            // worker cannot publish its result while this guard is held.
            let previous = completed.take();
            match self.transfer.start(operation, target, {
                let completed = Arc::clone(&self.completed);
                move |ctx| {
                    let model = work(&root, ctx)?;
                    let registration_error = catalogue
                        .record_download(model.clone())
                        .err()
                        .map(|e| format!("Model downloaded; retry catalogue registration: {e}"));
                    *lock(&completed)? = Some(Completion {
                        operation: id,
                        model,
                        registration_error,
                    });
                    Ok(())
                }
            }) {
                Ok(progress) => Ok(progress),
                Err(error) => {
                    *completed = previous;
                    Err(error)
                }
            }
        }
    }
}

fn validate_operation(value: &str) -> Result<()> {
    if value.is_empty()
        || value.len() > 64
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
    {
        return Err(invalid("Invalid model download operation ID"));
    }
    Ok(())
}

async fn asset(
    client: &Client,
    selection: &Selection,
    proxy: bool,
) -> Result<(Response, Option<String>)> {
    let mut url = resolver(selection, &selection.revision)?;
    let mut revision = None;
    for redirect in 0..=5 {
        let response = send(client, &url, false, proxy).await?;
        if same_hub(&url) && revision.is_none() {
            revision = response
                .headers()
                .get("x-repo-commit")
                .and_then(|header| header.to_str().ok())
                .filter(|commit| {
                    matches!(commit.len(), 40 | 64) && commit.bytes().all(|b| b.is_ascii_hexdigit())
                })
                .map(str::to_owned);
        }
        if response.status().is_success() {
            if response.status().as_u16() != 200 {
                return Err(net_error(
                    proxy,
                    "Unexpected response status for a full model download",
                ));
            }
            return Ok((response, revision));
        }
        if redirect == 5 {
            break;
        }
        let location = response
            .headers()
            .get(LOCATION)
            .and_then(|header| header.to_str().ok())
            .ok_or_else(|| invalid("Missing Hugging Face download redirect"))?;
        url = url
            .join(location)
            .ok()
            .filter(|url| official_asset(url) && url.fragment().is_none())
            .ok_or_else(|| invalid("Hugging Face download redirect left the authorized origins"))?;
    }
    Err(invalid("Too many Hugging Face download redirects"))
}

pub(super) async fn install(
    root: &Path,
    ctx: &InstallContext,
    info: HubFile,
    response: Response,
    resolved_revision: Option<String>,
    proxy: bool,
) -> Result<LocalModel> {
    ctx.ensure_active()?;
    let expected = info.sha256.iter().map(String::as_str).collect::<Vec<_>>();
    let local_path: PathBuf = ctx.destination().into();
    let staging = ModelStage::new(root, &local_path)?;
    let limit = if info.size > 0 {
        info.size
    } else {
        MAX_MODEL_BYTES
    };
    write_verified_file(response, staging.payload()?, limit, &expected, ctx)
        .await
        .map_err(|error| {
            if error.code == "network" {
                net_error(proxy, "Could not read the model download")
            } else {
                error
            }
        })?;
    ctx.ensure_active()?;
    let payload = staging.payload()?;
    let metadata = payload.metadata()?;
    if info.size > 0 && metadata.len() != info.size {
        return Err(Error::new(
            "length",
            "Model size differs from publisher metadata",
        ));
    }
    let description = gguf::inspect_file(payload)?;
    if !description.valid {
        return Err(invalid(
            description.reason.unwrap_or_else(|| "Invalid GGUF".into()),
        ));
    }
    ctx.installing()?;
    let downloaded_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(invalid)?
        .as_secs_f64()
        * 1000.0;
    let standalone = description.role == Role::Main && !is_shard(&local_path);
    let model = LocalModel {
        repo_id: info.selection.repo_id,
        revision: info.selection.revision,
        resolved_revision,
        path: info.selection.path,
        size: metadata.len(),
        sha256: info.sha256,
        license: info.license,
        download_url: info.download_url,
        local_path,
        managed_root: root.to_owned(),
        mtime_ms: Some(milliseconds(&metadata)),
        downloaded_at,
        description: Some(description),
        standalone,
    };
    let bytes = serde_json::to_vec_pretty(&model).map_err(invalid)?;
    ctx.commit(|| staging.publish(&bytes))?;
    Ok(model)
}
