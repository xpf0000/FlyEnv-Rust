use flyenv_core::download::{client, network, read_bounded, request_io};
use flyenv_shared::{Error, Result};
use serde::Deserialize;
use std::time::Duration;

const CATALOG: &str = "https://go.dev/dl/?mode=json&include=all";

#[derive(Deserialize)]
pub(crate) struct Release {
    pub version: String,
    pub files: Vec<Artifact>,
}

#[derive(Deserialize)]
pub(crate) struct Artifact {
    pub filename: String,
    #[serde(default)]
    pub sha256: String,
}

pub(crate) fn official() -> Result<Vec<Release>> {
    let data = request_io(async {
        let response = client()?
            .get(CATALOG)
            .timeout(Duration::from_secs(65))
            .send()
            .await
            .map_err(network)?
            .error_for_status()
            .map_err(network)?;
        if response.url().host_str() != Some("go.dev") {
            return Err(Error::new("source", "The Go release source changed"));
        }
        read_bounded(
            response,
            6 * 1024 * 1024,
            Error::new("size", "The Go release list exceeds its limit"),
        )
        .await
    })?;
    serde_json::from_slice(&data).map_err(|e| Error::new("catalog", e))
}

pub(crate) fn archive_suffix() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => Some(".darwin-arm64.tar.gz"),
        ("macos", "x86_64") => Some(".darwin-amd64.tar.gz"),
        ("linux", "aarch64") => Some(".linux-arm64.tar.gz"),
        ("linux", "x86_64") => Some(".linux-amd64.tar.gz"),
        ("windows", "aarch64") => Some(".windows-arm64.zip"),
        ("windows", "x86_64") => Some(".windows-amd64.zip"),
        ("windows", "x86") => Some(".windows-386.zip"),
        _ => None,
    }
}
