use flyenv_shared::{Error, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub(super) const JVM: &str = "# Local development JVM heap and processor count\n-Xms256m\n-Xmx256m\n-XX:ActiveProcessorCount=2\n";
pub(super) const LOG: &str = "# Private local file appender\nstatus = error\nname = FlyEnv\nappender.log.type = File\nappender.log.name = FILE\nappender.log.fileName = ${sys:es.logs.base_path}/elasticsearch.log\nappender.log.layout.type = PatternLayout\nappender.log.layout.pattern = %d %p %m%n\nrootLogger.level = info\nrootLogger.appenderRef.log.ref = FILE\n";
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Settings {
    #[serde(rename = "cluster.name")]
    cluster: String,
    #[serde(rename = "node.name")]
    node: String,
    #[serde(rename = "http.port")]
    pub http: u16,
    #[serde(rename = "transport.port")]
    pub transport: u16,
    #[serde(rename = "network.host")]
    bind: String,
    #[serde(rename = "discovery.type")]
    discovery: String,
    #[serde(rename = "xpack.security.enabled")]
    security: bool,
    #[serde(rename = "xpack.security.autoconfiguration.enabled")]
    auto_security: bool,
    #[serde(rename = "xpack.ml.enabled")]
    ml: bool,
    #[serde(rename = "ingest.geoip.downloader.enabled")]
    geoip: bool,
    #[serde(
        rename = "cluster.routing.allocation.disk.watermark.low",
        skip_serializing_if = "Option::is_none"
    )]
    low: Option<String>,
    #[serde(
        rename = "cluster.routing.allocation.disk.watermark.high",
        skip_serializing_if = "Option::is_none"
    )]
    high: Option<String>,
    #[serde(
        rename = "cluster.routing.allocation.disk.watermark.flood_stage",
        skip_serializing_if = "Option::is_none"
    )]
    flood: Option<String>,
}
/// A profile externally replaced by a protected node must never be converted
/// back to anonymous mode through an old selection or configuration revision.
pub(super) fn confirm_local_security(text: &str) -> Result<()> {
    let reject = || {
        Error::new(
            "securedProfile",
            "Cannot confirm this configuration belongs to an explicit local-development node",
        )
    };
    let yaml: serde_yaml_ng::Mapping = serde_yaml_ng::from_str(text).map_err(|_| reject())?;
    let required = [
        "xpack.security.enabled",
        "xpack.security.autoconfiguration.enabled",
    ];
    if !required
        .iter()
        .all(|key| yaml.get(*key).and_then(|v| v.as_bool()) == Some(false))
        || yaml.keys().any(|v| {
            v.as_str().is_none_or(|k| {
                k == "xpack" || (k.starts_with("xpack.security") && !required.contains(&k))
            })
        })
    {
        return Err(reject());
    }
    Ok(())
}
impl Settings {
    pub fn template() -> String {
        "cluster.name: elasticsearch\nnode.name: flyenv-local\nhttp.port: 9200\ntransport.port: 9300\nnetwork.host: 127.0.0.1\ndiscovery.type: single-node\nxpack.security.enabled: false\nxpack.security.autoconfiguration.enabled: false\nxpack.ml.enabled: false\ningest.geoip.downloader.enabled: false\n".into()
    }
    pub fn parse(text: &str) -> Result<Self> {
        let value: Self = serde_yaml_ng::from_str(text).map_err(|_| {
            Error::new(
                "config",
                "Invalid or unsupported Elasticsearch local-development YAML",
            )
        })?;
        if value.security || value.auto_security {
            return Err(Error::new(
                "securedProfile",
                "This owner cannot start or convert a protected Elasticsearch cluster",
            ));
        }
        let thresholds = [&value.low, &value.high, &value.flood];
        if thresholds.iter().any(|level| level.is_some()) {
            let mb = |level: &Option<String>| {
                level
                    .as_ref()
                    .and_then(|v| v.strip_suffix("mb"))
                    .and_then(|v| v.parse::<u32>().ok())
                    .filter(|v| *v > 0)
            };
            if !matches!((mb(&value.low),mb(&value.high),mb(&value.flood)), (Some(l),Some(h),Some(f)) if l>=h && h>=f)
            {
                return Err(Error::new(
                    "config",
                    "Provide all three disk watermarks in descending free megabytes (mb)",
                ));
            }
        }
        let name_ok = |s: &str| {
            !s.is_empty()
                && s.len() <= 128
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        };
        if !name_ok(&value.cluster)
            || !name_ok(&value.node)
            || value.http < 1024
            || value.transport < 1024
            || value.http == value.transport
            || value.bind != "127.0.0.1"
            || value.discovery != "single-node"
            || value.ml
            || value.geoip
        {
            return Err(Error::new(
                "config",
                "Use a local single node with two distinct unprivileged loopback ports, simple names, and offline settings",
            ));
        }
        Ok(value)
    }
    pub fn effective(&self, data: &Path, logs: &Path) -> Result<String> {
        let mut yaml = serde_yaml_ng::to_string(self)
            .map_err(|_| Error::new("config", "Could not serialize Elasticsearch settings"))?;
        for (key, path) in [("path.data", data), ("path.logs", logs)] {
            let encoded = serde_json::to_string(&path)
                .map_err(|_| Error::new("path", "Expected a Unicode Elasticsearch path"))?;
            yaml.push_str(&format!("{key}: {encoded}\n"));
        }
        Ok(yaml)
    }
}
pub(super) fn jvm_options(text: &str) -> Result<String> {
    let invalid = || {
        Error::new(
            "config",
            "Use exactly one -Xms, -Xmx and -XX:ActiveProcessorCount option in this local profile; heap sizes use m or g",
        )
    };
    let mut min = None;
    let mut max = None;
    let mut cpus = None;
    for line in text
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
    {
        if let Some(value) = line.strip_prefix("-XX:ActiveProcessorCount=") {
            let n = value
                .parse::<u16>()
                .ok()
                .filter(|n| (1..=64).contains(n))
                .ok_or_else(invalid)?;
            if cpus.replace(n).is_some() {
                return Err(invalid());
            }
            continue;
        }
        let (value, slot) = if let Some(n) = line.strip_prefix("-Xms") {
            (n, &mut min)
        } else if let Some(n) = line.strip_prefix("-Xmx") {
            (n, &mut max)
        } else {
            return Err(invalid());
        };
        let (n, multiplier) = if let Some(n) = value.strip_suffix('m') {
            (n, 1)
        } else if let Some(n) = value.strip_suffix('g') {
            (n, 1024)
        } else {
            return Err(invalid());
        };
        let mb = n
            .parse::<u32>()
            .ok()
            .and_then(|x| x.checked_mul(multiplier))
            .filter(|x| (128..=8192).contains(x))
            .ok_or_else(invalid)?;
        if slot.replace(mb).is_some() {
            return Err(invalid());
        }
    }
    let (min, max, cpus) = (
        min.ok_or_else(invalid)?,
        max.ok_or_else(invalid)?,
        cpus.ok_or_else(invalid)?,
    );
    if min > max {
        return Err(invalid());
    }
    Ok(format!(
        "-Xms{min}m\n-Xmx{max}m\n-XX:ActiveProcessorCount={cpus}\n"
    ))
}
pub(super) fn logging(text: &str) -> Result<String> {
    let invalid = || {
        Error::new(
            "config",
            "Use the local file appender and a supported rootLogger.level in this Elasticsearch profile",
        )
    };
    let mut values = std::collections::BTreeMap::new();
    for line in text
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
    {
        let (k, v) = line.split_once('=').ok_or_else(invalid)?;
        if values.insert(k.trim(), v.trim()).is_some() {
            return Err(invalid());
        }
    }
    let level = values
        .get("rootLogger.level")
        .copied()
        .ok_or_else(invalid)?
        .to_ascii_lowercase();
    if ![
        "off", "fatal", "error", "warn", "info", "debug", "trace", "all",
    ]
    .contains(&level.as_str())
    {
        return Err(invalid());
    }
    for (k, v) in LOG.lines().filter_map(|s| s.split_once('=')) {
        let current = values.remove(k.trim()).ok_or_else(invalid)?;
        if k.trim() != "rootLogger.level" && current != v.trim() {
            return Err(invalid());
        }
    }
    if !values.is_empty() {
        return Err(invalid());
    }
    Ok(LOG.replace(
        "rootLogger.level = info",
        &format!("rootLogger.level = {level}"),
    ))
}
