//! Only the ten flat keys managed by FlyEnv are rewritten. Keep other lines
//! verbatim and compare the complete parsed document before publishing it.
use flyenv_shared::{Error, Result};
use regex::Regex;
use serde_yaml_ng::{Mapping, Value};
use std::sync::LazyLock;

const NODE: &str = "plugins.security.nodes_dn";
const ADMIN: &str = "plugins.security.authcz.admin_dn";
const MARKER: &str = "# FlyEnv local TLS";

fn flat() -> Error {
    Error::new(
        "tlsFlatConfigRequired",
        "Local TLS requires flat plugins.security.* YAML settings",
    )
}

fn parse(input: &str) -> Result<Mapping> {
    match serde_yaml_ng::from_str(input).map_err(|_| flat())? {
        Value::Null => Ok(Mapping::new()),
        Value::Mapping(m) => Ok(m),
        _ => Err(flat()),
    }
}

fn identities(root: &Mapping, key: &str, dn: &str) -> Result<Value> {
    let invalid = || {
        Error::new(
            "tlsIdentityInvalid",
            format!("{key} must be a list of strings"),
        )
    };
    let mut result = Vec::new();
    if let Some(value) = root.get(key) {
        for entry in value.as_sequence().ok_or_else(invalid)? {
            if !entry.is_string() {
                return Err(invalid());
            }
            if !result.contains(entry) {
                result.push(entry.clone());
            }
        }
    }
    let dn = Value::from(dn);
    if !result.contains(&dn) {
        result.push(dn);
    }
    Ok(Value::Sequence(result))
}

pub(super) fn update(input: &str, folder: &str, node: &str, admin: &str) -> Result<String> {
    static CUSTOM: LazyLock<Option<Regex>> = LazyLock::new(|| {
        Regex::new(
        r"^plugins\.security\.ssl\.((transport|http)\.(key|trust)store|transport\.(server|client)\.)"
    ).ok()
    });
    static FIELD: LazyLock<Option<Regex>> =
        LazyLock::new(|| Regex::new(r#"^(?:["']([^"']+)["']|([A-Za-z_][\w.]*))\s*:"#).ok());

    // Recover security lines muted by development mode before merging the new
    // generation. A duplicate key fails parsing and leaves the source intact.
    let restored = crate::security::change(input, false);
    let input = restored.as_str();
    let mut expected = parse(input)?;
    for (key, value) in &expected {
        let key = key.as_str().ok_or_else(flat)?;
        if (key == "plugins" && value.get("security").is_some())
            || (key.starts_with("plugins.security") && value.is_mapping())
        {
            return Err(flat());
        }
        if CUSTOM.as_ref().ok_or_else(flat)?.is_match(key) {
            return Err(Error::new(
                "tlsCustomConfig",
                "Configure key stores or split transport TLS manually",
            ));
        }
    }
    let path = |name: &str| Value::from(format!("{folder}/{name}"));
    let settings = [
        ("plugins.security.disabled", Value::Bool(false)),
        (
            "plugins.security.ssl.transport.pemcert_filepath",
            path("node.pem"),
        ),
        (
            "plugins.security.ssl.transport.pemkey_filepath",
            path("node-key.pem"),
        ),
        (
            "plugins.security.ssl.transport.pemtrustedcas_filepath",
            path("root-ca.pem"),
        ),
        ("plugins.security.ssl.http.enabled", Value::Bool(true)),
        (
            "plugins.security.ssl.http.pemcert_filepath",
            path("node.pem"),
        ),
        (
            "plugins.security.ssl.http.pemkey_filepath",
            path("node-key.pem"),
        ),
        (
            "plugins.security.ssl.http.pemtrustedcas_filepath",
            path("root-ca.pem"),
        ),
        (NODE, identities(&expected, NODE, node)?),
        (ADMIN, identities(&expected, ADMIN, admin)?),
    ];

    let mut lines = Vec::new();
    let mut skip = false;
    for line in input.lines() {
        if line.trim() == MARKER {
            continue;
        }
        if let Some(captures) = FIELD.as_ref().ok_or_else(flat)?.captures(line) {
            let key = captures
                .get(1)
                .or_else(|| captures.get(2))
                .ok_or_else(flat)?
                .as_str();
            skip = settings.iter().any(|(name, _)| *name == key);
        }
        if !skip || line.trim().is_empty() || line.trim_start().starts_with('#') {
            lines.push(line);
        }
    }
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
    lines.extend(["", MARKER]);
    let mut updated = lines.join("\n") + "\n";
    for (key, value) in settings {
        let json = serde_json::to_string(&value).map_err(|_| flat())?;
        updated.push_str(&format!("{key}: {json}\n"));
        expected.insert(Value::from(key), value);
    }
    if parse(&updated)? != expected {
        return Err(flat());
    }
    Ok(updated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_unrelated_settings_and_prior_identities() -> Result<()> {
        let original = "# my cluster\ncluster.name: custom\nplugins.security.disabled: true\nplugins.security.nodes_dn:\n  - \"CN=old\"\n  - \"CN=old\"\nplugins.security.authcz.admin_dn: [\"CN=admin\"]\n'plugins.security.ssl.http.pemcert_filepath': old.pem\n# retained comment\nhttp.port: 19200\n";
        let updated = update(original, "flyenv-tls/test", "CN=new-node", "CN=new-admin")?;
        let config = parse(&updated)?;
        assert_eq!(config["cluster.name"], "custom");
        assert_eq!(config["http.port"], 19200);
        assert_eq!(config["plugins.security.disabled"], false);
        assert_eq!(
            config[NODE],
            Value::Sequence(vec!["CN=old".into(), "CN=new-node".into()])
        );
        assert_eq!(
            config[ADMIN],
            Value::Sequence(vec!["CN=admin".into(), "CN=new-admin".into()])
        );
        assert!(!config.contains_key("plugins.security.allow_default_init_securityindex"));
        assert_eq!(
            config["plugins.security.ssl.http.pemcert_filepath"],
            "flyenv-tls/test/node.pem"
        );
        assert!(updated.contains("# retained comment"));
        assert_eq!(
            update(&updated, "flyenv-tls/test", "CN=new-node", "CN=new-admin")?,
            updated
        );
        Ok(())
    }

    #[test]
    fn renewal_after_development_mode_keeps_one_identity_list() -> Result<()> {
        let first = update("cluster.name: mine", "first", "CN=node", "CN=admin")?;
        let muted = crate::security::change(&first, true);
        let next = update(&muted, "second", "CN=new", "CN=admin")?;
        let restored = crate::security::change(&crate::security::change(&next, true), false);
        let config = parse(&restored)?;
        assert_eq!(
            config[NODE],
            Value::Sequence(vec!["CN=node".into(), "CN=new".into()])
        );
        assert_eq!(
            config["plugins.security.ssl.http.pemcert_filepath"],
            "second/node.pem"
        );
        assert!(!restored.contains("first/"));
        Ok(())
    }

    #[test]
    fn rejects_custom_or_unrepresentable_security_settings() {
        for input in [
            "plugins:\n  security:\n    disabled: true",
            "plugins.security:\n  disabled: true",
            "plugins.security.ssl.transport.keystore_filepath: a.jks",
            "plugins.security.ssl.http.truststore_type: JKS",
            "plugins.security.ssl.transport.client.pemkey_filepath: custom.key",
            "plugins.security.nodes_dn: invalid",
            "plugins.security.authcz.admin_dn: [0]",
            "plugins.security.nodes_dn: []\nplugins.security.nodes_dn: []",
            "plugins.security.nodes_dn: [",
        ] {
            assert!(update(input, "test", "node", "admin").is_err(), "{input}");
        }
    }
}
