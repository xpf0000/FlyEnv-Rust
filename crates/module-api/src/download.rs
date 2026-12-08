use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TransferState {
    #[default]
    Idle,
    Downloading,
    Verifying,
    Installing,
    Installed,
    Cancelled,
    Error,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub state: TransferState,
    pub version: String,
    pub bytes: u64,
    pub total: Option<u64>,
    pub speed: f64,
    pub percent: Option<f64>,
    pub error: Option<String>,
    pub sha256: Option<String>,
    pub warning: Option<String>,
    pub metadata_source: Option<&'static str>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ReleaseInfo {
    pub version: String,
    pub url: String,
    pub installed: bool,
}
