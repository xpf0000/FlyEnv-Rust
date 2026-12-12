use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct VersionRemoval {
    pub version: String,
    #[serde(default)]
    pub confirmed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirmation: Option<String>,
    #[serde(
        default,
        rename = "removalIdentity",
        skip_serializing_if = "Option::is_none"
    )]
    pub removal_identity: Option<String>,
}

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
    #[serde(serialize_with = "flyenv_shared::wire::serialize")]
    pub bytes: u64,
    #[serde(serialize_with = "flyenv_shared::wire::optional")]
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
    pub managed: bool,
    #[serde(rename = "removalIdentity", skip_serializing_if = "Option::is_none")]
    pub removal_identity: Option<String>,
}
