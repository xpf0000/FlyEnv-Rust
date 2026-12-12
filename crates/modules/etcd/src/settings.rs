use super::*;
use serde::{Deserialize, Serialize};

/// Only options verified for one local member can reach the actual server.
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct Config {
    name: String,
    listen_client_urls: String,
    listen_peer_urls: String,
    advertise_client_urls: String,
    initial_advertise_peer_urls: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    initial_cluster: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    data_dir: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wal_dir: Option<PathBuf>,
    log_level: String,
    log_outputs: Vec<String>,
}
pub(super) const DEFAULT: &str = r#"name: "etcd-flyenv-test"
listen-client-urls: "http://127.0.0.1:2379"
listen-peer-urls: "http://127.0.0.1:2380"
advertise-client-urls: "http://127.0.0.1:2379"
initial-advertise-peer-urls: "http://127.0.0.1:2380"
log-level: "info"
log-outputs: ["stdout"]
# FlyEnv assigns a private data directory and WAL to each verified release.
"#;
pub(super) struct Settings {
    pub api: u16,
    pub peer: u16,
    pub yaml: String,
}
fn port(url: &str) -> Result<u16> {
    url.strip_prefix("http://127.0.0.1:")
        .and_then(|p| p.parse::<u16>().ok())
        .filter(|p| *p >= 1024 && url == format!("http://127.0.0.1:{p}"))
        .ok_or_else(|| {
            Error::new(
                "listen",
                "Expected a single unprivileged http://127.0.0.1:port URL",
            )
        })
}
impl Config {
    fn parse(text: &str) -> Result<Self> {
        let config: Self = serde_yaml_ng::from_str(text).map_err(|e| {
            Error::new(
                "config",
                format!("Invalid or unsupported single-member etcd YAML: {e}"),
            )
        })?;
        let client = port(&config.listen_client_urls)?;
        let peer = port(&config.listen_peer_urls)?;
        if client == peer
            || config.listen_client_urls != config.advertise_client_urls
            || config.listen_peer_urls != config.initial_advertise_peer_urls
        {
            return Err(Error::new(
                "listen",
                "Client and peer require separate matching listen/advertise addresses",
            ));
        }
        if config.name.is_empty()
            || !config
                .name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
            || config.name == "."
            || config.name == ".."
        {
            return Err(Error::new("config", "Invalid etcd member name"));
        }
        let member = format!("{}={}", config.name, config.listen_peer_urls);
        if config
            .initial_cluster
            .as_ref()
            .is_some_and(|v| v != &member)
        {
            return Err(Error::new(
                "config",
                "Only a single local etcd member is supported",
            ));
        }
        if !matches!(
            config.log_level.as_str(),
            "debug" | "info" | "warn" | "error" | "panic" | "fatal"
        ) || config.log_outputs.is_empty()
            || !config
                .log_outputs
                .iter()
                .all(|l| matches!(l.as_str(), "stdout" | "stderr"))
        {
            return Err(Error::new(
                "config",
                "Use a supported etcd log level and stdout or stderr",
            ));
        }
        Ok(config)
    }
}
pub(super) fn validate(text: &str) -> Result<()> {
    Config::parse(text).map(|_| ())
}
pub(super) fn effective(text: &str, bin: &Path, profile: &Path) -> Result<Settings> {
    let mut config = Config::parse(text)?;
    let install = bin
        .parent()
        .ok_or_else(|| Error::new("selection", "Missing installation directory"))?;
    for (field, value, expected) in [
        ("data-dir", &mut config.data_dir, profile.join("data")),
        ("wal-dir", &mut config.wal_dir, profile.join("wal")),
    ] {
        if let Some(raw) = value {
            let old = install.join(raw);
            if old != expected {
                return Err(Error::new(
                    "outsideRoot",
                    format!(
                        "etcd {field} resolves to {}. Existing members require explicit import; the managed destination is {}",
                        old.display(),
                        expected.display()
                    ),
                ));
            }
        } else if field == "data-dir" {
            let old = install.join(format!("{}.etcd", config.name));
            if old.try_exists()? {
                return Err(Error::new(
                    "ownership",
                    format!(
                        "Existing etcd member at {} requires explicit import",
                        old.display()
                    ),
                ));
            }
        }
        *value = Some(expected);
    }
    config.initial_cluster = Some(format!("{}={}", config.name, config.listen_peer_urls));
    Ok(Settings {
        api: port(&config.listen_client_urls)?,
        peer: port(&config.listen_peer_urls)?,
        yaml: serde_yaml_ng::to_string(&config).map_err(|e| Error::new("config", e))?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_local_member_preserves_yaml_values_and_reports_legacy_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let install = root.join("separate installation");
        fs::create_dir(&install).unwrap();
        let bin = install.join("etcd");
        let profile = root.join("app data").join("profiles/3.6.14");
        let yaml = format!(
            "{DEFAULT}data-dir: '{}' # assigned store\nwal-dir: '{}'\n",
            profile.join("data").display(),
            profile.join("wal").display()
        );
        let config: Config =
            serde_yaml_ng::from_str(&effective(&yaml, &bin, &profile).unwrap().yaml).unwrap();
        assert_eq!(config.data_dir.as_ref(), Some(&profile.join("data")));
        assert_eq!(config.wal_dir.as_ref(), Some(&profile.join("wal")));
        for (field, path) in [("data-dir", "../prior DB"), ("wal-dir", "separate WAL")] {
            let error = effective(
                &format!("{DEFAULT}{field}: '{path}' # legacy\n"),
                &bin,
                &profile,
            )
            .err()
            .unwrap();
            assert!(error.message.contains(install.join(path).to_str().unwrap()));
        }
        let legacy = install.join("etcd-flyenv-test.etcd");
        fs::create_dir(&legacy).unwrap();
        assert!(
            effective(DEFAULT, &bin, &profile)
                .err()
                .unwrap()
                .message
                .contains(legacy.to_str().unwrap())
        );
        assert!(fs::read_dir(legacy).unwrap().next().is_none());
    }
    #[test]
    fn invalid_listener_topology_external_outputs_and_bad_yaml_are_rejected() {
        for text in [
            DEFAULT.replace("127.0.0.1", "0.0.0.0"),
            DEFAULT.replace("2380", "2379"),
            DEFAULT.replace("127.0.0.1:2379", "localhost:2379"),
            DEFAULT.replace("127.0.0.1:2380", "127.0.0.1:80"),
            DEFAULT.replace("[\"stdout\"]", "[\"/tmp/external.log\"]"),
            DEFAULT.replace("\"info\"", "invalid"),
            format!("{DEFAULT}initial-cluster: 'foreign=http://127.0.0.1:2380'"),
            format!("{DEFAULT}discovery: http://127.0.0.1:3900"),
            format!("{DEFAULT}data-dir: [not,a,path]"),
            format!("{DEFAULT}name: duplicate"),
        ] {
            assert!(validate(&text).is_err(), "{text}");
        }
    }
}
