//! Restore explicit legacy version data through the normal installation
//! providers. Confirmation is required before any version probe or save.
mod install;
mod source;

use crate::{AppContext, settings::legacy::read_copy};
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::Mutex,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Sources {
    preferences: Option<PathBuf>,
    notes: Option<PathBuf>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Confirmation {
    token: String,
}

type DigestValue = sha2::digest::Output<Sha256>;

struct CopyOnDisk {
    path: PathBuf,
    digest: DigestValue,
}

fn read(root: &Path, path: Option<PathBuf>) -> Result<(Option<CopyOnDisk>, Option<String>)> {
    let Some(path) = path else {
        return Ok((None, None));
    };
    let data = read_copy(root, &path)?;
    Ok((
        Some(CopyOnDisk {
            path,
            digest: Sha256::digest(data.as_bytes()),
        }),
        Some(data),
    ))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Candidate {
    module: String,
    directories: Vec<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    selection: Option<source::SavedInstallation>,
    notes: usize,
    invalid_entries: usize,
}

#[derive(Serialize)]
pub(crate) struct Preview {
    token: String,
    modules: Vec<Candidate>,
    unavailable: Vec<String>,
}

#[derive(Serialize)]
pub(crate) struct Applied {
    modules: Vec<install::Outcome>,
    unavailable: Vec<String>,
}

struct Plan {
    token: String,
    sources: Vec<CopyOnDisk>,
    requested: source::Requested,
}

#[derive(Default)]
pub(crate) struct Import {
    pending: Mutex<Option<Plan>>,
}

impl Import {
    pub(crate) fn preview(&self, app: &AppContext, sources: Sources) -> Result<Preview> {
        if sources.preferences.is_none() && sources.notes.is_none() {
            return Err(Error::new(
                "argument",
                "Choose a preference copy or a version note export",
            ));
        }
        let plugins = app
            .plugins
            .version_modules(&app.modules)
            .unwrap_or_default();
        let supported: BTreeSet<_> = app
            .modules
            .manifests()
            .into_iter()
            .filter(|manifest| manifest.capabilities.contains(&"installations"))
            .map(|manifest| manifest.type_flag)
            .chain(plugins.iter().map(String::as_str))
            .collect();
        let (configuration, config_text) = read(&app.root, sources.preferences)?;
        let (notes, note_text) = read(&app.root, sources.notes)?;
        let requested = source::parse(config_text.as_deref(), note_text.as_deref(), &supported)?;
        if requested.modules.is_empty() && requested.unavailable.is_empty() {
            return Err(Error::new(
                "nothingToImport",
                "The backup has no version preferences",
            ));
        }
        let token = uuid::Uuid::new_v4().to_string();
        let preview = Preview {
            token: token.clone(),
            modules: requested
                .modules
                .iter()
                .map(|(module, item)| Candidate {
                    module: module.clone(),
                    directories: item
                        .directories
                        .iter()
                        .map(|directory| directory.path.clone())
                        .collect(),
                    selection: item.selection.clone(),
                    notes: item.notes.len(),
                    invalid_entries: item.invalid_entries,
                })
                .collect(),
            unavailable: requested.unavailable.clone(),
        };
        *lock(&self.pending)? = Some(Plan {
            token,
            sources: [configuration, notes].into_iter().flatten().collect(),
            requested,
        });
        Ok(preview)
    }

    pub(crate) fn cancel(&self, confirmation: Confirmation) -> Result<bool> {
        let mut pending = lock(&self.pending)?;
        if pending
            .as_ref()
            .is_some_and(|plan| plan.token == confirmation.token)
        {
            pending.take();
            return Ok(true);
        }
        Ok(false)
    }

    pub(crate) fn apply(&self, app: &AppContext, confirmation: Confirmation) -> Result<Applied> {
        let plan = {
            let mut pending = lock(&self.pending)?;
            if pending
                .as_ref()
                .is_none_or(|plan| plan.token != confirmation.token)
            {
                return Err(Error::new(
                    "staleImport",
                    "Preview the version preferences again",
                ));
            }
            pending
                .take()
                .ok_or_else(|| Error::new("conflict", "Import preview expired"))?
        };
        for copy in plan.sources {
            if Sha256::digest(read_copy(&app.root, &copy.path)?.as_bytes()) != copy.digest {
                return Err(Error::new(
                    "importConflict",
                    "A backup file changed after preview",
                ));
            }
        }
        let batch = Default::default();
        let modules = plan
            .requested
            .modules
            .into_iter()
            .map(|(id, requested)| {
                match app.plugins.with_registry(&app.modules, &id, |registry| {
                    install::apply(registry, &batch, &id, requested)
                }) {
                    Ok(outcome) => outcome,
                    Err(error) => install::Outcome::failed(id, error),
                }
            })
            .collect();
        Ok(Applied {
            modules,
            unavailable: plan.requested.unavailable,
        })
    }
}

#[cfg(test)]
mod tests;
