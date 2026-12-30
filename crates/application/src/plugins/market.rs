//! PluginManager.listCatalog and validatePluginCatalog at c39c72d.
//! Market metadata never licenses a package or activates a plugin.
use super::Report;
use flyenv_core::download::{read_bounded, request_io};
use flyenv_platform::command::check_active;
use flyenv_shared::{Error, Result};
use reqwest::{Client, Proxy};
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{self, MapAccess, Visitor},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    time::Duration,
};

#[cfg(test)]
mod tests;

const OFFICIAL: &str = "https://oss.macphpstudy.com/plugins/registry.json";
const MAX_REGISTRY_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MarketItem {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) version: String,
    pub(super) description_en: String,
    pub(super) description_zh: String,
    pub(super) author: String,
    pub(super) artifact_url: String,
    pub(super) sha256: String,
    pub(super) source: String,
    pub(super) installed: String,
    pub(super) api_version: u32,
    pub(super) compatible: bool,
    pub(super) official: bool,
    pub(super) enabled: bool,
}

#[derive(Default)]
struct Description {
    en: String,
    zh: String,
}

// Preserve JSON insertion order for the original first-language fallback.
impl<'de> Deserialize<'de> for Description {
    fn deserialize<D: Deserializer<'de>>(decoder: D) -> std::result::Result<Self, D::Error> {
        struct Text;
        impl<'de> Visitor<'de> for Text {
            type Value = Description;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a string or a nonempty map of translations")
            }
            fn visit_str<E: de::Error>(self, text: &str) -> std::result::Result<Description, E> {
                Ok(Description {
                    en: text.into(),
                    zh: text.into(),
                })
            }
            fn visit_map<M: MapAccess<'de>>(
                self,
                mut map: M,
            ) -> std::result::Result<Description, M::Error> {
                let (mut first, mut en, mut zh) = (None, None, None);
                while let Some((locale, text)) = map.next_entry::<String, String>()? {
                    if text.is_empty() {
                        return Err(de::Error::custom("Empty plugin translation"));
                    }
                    first.get_or_insert_with(|| text.clone());
                    match locale.as_str() {
                        "en" => en = Some(text),
                        "zh" => zh = Some(text),
                        _ => {}
                    }
                }
                let en = en
                    .or(first)
                    .ok_or_else(|| de::Error::custom("Empty plugin translation map"))?;
                Ok(Description {
                    zh: zh.unwrap_or_else(|| en.clone()),
                    en,
                })
            }
        }
        decoder.deserialize_any(Text)
    }
}

#[derive(Deserialize)]
struct Artifact {
    url: String,
    #[serde(default)]
    sha256: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    id: String,
    name: String,
    version: String,
    #[serde(default)]
    description: Description,
    author: Option<String>,
    // A missing version is distinct from the invalid explicit value zero.
    #[serde(default, deserialize_with = "api_version")]
    api_version: u32,
    platforms: Option<Vec<String>>,
    artifact: Option<Artifact>,
    package: Option<Artifact>,
    url: Option<String>,
    download_url: Option<String>,
}

fn api_version<'de, D: Deserializer<'de>>(decoder: D) -> std::result::Result<u32, D::Error> {
    let version = u32::deserialize(decoder)?;
    if version == 0 {
        return Err(de::Error::custom("Invalid plugin API version"));
    }
    Ok(version)
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Catalog {
    List { plugins: Vec<Entry> },
    Single(Box<Entry>),
}

fn http_url(raw: &str) -> bool {
    raw.split_once("://").is_some_and(|(scheme, _)| {
        (scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
            && url::Url::parse(raw).is_ok_and(|url| url.host().is_some())
    })
}

fn parse(bytes: &[u8], source: &str, official: bool) -> Option<Vec<MarketItem>> {
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let entries = match serde_json::from_slice::<Catalog>(bytes).ok()? {
        Catalog::List { plugins } => plugins,
        Catalog::Single(item) => vec![*item],
    };
    let mut rows = Vec::new();
    for item in entries {
        if !item
            .id
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
            || !item
                .id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            || item.name.is_empty()
            || item.version.is_empty()
        {
            return None;
        }
        let artifact = item
            .artifact
            .or_else(|| {
                item.url.or(item.download_url).map(|url| Artifact {
                    url,
                    sha256: String::new(),
                })
            })
            .or(item.package)?;
        if artifact.url.is_empty() {
            continue;
        }
        if !http_url(&artifact.url)
            || (!artifact.sha256.is_empty()
                && (artifact.sha256.len() != 64
                    || !artifact.sha256.bytes().all(|b| b.is_ascii_hexdigit())))
        {
            return None;
        }
        // Bad entries invalidate their entire source even on other platforms.
        if item
            .platforms
            .is_some_and(|p| !p.is_empty() && !p.iter().any(|name| name == "macOS"))
        {
            continue;
        }
        rows.push(MarketItem {
            id: item.id,
            name: item.name,
            version: item.version,
            description_en: item.description.en,
            description_zh: item.description.zh,
            author: item.author.unwrap_or_default(),
            artifact_url: artifact.url,
            sha256: artifact.sha256,
            api_version: item.api_version,
            compatible: matches!(item.api_version, 0..=2),
            official,
            source: source.into(),
            installed: String::new(),
            enabled: false,
        });
    }
    Some(rows)
}

fn merge(
    catalogs: impl IntoIterator<Item = Vec<MarketItem>>,
    installed: &Report,
) -> Vec<MarketItem> {
    let current: BTreeMap<_, _> = installed
        .items
        .iter()
        .filter(|item| {
            matches!(
                item.eligibility,
                "metadataVerified" | "capabilitiesUnverified"
            )
        })
        .map(|item| (item.id.as_str(), item))
        .collect();
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for mut row in catalogs.into_iter().flatten() {
        if !seen.insert(row.id.clone()) {
            continue;
        }
        if let Some(item) = current.get(row.id.as_str()) {
            row.installed = item.version.clone();
            row.enabled = item.enabled_preference.unwrap_or(true);
        }
        rows.push(row);
    }
    rows
}

async fn fetch(client: &Client, source: &str, official: bool) -> Option<Vec<MarketItem>> {
    if !http_url(source) {
        return None;
    }
    let response = client.get(source).send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    let bytes = read_bounded(
        response,
        MAX_REGISTRY_BYTES,
        Error::new("size", "Plugin registry too large"),
    )
    .await
    .ok()?;
    parse(&bytes, source, official)
}

fn load(
    official: &str,
    sources: &[String],
    installed: &Report,
    proxy: Option<&str>,
) -> Result<Vec<MarketItem>> {
    check_active()?;
    request_io(async {
        let mut builder = if proxy.is_some_and(|p| !p.is_empty()) {
            Client::builder()
        } else {
            flyenv_core::download::client_builder()
        }
        .timeout(Duration::from_secs(60))
        .user_agent("FlyEnv-Native-PoC");
        if let Some(proxy) = proxy.filter(|p| !p.is_empty()) {
            let proxy = Proxy::all(proxy)
                .map_err(|_| Error::new("proxy", "Invalid plugin registry proxy"))?;
            builder = builder.proxy(proxy);
        }
        let client = builder
            .build()
            .map_err(|_| Error::new("network", "Cannot initialize plugin registry client"))?;
        let mut catalogs = Vec::new();
        let mut requested = BTreeSet::new();
        for source in std::iter::once(official).chain(sources.iter().map(String::as_str)) {
            if !requested.insert(source) {
                continue;
            }
            check_active()?;
            if let Some(rows) = fetch(&client, source, source == official).await {
                catalogs.push(rows);
            }
        }
        check_active()?;
        Ok(merge(catalogs, installed))
    })
}

pub(super) fn list(
    sources: &[String],
    installed: &Report,
    proxy: Option<&str>,
) -> Result<Vec<MarketItem>> {
    let official = std::env::var("FLYENV_PLUGIN_REGISTRY_URL").unwrap_or_else(|_| OFFICIAL.into());
    load(&official, sources, installed, proxy)
}

impl super::Catalog {
    pub(crate) fn market(
        &self,
        registry: &crate::registry::ModuleRegistry,
    ) -> Result<Vec<MarketItem>> {
        // Network operations must not hold the catalog anchor.
        list(&self.sources()?, &self.read(registry)?, None)
    }
    pub(crate) fn installed(
        &self,
        registry: &crate::registry::ModuleRegistry,
    ) -> Result<Vec<MarketItem>> {
        #[derive(Deserialize)]
        struct Summary {
            #[serde(default)]
            description: Option<Description>,
            #[serde(default)]
            author: serde_json::Value,
        }
        self.root.inspect(|dir| {
            let state = super::state::load(dir)?;
            let report = super::inspect::scan(dir, registry)?;
            let mut rows = vec![];
            for item in report.items {
                if !matches!(
                    item.eligibility,
                    "metadataVerified" | "capabilitiesUnverified"
                ) {
                    continue;
                }
                let raw = dir.text(
                    &std::path::Path::new(&item.relative_path).join("plugin.json"),
                    1024 * 1024,
                )?;
                let metadata: Summary = serde_json::from_str(&raw)
                    .map_err(|_| Error::new("plugin_manifest", "Invalid plugin description"))?;
                let desc = metadata.description.unwrap_or_default();
                let source = state["plugins"][&item.id]["source"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned();
                rows.push(MarketItem {
                    id: item.id,
                    name: item.name,
                    installed: item.version.clone(),
                    version: item.version,
                    api_version: item.api_version.into(),
                    description_en: desc.en,
                    description_zh: desc.zh,
                    author: metadata.author.as_str().unwrap_or_default().to_owned(),
                    artifact_url: String::new(),
                    sha256: String::new(),
                    official: source == "official",
                    source,
                    compatible: true,
                    enabled: item.enabled_preference.unwrap_or(true),
                })
            }
            Ok(rows)
        })
    }
}
