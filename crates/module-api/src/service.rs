use serde::Serialize;
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    #[default]
    Stopped,
    Starting,
    Running,
    Stopping,
    Error,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ServiceStatus {
    pub state: Phase,
    pub pid: Option<u32>,
    pub bin: Option<PathBuf>,
    pub error: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ServiceAction {
    Start,
    Stop,
    Restart,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Installation {
    pub bin: PathBuf,
    pub version: String,
    pub source: String,
    pub in_path: bool,
    pub aliases: Vec<String>,
    pub install_dir: PathBuf,
    #[serde(flatten)]
    pub paths: BTreeMap<String, PathBuf>,
}
