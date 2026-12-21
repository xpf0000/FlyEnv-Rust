//! Validate the effective single-node paths and port reservations before an old process exits.
use super::*;
use serde_yaml_ng::Value;
pub(super) struct Settings {
    pub cluster: bool,
    pub revision: String,
    pub host: Option<std::net::Ipv4Addr>,
    pub http: u16,
    pub tcp: Vec<u16>,
    pub secrets: Vec<String>,
}
fn port(value: Option<&Value>, fallback: u16) -> Result<u16> {
    let Some(v) = value else { return Ok(fallback) };
    v.as_u64()
        .and_then(|n| u16::try_from(n).ok())
        .or_else(|| v.as_str()?.parse().ok())
        .filter(|p| *p > 0)
        .ok_or_else(|| Error::new("config", "Invalid Qdrant port"))
}
// Qdrant expands dotted keys. Require canonical lower-case names on the
// sections we inspect to avoid ambiguous overrides across versions.
fn require_plain_keys(section: &Value) -> Result<()> {
    if let Some(map) = section.as_mapping()
        && map.keys().any(|key| {
            !key.as_str().is_some_and(|s| {
                !s.is_empty()
                    && s.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            })
        })
    {
        return Err(Error::new(
            "config",
            "Use lowercase nested Qdrant settings instead of compound keys",
        ));
    }
    Ok(())
}
fn layout(root: &Path, value: &Value) -> Result<()> {
    let storage = &value["storage"];
    for (field, name) in [("storage_path", "storage"), ("snapshots_path", "snapshots")] {
        if let Some(v) = storage.get(field) {
            let p = v
                .as_str()
                .map(Path::new)
                .ok_or_else(|| Error::new("config", "Invalid Qdrant data directory"))?;
            if p != Path::new(name) && p != Path::new(&format!("./{name}")) && p != root.join(name)
            {
                return Err(Error::new(
                    "ownership",
                    "Cannot verify this custom Qdrant data directory",
                ));
            }
        }
    }
    if !storage["temp_path"].is_null()
        || storage["snapshots_config"]["snapshots_storage"]
            .as_str()
            .is_some_and(|s| s != "local")
    {
        return Err(Error::new(
            "ownership",
            "Cannot verify the Qdrant temporary or snapshot destination",
        ));
    }
    Ok(())
}
pub(super) fn read(bin: &Path) -> Result<Settings> {
    let root = installation_dir(bin)?;
    let doc = document::config(bin)?;
    // Without a --config-path override these extra files can supersede config.yaml.
    for e in fs::read_dir(root.join("config"))? {
        let p = e?.path();
        if p.file_stem().and_then(|s| s.to_str()).is_some_and(|stem| {
            ["local", "development", "production"]
                .iter()
                .any(|name| stem.eq_ignore_ascii_case(name))
        }) {
            return Err(Error::new(
                "config",
                "Cannot verify layered Qdrant configuration",
            ));
        }
    }
    let yaml: Value = serde_yaml_ng::from_str(&doc.text).map_err(|e| {
        let line = e.location().map_or(0, |l| l.line());
        Error::new("config", format!("Invalid Qdrant YAML at line {line}"))
    })?;
    if !yaml.is_mapping() {
        return Err(Error::new("config", "Expected Qdrant YAML settings"));
    }
    for section in [
        &yaml,
        &yaml["storage"],
        &yaml["storage"]["snapshots_config"],
        &yaml["service"],
        &yaml["cluster"],
    ] {
        require_plain_keys(section)?;
    }
    layout(root, &yaml)?;
    let service = &yaml["service"];
    let http = port(service.get("http_port"), 6333)?;
    let mut tcp = vec![http];
    if !service.get("grpc_port").is_some_and(Value::is_null) {
        let grpc = port(service.get("grpc_port"), 6334)?;
        if http == grpc {
            return Err(Error::new("config", "Qdrant requires a separate gRPC port"));
        }
        tcp.push(grpc);
    }
    let secrets = ["api_key", "read_only_api_key"]
        .iter()
        .filter_map(|k| service[*k].as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    Ok(Settings {
        cluster: yaml["cluster"]
            .get("enabled")
            .is_some_and(|v| v.as_bool() != Some(false)),
        revision: doc.revision,
        host: service["host"].as_str().and_then(|s| s.parse().ok()),
        http,
        tcp,
        secrets,
    })
}
