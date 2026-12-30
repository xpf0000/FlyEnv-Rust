//! Values from the module-level ZincSearch environment file.
use flyenv_shared::{Error, Result};
use std::{
    collections::BTreeMap,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs},
    path::{Path, PathBuf},
};

const DATA: &str = "ZINC_DATA_PATH";
const HOST: &str = "ZINC_SERVER_ADDRESS";
const PORT: &str = "ZINC_SERVER_PORT";

pub(super) struct Settings {
    pub environment: BTreeMap<String, String>,
    pub data: PathBuf,
    pub bind: SocketAddr,
    pub connect: SocketAddr,
    host: String,
    pub tls: bool,
}

impl Settings {
    // Re-read the renderer's two keys without resolving any newly edited
    // hostname. Only use the endpoint verified at service start.
    pub fn web_address(&self, text: &str) -> Option<SocketAddr> {
        let mut values = parse(text);
        default(&mut values, HOST, "127.0.0.1");
        default(&mut values, PORT, "4080");
        let host = values[HOST].as_str();
        if values[PORT].parse::<u16>().ok()? != self.connect.port() || host != self.host {
            return None;
        }
        if matches!(host, "0.0.0.0" | "::") {
            return Some(SocketAddr::from((Ipv4Addr::LOCALHOST, self.connect.port())));
        }
        Some(self.connect)
    }

    pub fn read(text: &str, root: &Path) -> Result<Self> {
        let mut environment = parse(text);
        default(&mut environment, "ZINC_FIRST_ADMIN_USER", "admin");
        default(&mut environment, "ZINC_FIRST_ADMIN_PASSWORD", "admin");
        default(&mut environment, HOST, "127.0.0.1");
        default(&mut environment, PORT, "4080");

        let port = environment[PORT]
            .parse::<u16>()
            .ok()
            .filter(|&port| port != 0)
            .ok_or_else(|| Error::new("config", "Invalid ZincSearch listener port"))?;
        let source = environment[HOST].clone();
        let host = source.as_str();
        let host = host
            .strip_prefix('[')
            .and_then(|name| name.strip_suffix(']'))
            .unwrap_or(host);
        let bind = (host, port)
            .to_socket_addrs()?
            .next()
            .ok_or_else(|| Error::new("config", "Missing ZincSearch listen address"))?;
        // The upstream Go versions concatenate host and port. Supply the exact
        // resolved native address and keep brackets around IPv6 literals.
        environment.insert(
            HOST.into(),
            match bind.ip() {
                IpAddr::V4(ip) => ip.to_string(),
                IpAddr::V6(ip) => format!("[{ip}]"),
            },
        );
        environment.insert(PORT.into(), port.to_string());
        let connect = match bind.ip() {
            IpAddr::V4(ip) if ip.is_unspecified() => SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
            IpAddr::V6(ip) if ip.is_unspecified() => SocketAddr::from((Ipv6Addr::LOCALHOST, port)),
            _ => bind,
        };
        let data = environment
            .get(DATA)
            .filter(|path| !path.is_empty())
            .map_or_else(|| root.join("data"), |path| root.join(path));
        let tls = [
            "ZINC_SERVER_TLS_CERTIFICATE_FILE",
            "ZINC_SERVER_TLS_KEY_FILE",
        ]
        .into_iter()
        .all(|name| environment.get(name).is_some_and(|value| !value.is_empty()));
        Ok(Self {
            tls,
            environment,
            data,
            bind,
            connect,
            host: source,
        })
    }
}

fn default(env: &mut BTreeMap<String, String>, key: &str, value: &str) {
    let property = env.entry(key.to_owned()).or_default();
    if property.is_empty() {
        value.clone_into(property);
    }
}

fn parse(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .filter_map(|(key, value)| {
            let key = key.trim();
            // Configuration carries ZincSearch settings, through a clear child
            // environment. Loader and shell variables belong to FlyEnv.
            if (!key.starts_with("ZINC_") && key != "GIN_MODE")
                || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            {
                return None;
            }
            let value = value.trim();
            let value = value.strip_prefix(['"', '\'']).unwrap_or(value);
            let value = value.strip_suffix(['"', '\'']).unwrap_or(value);
            Some((key.to_owned(), value.to_owned()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_original_env_precedence_and_limits_child_environment() -> Result<()> {
        let settings = Settings::read(
            "# Comment\nZINC_SERVER_ADDRESS = ''\nZINC_SERVER_PORT = 4190\n ZINC_FIRST_ADMIN_PASSWORD = old\nZINC_FIRST_ADMIN_PASSWORD='a=b#c\"\nDYLD_LIBRARY_PATH=/tmp/test\n",
            Path::new("/private/tmp/example"),
        )?;
        assert_eq!(settings.bind, "127.0.0.1:4190".parse().unwrap());
        assert_eq!(settings.environment["ZINC_FIRST_ADMIN_PASSWORD"], "a=b#c");
        assert!(!settings.environment.contains_key("DYLD_LIBRARY_PATH"));
        assert_eq!(settings.data, Path::new("/private/tmp/example/data"));
        Ok(())
    }

    #[test]
    fn represents_wildcard_ipv6_and_explicit_data_paths() -> Result<()> {
        let settings = Settings::read(
            "ZINC_SERVER_ADDRESS=::\nZINC_DATA_PATH=/private/tmp/index",
            Path::new("/private/tmp/example"),
        )?;
        assert_eq!(settings.bind, "[::]:4080".parse().unwrap());
        assert_eq!(settings.connect, "[::1]:4080".parse().unwrap());
        assert_eq!(settings.environment[HOST], "[::]");
        assert_eq!(settings.data, Path::new("/private/tmp/index"));
        Ok(())
    }
}
