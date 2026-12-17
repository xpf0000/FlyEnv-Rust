//! Anonymous Hugging Face catalog and model transfer, following the official
//! llama.cpp plugin at c39c72d. The backend reconstructs every network URL.
mod catalog;
mod transfer;

pub(crate) use catalog::{Hub, HubFile, Selection};
pub(crate) use transfer::Download;

use flyenv_shared::{Error, Result};
use reqwest::{Client, Proxy, Response, Url, redirect::Policy};
use sha2::{Digest, Sha256};
use std::time::Duration;

const SITE: &str = "https://huggingface.co";
const PAGE_SIZE: u32 = 20;

fn invalid(message: impl ToString) -> Error {
    Error::new("modelHub", message)
}

fn valid_component(value: &str) -> bool {
    value.len() <= 128
        && !matches!(value, "" | "." | "..")
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
}

fn valid_repo(repo: &str) -> bool {
    repo.split_once('/')
        .is_some_and(|(owner, name)| valid_component(owner) && valid_component(name))
}

fn valid_model_path(path: &str) -> bool {
    path.len() <= 4096
        && path.to_ascii_lowercase().ends_with(".gguf")
        && path
            .split('/')
            .all(|piece| !matches!(piece, "" | "." | "..") && !piece.contains(['\\', '\0']))
}

fn sha256(value: &str) -> Option<String> {
    let hash = value.to_ascii_lowercase();
    let hash = hash.strip_prefix("sha256:").unwrap_or(&hash);
    (hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())).then(|| hash.to_owned())
}

fn proxy_key(proxy: Option<&str>) -> String {
    proxy
        .filter(|value| !value.is_empty())
        .map(|value| format!("{:x}", Sha256::digest(value.as_bytes())))
        .unwrap_or_default()
}

fn same_hub(url: &Url) -> bool {
    url.scheme() == "https"
        && url.host_str() == Some("huggingface.co")
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
}

fn official_asset(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.host_str().is_some_and(|host| {
            host == "huggingface.co"
                || host.ends_with(".huggingface.co")
                || host.ends_with(".hf.co")
        })
}

fn net_error(proxy: bool, detail: &str) -> Error {
    Error::new(
        "network",
        format!(
            "Hugging Face Hub request failed (FlyEnv proxy: {}): {detail}",
            if proxy { "on" } else { "off" }
        ),
    )
}

fn client(proxy: Option<&str>, catalog: bool) -> Result<Client> {
    let mut builder = Client::builder()
        .no_proxy()
        .https_only(true)
        .user_agent("FlyEnv-llama.cpp")
        .connect_timeout(Duration::from_secs(12))
        .read_timeout(Duration::from_secs(30))
        // Resolver redirects are handled explicitly below, to retain immutable
        // commit evidence and never relay credentials to the object host.
        .redirect(Policy::none());
    if catalog {
        builder = builder.timeout(Duration::from_secs(30));
    }
    let proxy = proxy.filter(|value| !value.is_empty());
    if let Some(url) = proxy {
        builder = builder
            .proxy(Proxy::all(url).map_err(|_| Error::new("proxy", "Invalid FlyEnv proxy URL"))?);
    }
    builder
        .build()
        .map_err(|_| net_error(proxy.is_some(), "Could not initialize the HTTPS client"))
}

async fn send(client: &Client, url: &Url, catalog: bool, proxy: bool) -> Result<Response> {
    let mut tries = 0;
    loop {
        let mut request = client.get(url.clone());
        if catalog {
            request = request.header("Accept", "application/json");
        }
        match request.send().await {
            Ok(response) => {
                if response.status().as_u16() == 429 {
                    return Err(Error::new(
                        "rateLimited",
                        "Hugging Face Hub rate limit reached (HTTP 429); retry later",
                    ));
                }
                if response.status().is_success() || response.status().is_redirection() {
                    return Ok(response);
                }
                return Err(net_error(
                    proxy,
                    &format!("HTTP {}", response.status().as_u16()),
                ));
            }
            Err(error) if tries < 2 && retryable(&error) => {
                tries += 1;
                tokio::time::sleep(Duration::from_millis(200 * tries)).await;
            }
            Err(error) => {
                let detail = match (proxy, error.is_timeout(), error.is_connect()) {
                    (_, true, _) => "Connection timed out",
                    (true, _, true) => {
                        "Could not connect or negotiate TLS through the configured proxy"
                    }
                    (_, _, true) => "Could not connect or negotiate TLS",
                    _ => "HTTPS transport failed",
                };
                return Err(net_error(proxy, detail));
            }
        }
    }
}

fn retryable(error: &reqwest::Error) -> bool {
    if error.is_timeout() {
        return true;
    }
    if !error.is_connect() && !error.is_request() {
        return false;
    }
    let mut cause = std::error::Error::source(error);
    while let Some(error) = cause {
        if let Some(error) = error.downcast_ref::<std::io::Error>()
            && matches!(
                error.kind(),
                std::io::ErrorKind::TimedOut
                    | std::io::ErrorKind::ConnectionReset
                    | std::io::ErrorKind::ConnectionAborted
                    | std::io::ErrorKind::BrokenPipe
                    | std::io::ErrorKind::WouldBlock
            )
        {
            return true;
        }
        cause = error.source();
    }
    false
}

fn split_url(prefix: &[&str], path: &str) -> Result<Url> {
    let mut url = Url::parse(SITE).map_err(invalid)?;
    let mut segments = url
        .path_segments_mut()
        .map_err(|()| invalid("Invalid Hub URL"))?;
    segments
        .clear()
        .extend(prefix.iter().copied())
        .extend(path.split('/'));
    drop(segments);
    Ok(url)
}

fn resolver(selection: &Selection, revision: &str) -> Result<Url> {
    selection.validate()?;
    if !valid_component(revision) {
        return Err(invalid("Invalid Hub revision"));
    }
    let (owner, repo) = selection
        .repo_id
        .split_once('/')
        .ok_or_else(|| invalid("Invalid Hub repository"))?;
    let mut url = split_url(&[owner, repo, "resolve", revision], &selection.path)?;
    url.query_pairs_mut().append_pair("download", "true");
    Ok(url)
}

#[cfg(test)]
mod tests;
