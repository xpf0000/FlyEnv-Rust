//! Neo4j properties and instance layout derived from the selected installation.
use super::properties;
use flyenv_platform::discovery::version_components;
use flyenv_shared::{Error, Result};
use sha2::{Digest, Sha256};
use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs},
    path::Path,
};

pub(super) fn instance_key(install_dir: &Path) -> Result<String> {
    let value = install_dir
        .to_str()
        .ok_or_else(|| Error::new("path", "Neo4j installation path is not UTF-8"))?;
    Ok(format!("{:x}", Sha256::digest(value.as_bytes()))[..16].to_owned())
}

const RUN_DIRECTORY: &str = "server.directories.run";
const PID_FILE: &str = "internal.server.directories.pid_file";

pub(super) fn validate_launcher_path(path: &Path, version: &str) -> Result<()> {
    let supports_unicode = version_components(version)
        .is_some_and(|version| version.as_slice() >= [2026, 11, 0].as_slice());
    let valid = path.to_str().is_some_and(|value| {
        (supports_unicode || value.is_ascii())
            && !value
                .chars()
                .any(|character| character.is_control() || matches!(character, '\\' | '"'))
    });
    if !valid {
        return Err(Error::new(
            "path",
            format!(
                "Neo4j {version} cannot open this path without changing its characters: {}",
                path.display()
            ),
        ));
    }
    Ok(())
}

pub(super) struct Configuration(Vec<(String, String)>);

impl Configuration {
    pub fn parse(text: &str) -> Result<Self> {
        properties::parse(text).map(Self)
    }

    fn values<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> {
        self.0
            .iter()
            .filter_map(move |(key, value)| (key == name).then_some(value.as_str()))
    }

    pub(super) fn value(&self, name: &str) -> Option<&str> {
        self.0
            .iter()
            .rev()
            .find_map(|(key, value)| (key == name).then_some(value.as_str()))
    }

    pub fn validate_run_directory(&self, pid: &Path) -> Result<()> {
        let run = pid
            .parent()
            .ok_or_else(|| Error::new("path", "Missing Neo4j run directory"))?;
        let mut configured = self.values(RUN_DIRECTORY);
        if configured
            .next()
            .is_none_or(|value| Path::new(value) != run)
            || configured.any(|value| Path::new(value) != run)
            || self
                .values(PID_FILE)
                .any(|value| Path::new(value) != pid && value != "neo4j.pid")
        {
            return Err(Error::new(
                "ownership",
                format!("Configure Neo4j PID storage under {}", run.display()),
            ));
        }
        Ok(())
    }

    pub fn validate_data_paths(&self, version: &str) -> Result<()> {
        for (key, value) in &self.0 {
            if key.starts_with("server.directories.") || key == PID_FILE {
                validate_launcher_path(Path::new(value), version)?;
            }
        }
        Ok(())
    }
}

#[derive(Clone)]
pub(super) struct Ports {
    pub http: Option<Listener>,
    https: Option<Listener>,
    bolt: Option<Listener>,
}

impl Ports {
    pub fn read(config: &Configuration) -> Result<Self> {
        let host = config
            .value("server.default_listen_address")
            .unwrap_or("localhost");
        let listener = |name, default, key, port| -> Result<Option<Listener>> {
            let enabled = config
                .value(name)
                .map_or(default, |value| value.trim().eq_ignore_ascii_case("true"));
            enabled
                .then(|| Listener::resolve(config.value(key), host, port))
                .transpose()
        };
        Ok(Self {
            http: listener(
                "server.http.enabled",
                true,
                "server.http.listen_address",
                7474,
            )?,
            https: listener(
                "server.https.enabled",
                false,
                "server.https.listen_address",
                7473,
            )?,
            bolt: listener(
                "server.bolt.enabled",
                true,
                "server.bolt.listen_address",
                7687,
            )?,
        })
    }

    pub fn enabled(&self) -> impl Iterator<Item = &Listener> {
        [&self.http, &self.https, &self.bolt].into_iter().flatten()
    }
}

#[derive(Clone)]
pub(super) struct Listener {
    pub bind: SocketAddr,
    pub local: Vec<SocketAddr>,
}

impl Listener {
    fn resolve(value: Option<&str>, default_host: &str, default_port: u16) -> Result<Self> {
        let value = value.unwrap_or_default().trim();
        let (host, port) = if value.parse::<IpAddr>().is_ok() || value.ends_with(']') {
            (value, default_port)
        } else if let Some((host, port)) = value.rsplit_once(':') {
            let port = port
                .parse::<u16>()
                .ok()
                .filter(|&port| port != 0)
                .ok_or_else(|| {
                    Error::new("config", format!("Invalid Neo4j listen port: {port}"))
                })?;
            (host, port)
        } else {
            (value, default_port)
        };
        let host = if host.is_empty() {
            default_host.trim()
        } else {
            host
        };
        let host = host
            .strip_prefix('[')
            .and_then(|name| name.strip_suffix(']'))
            .unwrap_or(host);
        let mut addresses = (host, port).to_socket_addrs()?.collect::<Vec<_>>();
        if host.eq_ignore_ascii_case("localhost") {
            addresses.sort_by_key(SocketAddr::is_ipv6);
        }
        let bind = addresses
            .first()
            .copied()
            .ok_or_else(|| Error::new("listen", "Missing Neo4j listen address"))?;
        let local = addresses
            .into_iter()
            .map(|address| match address.ip() {
                IpAddr::V4(ip) if ip.is_unspecified() => {
                    SocketAddr::from((Ipv4Addr::LOCALHOST, port))
                }
                IpAddr::V6(ip) if ip.is_unspecified() => {
                    SocketAddr::from((Ipv6Addr::LOCALHOST, port))
                }
                _ => address,
            })
            .collect();
        Ok(Self { bind, local })
    }
}

pub(super) fn upsert_directories(contents: &str, root: &Path) -> Result<String> {
    let mut text = contents.replace("\r\n", "\n").replace('\r', "\n");
    let current = Configuration::parse(&text)?;
    // Keep an appended property independent of a final continued line.
    let last_line = text.strip_suffix('\n').unwrap_or(&text).rsplit('\n').next();
    let mut continued = last_line.is_some_and(properties::continued_line);
    for directory in ["data", "logs", "import", "plugins", "run"] {
        let name = format!("server.directories.{directory}");
        if current.value(&name).is_some() {
            continue;
        }
        let path = root.join(directory);
        let value = path
            .to_str()
            .filter(|path| !path.contains(['\r', '\n', '\t', '\u{000C}']))
            .ok_or_else(|| Error::new("path", "Invalid Neo4j data path"))?;
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        if continued {
            text.push('\n');
            continued = false;
        }
        text.push_str(&format!("{name}={}\n", value.replace('\\', "\\\\")));
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_authored_values_and_ignores_comments() -> Result<()> {
        let text = "# server.directories.data=other\nserver.directories.logs = logs-used\nserver.http.listen_address=127.0.0.1:9174\n";
        let text = upsert_directories(text, Path::new("/private/tmp/example root"))?;
        assert!(text.contains("server.directories.logs = logs-used\n"));
        assert!(text.contains("server.directories.data=/private/tmp/example root/data\n"));
        assert_eq!(
            Ports::read(&Configuration::parse(&text)?)?
                .http
                .unwrap()
                .bind
                .port(),
            9174
        );
        assert_eq!(upsert_directories(&text, Path::new("/unused"))?, text);
        Ok(())
    }

    #[test]
    fn uses_java_separators_and_escapes_for_runtime_settings() -> Result<()> {
        let root = Path::new("/private/tmp/数据库　🟢");
        let pid = root.join("run/neo4j.pid");
        let text = concat!(
            "! server.http.enabled=true\r\n",
            "server.http.enabled = true\r",
            "server.http.ena\\\r\n\tbled: false\n",
            "server.bolt.listen_address\t : 127.0.0.1:9911\n",
            "server.directories.run : /private/tmp/数据库　\\uD83D\\uDFE2/run\n",
        );
        let edited = upsert_directories(text, root)?;
        assert_eq!(edited.matches(RUN_DIRECTORY).count(), 1);
        let config = Configuration::parse(&edited)?;
        config.validate_run_directory(&pid)?;
        let ports = Ports::read(&config)?;
        assert!(ports.http.is_none());
        assert_eq!(ports.bolt.unwrap().bind.port(), 9911);
        let conflicting = format!(
            "{edited}internal.server.directories.pid_\\u0066ile : /private/tmp/foreign.pid\n"
        );
        let error = Configuration::parse(&conflicting)?
            .validate_run_directory(&pid)
            .unwrap_err();
        assert_eq!(error.code, "ownership");
        Ok(())
    }

    #[test]
    fn appends_directory_settings_after_a_continuation() -> Result<()> {
        let root = Path::new("/private/tmp/example root");
        let text = upsert_directories("legacy.option=test\\", root)?;
        let config = Configuration::parse(&text)?;
        assert_eq!(config.value("legacy.option"), Some("test"));
        config.validate_run_directory(&root.join("run/neo4j.pid"))?;
        Ok(())
    }

    #[test]
    fn resolves_the_inherited_host_and_an_explicit_ipv6_connector() -> Result<()> {
        let config = Configuration::parse(
            "server.default_listen_address=::\nserver.http.listen_address=:9911\nserver.bolt.listen_address=[::1]:9912\n",
        )?;
        let ports = Ports::read(&config)?;
        let http = ports.http.unwrap();
        assert_eq!(http.bind, "[::]:9911".parse().unwrap());
        assert_eq!(http.local, ["[::1]:9911".parse::<SocketAddr>().unwrap()]);
        assert_eq!(ports.bolt.unwrap().bind, "[::1]:9912".parse().unwrap());
        Ok(())
    }

    #[test]
    fn guards_paths_that_older_launchers_rewrite() {
        let unicode = Path::new("/private/tmp/数据库");
        assert!(validate_launcher_path(unicode, "5.26.35").is_err());
        assert!(validate_launcher_path(unicode, "2026.10.0").is_err());
        assert!(validate_launcher_path(unicode, "2026.11.0").is_ok());
        assert!(validate_launcher_path(Path::new("/private/tmp/space dir"), "5.26.35").is_ok());
        assert!(
            validate_launcher_path(Path::new("/private/tmp/quoted\"dir"), "2026.11.0").is_err()
        );
    }
}
