use super::*;
use flyenv_core::files;
use reqwest::{
    blocking::{Client, Response},
    redirect::Policy,
};
use std::io::Read;

pub(super) fn client() -> Result<Client> {
    Client::builder()
        .no_proxy()
        .redirect(Policy::none())
        .build()
        .map_err(|e| Error::new("network", e))
}

pub(super) fn validate(mut response: Response, expected: &str) -> Result<()> {
    match response.status().as_u16() {
        200 => (),
        401 | 403 => {
            return Err(Error::new(
                "dashboardsAuthUnsupported",
                "Authenticated OpenSearch instances are unsupported",
            ));
        }
        code => {
            return Err(Error::new(
                "dashboardsBackendUnavailable",
                format!("OpenSearch returned HTTP {code}"),
            ));
        }
    }
    let mut body = Vec::new();
    response
        .by_ref()
        .take(2 * 1024 * 1024)
        .read_to_end(&mut body)?;
    let value: Option<serde_json::Value> = serde_json::from_slice(&body).ok();
    let actual = value
        .as_ref()
        .and_then(|v| v["version"]["number"].as_str())
        .ok_or_else(|| {
            Error::new(
                "dashboardsBackendUnavailable",
                "OpenSearch returned HTTP 200 without a version number",
            )
        })?;
    if actual != expected {
        return Err(Error::new(
            "dashboardsVersionMismatch",
            format!("Dashboards version {actual} does not match OpenSearch version {expected}."),
        ));
    }
    Ok(())
}

pub(super) fn probe(task: &Task<'_>, backend: &Backend) -> Result<u16> {
    let path = backend.config.join("opensearch.yml");
    files::checked_private_file(&path, &backend.config)?;
    let port = config::backend(&files::import_config(&path)?)?;
    let http = client()?;
    let end = Instant::now() + Duration::from_secs(60);
    let mut checked_tls = false;
    while Instant::now() < end {
        task.active()?;
        let timeout = end
            .saturating_duration_since(Instant::now())
            .min(Duration::from_millis(2500));
        if let Ok(response) = http
            .get(format!("http://127.0.0.1:{port}/"))
            .timeout(timeout)
            .send()
        {
            validate(response, &backend.version)?;
            // A busy port range can resolve to another same-version server.
            drop(flyenv_core::web_panel::owned_connection(backend.pid, port)?);
            task.active()?;
            return Ok(port);
        }
        if !checked_tls {
            checked_tls = true;
            task.active()?;
            // Detection only. No credentials, redirects or external targets.
            let local = Client::builder()
                .no_proxy()
                .redirect(Policy::none())
                .danger_accept_invalid_certs(true)
                .timeout(Duration::from_millis(1800))
                .build()
                .map_err(|e| Error::new("network", e))?;
            if let Ok(response) = local.get(format!("https://127.0.0.1:{port}/")).send()
                && matches!(response.status().as_u16(), 200 | 401 | 403)
            {
                return Err(Error::new(
                    "dashboardsTlsUnsupported",
                    "OpenSearch requires HTTPS",
                ));
            }
        }
        task.wait(Duration::from_millis(500))?;
    }
    Err(Error::new(
        "dashboardsBackendConnectFailed",
        format!("Could not reach OpenSearch on loopback port {port}"),
    ))
}
