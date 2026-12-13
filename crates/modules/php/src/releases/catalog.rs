use super::*;
use flyenv_core::download::{client, network, read_bounded, request_io};
use flyenv_platform::discovery::version_components;

const API: &str = "https://api.one-env.com/api/version/fetch";
pub(super) const ARCH: &str = if cfg!(target_arch = "aarch64") {
    "arm"
} else {
    "x86"
};

#[derive(Deserialize)]
struct Catalog {
    code: u32,
    data: Vec<Release>,
}
#[derive(Deserialize)]
struct Release {
    version: String,
    url: String,
}

pub(super) fn parse(data: &[u8]) -> Result<Vec<String>> {
    let response: Catalog = serde_json::from_slice(data).map_err(|e| Error::new("catalog", e))?;
    if response.code != 200 {
        return Err(Error::new("catalog", "Failed to retrieve PHP versions"));
    }
    let mut versions = Vec::new();
    for row in response.data {
        if !valid(&row.version) || row.url != url(&row.version) {
            return Err(Error::new(
                "source",
                "Unexpected PHP version or archive URL",
            ));
        }
        versions.push(row.version);
    }
    versions.sort_by_cached_key(|v| std::cmp::Reverse(version_components(v)));
    versions.dedup();
    Ok(versions)
}

pub(super) fn versions(cache: &Path) -> Result<Vec<String>> {
    versions_with(cache, fetch)
}

pub(super) fn versions_with(
    cache: &Path,
    fetch: impl FnOnce() -> Result<Vec<u8>>,
) -> Result<Vec<String>> {
    let file = cache.join(format!("php-{ARCH}.json"));
    if let Ok(path) = checked_private_file(&file, cache)
        && let Ok(age) = path.metadata()?.modified()?.elapsed()
        && age < Duration::from_secs(3600)
        && let Ok(raw) = import_config(&path)
        && let Ok(versions) = parse(raw.as_bytes())
        && !versions.is_empty()
    {
        return Ok(versions);
    }
    let bytes = fetch()?;
    let versions = parse(&bytes)?;
    if !versions.is_empty() {
        let mut temp = tempfile::NamedTempFile::new_in(cache)?;
        temp.write_all(&bytes)?;
        temp.persist(file).map_err(|e| e.error)?;
    }
    Ok(versions)
}

fn fetch() -> Result<Vec<u8>> {
    request_io(async {
        let response = client()?
            .post(API)
            .json(&serde_json::json!({"app":"php","os":"mac","arch":ARCH}))
            .timeout(Duration::from_secs(30))
            .send()
            .await
            .map_err(network)?
            .error_for_status()
            .map_err(network)?;
        read_bounded(
            response,
            1024 * 1024,
            Error::new("size", "PHP catalog too large"),
        )
        .await
    })
}
