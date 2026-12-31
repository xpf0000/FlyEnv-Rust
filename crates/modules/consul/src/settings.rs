use flyenv_shared::{Error, Result};
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub(super) fn port_number(value: &Value) -> Option<u16> {
    let n = value
        .as_f64()
        .or_else(|| value.as_str()?.trim().parse::<f64>().ok())?;
    (n.fract() == 0. && (1.0..=65535.0).contains(&n)).then_some(n as u16)
}
pub(super) struct Settings {
    pub config: String,
    pub tcp: BTreeSet<u16>,
    pub udp: BTreeSet<u16>,
    pub http: u16,
    pub server: u16,
}

fn invalid(description: &str) -> Error {
    Error::new(
        "config",
        format!("Invalid local Consul configuration: {description}"),
    )
}
pub(super) fn validated(text: &str) -> Result<Settings> {
    let mut doc: Value = serde_json::from_str(text).map_err(|e| Error::new("config", e))?;
    let object = doc
        .as_object()
        .ok_or_else(|| invalid("expected a JSON object"))?;
    // Never import executable checks, remote joins, file locations or templated addresses.
    for key in object.keys() {
        #[cfg(windows)]
        if key == "raft_logstore" && doc[key] == json!({"backend": "boltdb"}) {
            continue;
        }
        if !matches!(
            key.as_str(),
            "server"
                | "bootstrap_expect"
                | "client_addr"
                | "bind_addr"
                | "ui_config"
                | "ports"
                | "disable_update_check"
                | "skip_leave_on_interrupt"
                | "leave_on_terminate"
                | "log_level"
                | "log_json"
                | "node_name"
                | "datacenter"
                | "log_rotate_bytes"
                | "log_rotate_duration"
                | "log_rotate_max_files"
        ) {
            return Err(invalid(&format!("unsupported field {key}")));
        }
    }
    if doc["server"] != true || doc["bootstrap_expect"] != 1 {
        return Err(invalid(
            "a single server with bootstrap_expect 1 is required",
        ));
    }
    for key in ["client_addr", "bind_addr"] {
        if let Some(value) = doc.get(key)
            && value != "127.0.0.1"
        {
            return Err(invalid("only a loopback address is supported"));
        }
    }
    if let Some(ui) = doc.get("ui_config")
        && !ui
            .as_object()
            .is_some_and(|o| o.keys().all(|k| k == "enabled") && ui["enabled"].is_boolean())
    {
        return Err(invalid("expected ui_config.enabled"));
    }
    for key in [
        "disable_update_check",
        "skip_leave_on_interrupt",
        "leave_on_terminate",
        "log_json",
    ] {
        if let Some(v) = doc.get(key)
            && !v.is_boolean()
        {
            return Err(invalid(key));
        }
    }
    for key in [
        "node_name",
        "datacenter",
        "log_level",
        "log_rotate_duration",
    ] {
        if let Some(v) = doc.get(key)
            && !v.is_string()
        {
            return Err(invalid(key));
        }
    }
    for key in ["log_rotate_bytes", "log_rotate_max_files"] {
        if let Some(v) = doc.get(key)
            && v.as_u64().is_none()
        {
            return Err(invalid(key));
        }
    }
    if let Some(ports) = doc.get("ports")
        && !ports.as_object().is_some_and(|o| {
            o.keys().all(|k| {
                matches!(
                    k.as_str(),
                    "http"
                        | "server"
                        | "serf_lan"
                        | "serf_wan"
                        | "dns"
                        | "grpc"
                        | "grpc_tls"
                        | "https"
                )
            })
        })
    {
        return Err(invalid("unrecognized ports entry"));
    }
    doc["disable_update_check"] = json!(true);
    let mut tcp = BTreeSet::new();
    let mut udp = BTreeSet::new();
    let mut port = |key: &str, default: u16, is_udp: bool| -> Result<u16> {
        let value = &doc["ports"][key];
        if default == 0 && (value.is_null() || value == -1) {
            doc["ports"][key] = json!(-1);
            return Ok(0);
        }
        let p = if value.is_null() {
            default
        } else {
            port_number(value).ok_or_else(|| invalid(key))?
        };
        if p < 1024 || !tcp.insert(p) {
            return Err(invalid("use distinct, non-privileged listener ports"));
        }
        if is_udp {
            udp.insert(p);
        }
        doc["ports"][key] = json!(p);
        Ok(p)
    };
    let http = port("http", 8500, false)?;
    let server = port("server", 8300, false)?;
    port("serf_lan", 8301, true)?;
    port("serf_wan", 8302, true)?;
    port("dns", 8600, true)?;
    port("grpc", 0, false)?;
    port("grpc_tls", 0, false)?;
    port("https", 0, false)?;
    Ok(Settings {
        http,
        server,
        tcp,
        udp,
        config: doc.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_external_addresses_privileged_or_overlapping_ports_and_scripts() {
        for field in [
            json!({"bind_addr":"0.0.0.0"}),
            json!({"ports":{"http":80}}),
            json!({"ports":{"http":8300}}),
            json!({"ports":{"dns":65536}}),
            json!({"check":{"args":["/bin/sh"]}}),
            json!({"data_dir":"/tmp/data"}),
            json!({"retry_join":["remote"]}),
        ] {
            let mut base = json!({"server":true,"bootstrap_expect":1});
            base.as_object_mut()
                .unwrap()
                .extend(field.as_object().unwrap().clone());
            assert!(validated(&base.to_string()).is_err(), "{base}");
        }
        let settings = validated(r#"{"server":true,"bootstrap_expect":1}"#).unwrap();
        assert_eq!(settings.http, 8500);
        assert_eq!(settings.udp.len(), 3);
    }
}
