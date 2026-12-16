use super::*;
use serde_yaml_ng::{Mapping, Value};

fn malformed() -> Error {
    Error::new(
        "dashboardsBackendPortInvalid",
        "Invalid OpenSearch configuration or HTTP port",
    )
}

pub(super) fn backend(text: &str) -> Result<u16> {
    let cfg: Value = serde_yaml_ng::from_str(text).map_err(|_| malformed())?;
    if !cfg.is_mapping() && !cfg.is_null() {
        return Err(malformed());
    }
    let disabled =
        cfg["plugins.security.disabled"] == true || cfg["plugins"]["security"]["disabled"] == true;
    let tls = cfg["plugins.security.ssl.http.enabled"] == true
        || cfg["plugins"]["security"]["ssl"]["http"]["enabled"] == true;
    if !disabled && tls {
        return Err(Error::new(
            "dashboardsTlsUnsupported",
            "Dashboards does not support an HTTPS backend",
        ));
    }
    let raw = cfg["http"].get("port").or_else(|| cfg.get("http.port"));
    let port = match raw {
        None | Some(Value::Null) => return Ok(9200),
        Some(Value::Number(n)) => n.as_u64().and_then(|n| u16::try_from(n).ok()),
        Some(Value::String(s)) => s.split('-').next().and_then(|n| n.trim().parse().ok()),
        _ => None,
    };
    port.filter(|p| *p > 0).ok_or_else(malformed)
}

pub(super) fn build(text: &str, dir: &Path, port: u16, backend: u16) -> Result<String> {
    let bad = || Error::new("dashboardsConfig", "Invalid Dashboards configuration");
    let mut config: Mapping = serde_yaml_ng::from_str::<Option<Mapping>>(text)
        .map_err(|_| bad())?
        .unwrap_or_default();
    // Accept both dotted YAML and nested mappings. Remove whole subtrees,
    // including multiline lists, without swallowing adjacent user settings.
    let sections: &[(&str, &[&str])] = &[
        ("server", &["host", "port"]),
        ("opensearch", &["hosts", "ssl"]),
        ("path", &["data", "logs"]),
        ("logging", &["dest"]),
    ];
    for (group, keys) in sections {
        let conflict = |key: &str| {
            keys.iter().any(|k| {
                key == *k
                    || key
                        .strip_prefix(*k)
                        .is_some_and(|rest| rest.starts_with('.'))
            })
        };
        if let Some(section) = config.get_mut(*group) {
            let nested = section.as_mapping_mut().ok_or_else(bad)?;
            nested.retain(|key, _| !key.as_str().is_some_and(conflict));
            if nested.is_empty() {
                config.remove(*group);
            }
        }
        let prefix = format!("{group}.");
        config.retain(|key, _| {
            !key.as_str()
                .and_then(|s| s.strip_prefix(&prefix))
                .is_some_and(conflict)
        });
    }
    config.retain(|key, _| {
        !key.as_str()
            .is_some_and(|s| s == "opensearch_security" || s.starts_with("opensearch_security."))
    });
    // Keep the original layout for the plugin's usual dotted settings. Only
    // normalize when multiline or nested replacements change the parsed tree.
    let mut out = String::new();
    for line in text.lines() {
        let remove = line.split_once(':').is_some_and(|(name, _)| {
            let key = name.trim_end();
            matches!(
                key,
                "server.host"
                    | "server.port"
                    | "opensearch.hosts"
                    | "path.data"
                    | "path.logs"
                    | "logging.dest"
                    | "opensearch_security"
                    | "opensearch.ssl"
            ) || key.starts_with("opensearch_security.")
                || key.starts_with("opensearch.ssl.")
        });
        if !remove {
            out.push_str(line);
            out.push('\n');
        }
    }
    if !serde_yaml_ng::from_str::<Option<Mapping>>(&out)
        .is_ok_and(|value| value.unwrap_or_default() == config)
    {
        out.clear();
        for line in text
            .lines()
            .filter(|line| line.trim_start().starts_with('#'))
        {
            out.push_str(line);
            out.push('\n');
        }
        if !config.is_empty() {
            out.push_str(&serde_yaml_ng::to_string(&config).map_err(|_| bad())?);
        }
    }
    let data = serde_json::to_string(&dir.join("data")).map_err(|_| bad())?;
    let log = serde_json::to_string(&dir.join("logs/dashboards.log")).map_err(|_| bad())?;
    out.push_str(&format!("server.host: \"127.0.0.1\"\nserver.port: {port}\nopensearch.hosts: [\"http://127.0.0.1:{backend}\"]\npath.data: {data}\nlogging.dest: {log}\n"));
    let _: Mapping = serde_yaml_ng::from_str(&out).map_err(|_| bad())?;
    Ok(out)
}
