//! Wire result shared by both FlyEnv local version lists.
use serde::Serialize;
use std::path::PathBuf;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Local {
    pub(super) version: String,
    pub(super) bin: PathBuf,
    pub(super) removal_identity: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Installed {
    pub(super) root: PathBuf,
    pub(super) versions: Vec<Local>,
    pub(super) legacy_current: Option<PathBuf>,
    pub(super) legacy_binding: bool,
    pub(super) warnings: Vec<String>,
    pub(super) arm: bool,
}
