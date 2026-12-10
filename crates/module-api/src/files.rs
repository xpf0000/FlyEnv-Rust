//! Configuration documents and incremental log snapshots shared across module providers.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ConfigFile {
    pub path: PathBuf,
    pub text: String,
    pub revision: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct LogCursor {
    pub kind: String,
    pub id: String,
    #[serde(with = "flyenv_shared::wire")]
    pub offset: u64,
    pub anchor: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct LogChunk {
    pub path: PathBuf,
    pub text: String,
    pub reset: bool,
    pub exists: bool,
    pub cursor: Option<LogCursor>,
}
