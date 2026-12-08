//! GitHub exposes the same release on its REST API and its expanded assets
//! page. The public page is used only when the REST response is rate-limited.
use super::{Error, Result};
use html5ever::{parse_document, tendril::TendrilSink};
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use reqwest::{Client, Response, StatusCode, Url};
use serde_json::Value;
use std::collections::BTreeSet;

const REPO: &str = "jingjingxyk/build-static-nginx";
const LIMIT: usize = 2 * 1024 * 1024;

fn network(e: reqwest::Error) -> Error {
    Error::new("network", e)
}
fn invalid(message: impl ToString) -> Error {
    Error::new("metadata", message)
}
fn hash(value: &str) -> Result<String> {
    let digest = value
        .strip_prefix("sha256:")
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(|| Error::new("checksum", "Unsupported or malformed publisher digest"))?;
    Ok(digest.to_ascii_lowercase())
}
fn check_sidecar(name: &str) -> Result<()> {
    if name.contains('%') {
        return Err(invalid("Unrecognized encoded release asset name"));
    }
    let name = name.to_ascii_lowercase();
    if ["checksum", "sha256", "sha512", "sha1sum", "md5sum"]
        .iter()
        .any(|v| name.contains(v))
        || [
            ".sig",
            ".asc",
            ".minisig",
            ".pgp",
            ".gpg",
            ".sign",
            ".signature",
            ".sigstore",
            ".sigstore.json",
            ".bundle",
        ]
        .iter()
        .any(|v| name.ends_with(v))
    {
        return Err(Error::new(
            "checksum",
            "Release includes a separate integrity file that requires verification",
        ));
    }
    Ok(())
}
fn api_metadata(meta: &Value, asset: &str) -> Result<Option<String>> {
    let assets = meta["assets"]
        .as_array()
        .ok_or_else(|| invalid("Release has no assets"))?;
    let mut selected = None;
    for entry in assets {
        let name = entry["name"]
            .as_str()
            .ok_or_else(|| invalid("Malformed release asset"))?;
        check_sidecar(name)?;
        if name == asset {
            if selected.is_some() {
                return Err(invalid("Duplicate release asset"));
            }
            selected = Some(match &entry["digest"] {
                Value::Null => None,
                Value::String(s) => Some(hash(s)?),
                _ => return Err(invalid("Malformed asset digest")),
            });
        }
    }
    selected.ok_or_else(|| invalid("Asset missing from release"))
}

fn descendants(root: &Handle) -> Vec<Handle> {
    let mut stack = vec![root.clone()];
    let mut nodes = Vec::new();
    while let Some(node) = stack.pop() {
        stack.extend(node.children.borrow().iter().rev().cloned());
        nodes.push(node);
    }
    nodes
}
fn tag(node: &Handle) -> Option<&str> {
    match &node.data {
        NodeData::Element { name, .. } => Some(name.local.as_ref()),
        _ => None,
    }
}
fn attribute(node: &Handle, key: &str) -> Option<String> {
    let NodeData::Element { attrs, .. } = &node.data else {
        return None;
    };
    attrs
        .borrow()
        .iter()
        .find(|a| a.name.local.as_ref() == key)
        .map(|a| a.value.to_string())
}
fn row_digest(nodes: &[Handle]) -> Result<Option<String>> {
    let mut hashes = BTreeSet::new();
    for node in nodes {
        if tag(node) == Some("clipboard-copy") {
            let v =
                attribute(node, "value").ok_or_else(|| invalid("Missing digest control value"))?;
            hashes.insert(hash(&v)?);
        }
        if let NodeData::Text { contents } = &node.data {
            let text = contents.borrow();
            let text = text.trim();
            if text.starts_with("sha") && text.contains(':') {
                hashes.insert(hash(text)?);
            }
        }
    }
    if hashes.len() > 1 {
        return Err(Error::new(
            "checksum",
            "Release page displays conflicting digests",
        ));
    }
    Ok(hashes.pop_first())
}
fn page_metadata(body: &str, url: &Url, tag_name: &str) -> Result<Option<String>> {
    let document = parse_document(RcDom::default(), Default::default()).one(body);
    let root = descendants(&document.document);
    let lists: Vec<_> = root.iter().filter(|n| tag(n) == Some("ul")).collect();
    let [list] = lists.as_slice() else {
        return Err(invalid("Unexpected GitHub asset list"));
    };
    let prefix = format!("/{REPO}/releases/download/{tag_name}/");
    let source_prefix = format!("/{REPO}/archive/refs/tags/{tag_name}");
    let mut sources = BTreeSet::new();
    let mut selected = None;
    for row in list.children.borrow().iter() {
        if matches!(row.data, NodeData::Text { .. } | NodeData::Comment { .. }) {
            continue;
        }
        if tag(row) != Some("li") {
            return Err(invalid("Unexpected entry in GitHub asset list"));
        }
        let nodes = descendants(row);
        let links: Vec<_> = nodes.iter().filter(|n| tag(n) == Some("a")).collect();
        let [link] = links.as_slice() else {
            return Err(invalid("Unexpected GitHub asset link count"));
        };
        let href = attribute(link, "href").ok_or_else(|| invalid("Missing GitHub asset link"))?;
        if let Some(ext) = href.strip_prefix(&source_prefix)
            && [".zip", ".tar.gz"].contains(&ext)
        {
            sources.insert(ext.to_owned());
            continue;
        }
        let name = href
            .strip_prefix(&prefix)
            .filter(|n| !n.is_empty() && !n.contains('/'))
            .ok_or_else(|| invalid("Unexpected GitHub release asset path"))?;
        check_sidecar(name)?;
        if href == url.path() {
            if selected.is_some() {
                return Err(invalid("Duplicate asset in GitHub release page"));
            }
            selected = Some(row_digest(&nodes)?);
        }
    }
    if sources.len() != 2 {
        return Err(invalid("Incomplete GitHub asset list"));
    }
    let digest = selected.ok_or_else(|| invalid("Asset missing from GitHub release page"))?;
    if let Some(digest) = digest {
        return Ok(Some(digest));
    }
    // On a changed page, a publisher digest could be present in an unfamiliar
    // element. For historic unsigned assets, additionally require the SHA-256
    // of a previously observed binary. Unknown unsigned assets require REST.
    let pin = include_str!("legacy-release-sha256.txt")
        .lines()
        .filter_map(|line| line.split_once("  "))
        .find_map(|(sha, path)| (path == url.path()).then_some(sha));
    pin.map(|s| Some(s.to_owned())).ok_or_else(|| {
        invalid("No recognized digest on this release page; retry after the API quota resets")
    })
}
fn limited(status: StatusCode, headers: &reqwest::header::HeaderMap) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS
        || (status == StatusCode::FORBIDDEN
            && (headers
                .get("x-ratelimit-remaining")
                .is_some_and(|v| v == "0")
                || headers.contains_key("retry-after")))
}
async fn bounded(mut response: Response) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(network)? {
        if bytes.len() + chunk.len() > LIMIT {
            return Err(invalid("Oversized release metadata"));
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}
pub(crate) struct Metadata {
    pub digest: Option<String>,
    pub source: &'static str,
}
pub(crate) async fn metadata(client: &Client, url: &Url) -> Result<Metadata> {
    let (tag_name, asset) = url
        .path()
        .strip_prefix(&format!("/{REPO}/releases/download/"))
        .and_then(|p| p.split_once('/'))
        .filter(|(t, a)| {
            !t.is_empty()
                && !a.is_empty()
                && t.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b))
                && !a.contains('/')
        })
        .ok_or_else(|| invalid("Invalid GitHub release URL"))?;
    let api = format!("https://api.github.com/repos/{REPO}/releases/tags/{tag_name}");
    let response = client.get(api).send().await.map_err(network)?;
    if !limited(response.status(), response.headers()) {
        let data = bounded(response.error_for_status().map_err(network)?).await?;
        return Ok(Metadata {
            digest: api_metadata(&serde_json::from_slice(&data).map_err(invalid)?, asset)?,
            source: "github-api",
        });
    }
    let page = format!("https://github.com/{REPO}/releases/expanded_assets/{tag_name}");
    let response = client
        .get(&page)
        .send()
        .await
        .map_err(network)?
        .error_for_status()
        .map_err(network)?;
    if response.url().as_str() != page {
        return Err(invalid("Redirected release metadata page"));
    }
    let bytes = bounded(response).await?;
    Ok(Metadata {
        digest: page_metadata(std::str::from_utf8(&bytes).map_err(invalid)?, url, tag_name)?,
        source: "github-release-page",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    const HASH: &str = "aa32d069d22999442c9afe68e6a9ec7f3594abde5c52adc273f0e58f6639aad7";
    const ASSET: &str = "nginx-1.28.0-macos-arm64.tar.xz";
    fn url() -> Url {
        Url::parse(&format!(
            "https://github.com/{REPO}/releases/download/v1.3.0/{ASSET}"
        ))
        .unwrap()
    }
    fn html(row: &str, other: &str) -> String {
        format!(
            "<div><ul><li><a href='/{REPO}/releases/download/v1.3.0/{ASSET}'>download</a>{row}</li>{other}<li><a href='/{REPO}/archive/refs/tags/v1.3.0.zip'>Source</a></li><li><a href='/{REPO}/archive/refs/tags/v1.3.0.tar.gz'>Source</a></li></ul></div>"
        )
    }
    #[test]
    fn secondary_metadata_only_for_rate_limits() {
        let mut h = reqwest::header::HeaderMap::new();
        assert!(!limited(StatusCode::FORBIDDEN, &h));
        assert!(limited(StatusCode::TOO_MANY_REQUESTS, &h));
        h.insert(
            "x-ratelimit-remaining",
            reqwest::header::HeaderValue::from_static("0"),
        );
        assert!(!limited(StatusCode::UNAUTHORIZED, &h));
        assert!(!limited(StatusCode::NOT_FOUND, &h));
        assert!(limited(StatusCode::FORBIDDEN, &h));
    }
    #[test]
    fn release_page_validates_target_and_matches_digest_or_historical_pin() {
        let verified = html(
            &format!(
                "<span>sha256:{HASH}</span><clipboard-copy value='sha256:{HASH}'></clipboard-copy>"
            ),
            "",
        );
        assert_eq!(
            page_metadata(&verified, &url(), "v1.3.0")
                .unwrap()
                .as_deref(),
            Some(HASH)
        );
        assert_eq!(
            page_metadata(&html("", ""), &url(), "v1.3.0")
                .unwrap()
                .as_deref(),
            Some(HASH)
        );
        assert!(
            page_metadata(
                &html(
                    "<clipboard-copy value='sha512:unknown'></clipboard-copy>",
                    ""
                ),
                &url(),
                "v1.3.0"
            )
            .is_err()
        );
        assert!(
            page_metadata(
                &verified.replace(
                    "Source</a></li></ul>",
                    "Source</a></li><div>Load more</div></ul>"
                ),
                &url(),
                "v1.3.0"
            )
            .is_err()
        );
        let unknown = Url::parse(&url().as_str().replace(ASSET, "new.tar.xz")).unwrap();
        assert!(
            page_metadata(
                &html("", "").replace(ASSET, "new.tar.xz"),
                &unknown,
                "v1.3.0"
            )
            .is_err()
        );
    }
    #[test]
    fn both_channels_refuse_unverified_signatures_even_when_a_digest_exists() {
        let row = format!(
            "<li><a href='/{REPO}/releases/download/v1.3.0/{ASSET}.asc'>signature</a></li>"
        );
        assert_eq!(
            page_metadata(
                &html(&format!("<span>sha256:{HASH}</span>"), &row),
                &url(),
                "v1.3.0"
            )
            .unwrap_err()
            .code,
            "checksum"
        );
        let meta = json!({"assets":[{"name":ASSET,"digest":format!("sha256:{HASH}")},{"name":"SHA256SUMS.asc"}]});
        assert_eq!(api_metadata(&meta, ASSET).unwrap_err().code, "checksum");
    }
}
