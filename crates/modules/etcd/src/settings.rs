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
listen-client-urls: "http://0.0.0.0:2379"
listen-peer-urls: "http://0.0.0.0:2380"
advertise-client-urls: "http://127.0.0.1:2379"
initial-advertise-peer-urls: "http://127.0.0.1:2380"
log-level: "info"
log-outputs: ["stdout"]"#;
pub(super) struct Settings {
    pub api: u16,
    pub peer: u16,
    pub yaml: String,
    pub legacy: Option<PathBuf>,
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
        let mut config: Self = serde_yaml_ng::from_str(text).map_err(|e| {
            Error::new(
                "config",
                format!("Invalid or unsupported single-member etcd YAML: {e}"),
            )
        })?;
        // Original generated YAML uses wildcard listeners and advertises loopback.
        // Keep its bytes intact on disk, restricting only the supervised invocation.
        for url in [&mut config.listen_client_urls, &mut config.listen_peer_urls] {
            if let Some(port) = url.strip_prefix("http://0.0.0.0:") {
                *url = format!("http://127.0.0.1:{port}");
            }
        }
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
#[cfg(test)]
fn validate(text: &str) -> Result<()> {
    Config::parse(text).map(|_| ())
}
pub(super) fn effective(
    text: &str,
    bin: &Path,
    profile: &Path,
    desktop_bin: Option<&Path>,
) -> Result<Settings> {
    let mut config = Config::parse(text)?;
    let install = bin
        .parent()
        .ok_or_else(|| Error::new("selection", "Missing installation directory"))?;
    let old = install.join(format!("{}.etcd", config.name));
    let legacy = if config.data_dir.is_none() && (old.is_symlink() || old.try_exists()?) {
        if desktop_bin != Some(bin) || config.wal_dir.is_some() {
            return Err(legacy::unverified(&old));
        }
        // The original cwd was the executable directory. Leave wal-dir
        // absent so etcd continues using this member's own member/wal.
        config.data_dir = Some(old.clone());
        Some(old)
    } else {
        for (field, value, expected) in [
            ("data-dir", &mut config.data_dir, profile.join("data")),
            ("wal-dir", &mut config.wal_dir, profile.join("wal")),
        ] {
            if let Some(raw) = value {
                let target = install.join(raw);
                if target != expected {
                    return Err(Error::new(
                        "outsideRoot",
                        format!(
                            "etcd {field} resolves to {} outside the managed location {}",
                            target.display(),
                            expected.display()
                        ),
                    ));
                }
            }
            *value = Some(expected);
        }
        None
    };
    config.initial_cluster = Some(format!("{}={}", config.name, config.listen_peer_urls));
    Ok(Settings {
        legacy,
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
            "{DEFAULT}\ndata-dir: '{}' # assigned store\nwal-dir: '{}'\n",
            profile.join("data").display(),
            profile.join("wal").display()
        );
        let config: Config =
            serde_yaml_ng::from_str(&effective(&yaml, &bin, &profile, None).unwrap().yaml).unwrap();
        assert_eq!(config.data_dir.as_ref(), Some(&profile.join("data")));
        assert_eq!(config.wal_dir.as_ref(), Some(&profile.join("wal")));
        for (field, path) in [("data-dir", "../prior DB"), ("wal-dir", "separate WAL")] {
            let error = effective(
                &format!("{DEFAULT}\n{field}: '{path}' # legacy\n"),
                &bin,
                &profile,
                None,
            )
            .err()
            .unwrap();
            assert!(error.message.contains(install.join(path).to_str().unwrap()));
        }
        let legacy = install.join("etcd-flyenv-test.etcd");
        fs::create_dir(&legacy).unwrap();
        assert!(
            effective(DEFAULT, &bin, &profile, None)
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
            format!("{DEFAULT}\ninitial-cluster: 'foreign=http://127.0.0.1:2380'"),
            format!("{DEFAULT}\ndiscovery: http://127.0.0.1:3900"),
            format!("{DEFAULT}\ndata-dir: [not,a,path]"),
            format!("{DEFAULT}\nname: duplicate"),
        ] {
            assert!(validate(&text).is_err(), "{text}");
        }
    }
}
