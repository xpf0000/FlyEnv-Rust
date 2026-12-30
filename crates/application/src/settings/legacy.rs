//! Explicit preview and commit of a copied Electron user.json.
use super::mapping::{self, Change, Warning};
mod transaction;

use super::{FILE, Settings};
use crate::visibility::{self, ModuleStartup, VisibilityItem};
use flyenv_core::user_config;
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::Mutex,
};
use transaction::Snapshot;

const SOURCE_LIMIT: usize = 16 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Source {
    path: PathBuf,
    modules: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Approval {
    token: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Preview {
    token: String,
    appearance: Vec<Change>,
    visibility: Vec<VisibilityItem>,
    completes_onboarding: bool,
    warnings: BTreeSet<Warning>,
}

#[derive(Serialize)]
pub(crate) struct Committed {
    settings: Settings,
    startup: ModuleStartup,
}

struct Plan {
    token: String,
    picked: PathBuf,
    source: String,
    before: Snapshot,
    desktop: bool,
    revision: Option<String>,
    settings: Settings,
    visibility: visibility::Preferences,
}

#[derive(Default)]
pub(crate) struct Import {
    active: Mutex<Option<Plan>>,
}

fn digest(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

pub(crate) fn read_copy(root: &Path, path: &Path) -> Result<String> {
    if !path.is_absolute() {
        return Err(Error::new(
            "argument",
            "Choose an absolute backup file path",
        ));
    }
    let canonical = path.canonicalize()?;
    if root.try_exists()? && canonical.starts_with(root.canonicalize()?) {
        return Err(Error::new(
            "argument",
            "Choose an original configuration copy outside FlyEnv's data directory",
        ));
    }
    transaction::read(path, SOURCE_LIMIT)?
        .ok_or_else(|| Error::new("notFound", "The selected backup no longer exists"))
}

impl Import {
    pub(crate) fn preview(
        &self,
        root: &Path,
        input: Source,
        supported: &BTreeSet<String>,
    ) -> Result<Preview> {
        let mut modules: BTreeSet<_> = input.modules.iter().map(String::as_str).collect();
        if modules.len() > 1024
            || modules.len() != input.modules.len()
            || !modules.iter().all(|module| visibility::valid_id(module))
        {
            return Err(Error::new("argument", "Invalid available modules"));
        }
        modules.retain(|module| supported.contains(*module));
        visibility::locked(root, || {
            let raw = read_copy(root, &input.path)?;
            let receipt = digest(&raw);
            let before = Snapshot::read(root)?;
            let revision = user_config::revision(root)?;
            let mut target = super::get(root).map_err(|error| Error::new("settings", error))?;
            let mut visible = visibility::Preferences::read(root)?;
            if visible.imported_from(&receipt) {
                return Err(Error::new(
                    "alreadyImported",
                    "This preference backup was already imported",
                ));
            }
            let mut changes = mapping::apply(&raw, &modules, &mut target)?;
            let count = changes.visibility.len();
            let completes_onboarding = visible.onboarding_pending() && changes.onboarding > 0;
            let registered =
                visible.restore_legacy(changes.visibility, changes.onboarding, receipt.clone());
            if registered.len() != count {
                changes.warnings.insert(Warning::ExistingVisibility);
            }
            if changes.appearance.is_empty() && registered.is_empty() && !completes_onboarding {
                return Err(Error::new(
                    "nothingToImport",
                    "The backup has no new supported preferences",
                ));
            }
            let token = uuid::Uuid::new_v4().to_string();
            *lock(&self.active)? = Some(Plan {
                token: token.clone(),
                picked: input.path,
                source: receipt,
                before,
                desktop: user_config::supports(root),
                revision,
                settings: target,
                visibility: visible,
            });
            Ok(Preview {
                token,
                appearance: changes.appearance,
                visibility: registered,
                completes_onboarding,
                warnings: changes.warnings,
            })
        })
    }

    pub(crate) fn apply(&self, root: &Path, approval: Approval) -> Result<Committed> {
        let plan = {
            let mut pending = lock(&self.active)?;
            if pending
                .as_ref()
                .is_none_or(|plan| plan.token != approval.token)
            {
                return Err(Error::new(
                    "staleImport",
                    "Preview the backup again before importing",
                ));
            }
            pending
                .take()
                .ok_or_else(|| Error::new("conflict", "Import preview expired"))?
        };
        visibility::locked(root, || {
            if digest(&read_copy(root, &plan.picked)?) != plan.source
                || Snapshot::read(root)? != plan.before
                || plan.desktop != user_config::supports(root)
            {
                return Err(Error::new(
                    "importConflict",
                    "The backup or destination preferences changed after preview",
                ));
            }
            if plan.desktop {
                user_config::with_revision(root, |data, revision| {
                    if plan.revision.as_deref() != revision {
                        return Err(Error::new(
                            "importConflict",
                            "The destination changed after preview",
                        ));
                    }
                    super::desktop::apply(data, &plan.settings)?;
                    plan.visibility.apply_to_user(data)
                })?;
            } else {
                transaction::commit(
                    root,
                    plan.before,
                    &plan.settings,
                    &plan.visibility,
                    plan.source,
                )?;
            }
            Ok(Committed {
                settings: plan.settings,
                startup: plan.visibility.startup(),
            })
        })
    }

    pub(crate) fn cancel(&self, approval: Approval) -> Result<bool> {
        let mut active = lock(&self.active)?;
        if active
            .as_ref()
            .is_some_and(|plan| plan.token == approval.token)
        {
            active.take();
            return Ok(true);
        }
        Ok(false)
    }
}

pub(crate) use transaction::{read_consistently, recover};

#[cfg(test)]
mod tests;
