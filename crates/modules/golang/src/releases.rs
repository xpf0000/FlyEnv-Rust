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
    serde_json::from_slice(&data).map_err(|e| Error::new("gvmCatalog", e))
}
