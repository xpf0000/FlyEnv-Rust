//! Values authored in the original RustFS configuration file.
use flyenv_shared::{Error, Result};
use std::{
    collections::BTreeMap,
    fs,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, ToSocketAddrs},
    path::{Component, Path, PathBuf},
};

const API: &str = "RUSTFS_ADDRESS";
const CONSOLE: &str = "RUSTFS_CONSOLE_ADDRESS";
const CONSOLE_ENABLED: &str = "RUSTFS_CONSOLE_ENABLE";
const TLS: &str = "RUSTFS_TLS_PATH";
const PATH_KEYS: [&str; 4] = [
    "RUSTFS_ACCESS_KEY_FILE",
    "RUSTFS_SECRET_KEY_FILE",
    TLS,
    "RUSTFS_KMS_KEY_DIR",
];
const PRIVATE_KEYS: [&str; 6] = [
    "RUSTFS_ACCESS_KEY",
    "RUSTFS_SECRET_KEY",
    "RUSTFS_LICENSE",
    "RUSTFS_KMS_VAULT_TOKEN",
    "RUSTFS_KMS_LOCAL_MASTER_KEY",
    "RUSTFS_RPC_SECRET",
];

#[derive(Clone, Copy)]
pub(super) struct Endpoint {
    pub bind: SocketAddr,
    pub connect: SocketAddr,
}

impl Endpoint {
    fn read(value: &str, label: &str) -> Result<Self> {
        let value = value.trim();
        let (host, port) = value
            .rsplit_once(':')
            .ok_or_else(|| Error::new("config", format!("Invalid RustFS {label} address")))?;
        let host = if host.is_empty() { "::" } else { host };
        let host = host
            .strip_prefix('[')
            .and_then(|host| host.strip_suffix(']'))
            .unwrap_or(host);
        let port = port
            .parse::<u16>()
            .map_err(|_| Error::new("config", format!("Invalid RustFS {label} port")))?;
        let bind = (host, port)
            .to_socket_addrs()?
            .next()
            .ok_or_else(|| Error::new("config", format!("Invalid RustFS {label} address")))?;
        let connect = match bind.ip() {
            IpAddr::V4(ip) if ip.is_unspecified() => SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
            IpAddr::V6(ip) if ip.is_unspecified() => SocketAddr::from((Ipv6Addr::LOCALHOST, port)),
            _ => bind,
        };
        Ok(Self { bind, connect })
    }

    fn reserve_dynamic_port(&mut self) -> Result<Option<TcpListener>> {
        if self.bind.port() != 0 {
            return Ok(None);
        }
        let listener = TcpListener::bind(self.bind)?;
        let port = listener.local_addr()?.port();
        self.bind.set_port(port);
        self.connect.set_port(port);
        Ok(Some(listener))
    }
}

pub(super) struct Settings {
    pub env: BTreeMap<String, String>,
    pub api: Endpoint,
    pub console: Option<Endpoint>,
    pub tls: bool,
    pub health: bool,
}

impl Settings {
    pub fn read(text: &str, bin: &Path) -> Result<Self> {
        let install = bin
            .parent()
            .ok_or_else(|| Error::new("path", "Missing RustFS installation directory"))?;
        let mut env: BTreeMap<String, String> = text.lines().filter_map(assignment).collect();
        for name in PATH_KEYS {
            if let Some(value) = env.get_mut(name)
                && !value.is_empty()
            {
                let path = resolve_install_path(install, value);
                *value = path
                    .to_str()
                    .ok_or_else(|| Error::new("path", "Invalid RustFS path"))?
                    .into();
            }
        }
        let mut api = Endpoint::read(setting(&env, API, ":9000"), "API")?;
        let console_enabled = enabled(&env, CONSOLE_ENABLED, true)?;
        let mut console = console_enabled
            .then(|| Endpoint::read(setting(&env, CONSOLE, ":9001"), "Console"))
            .transpose()?;
        let _api_socket = api.reserve_dynamic_port()?;
        if let Some(console) = console.as_mut() {
            console.reserve_dynamic_port()?;
        }
        env.insert(CONSOLE_ENABLED.into(), console_enabled.to_string());
        let tls = env.get(TLS).is_some_and(|path| !path.is_empty());
        let health = enabled(&env, "RUSTFS_HEALTH_ENDPOINT_ENABLE", true)?
            && !(tls && enabled(&env, "RUSTFS_SERVER_MTLS_ENABLE", false)?);
        for name in [
            "RUSTFS_KMS_ENABLE",
            "RUSTFS_BUFFER_PROFILE_DISABLE",
            "RUSTFS_HEALTH_ENDPOINT_ENABLE",
        ] {
            if env.contains_key(name) {
                let value = enabled(&env, name, name == "RUSTFS_HEALTH_ENDPOINT_ENABLE")?;
                env.insert(name.into(), value.to_string());
            }
        }
        env.insert(API.into(), api.bind.to_string());
        if let Some(console) = console {
            env.insert(CONSOLE.into(), console.bind.to_string());
        }
        Ok(Self {
            env,
            api,
            console,
            tls,
            health,
        })
    }

    pub fn listeners(&self) -> impl Iterator<Item = Endpoint> {
        [Some(self.api), self.console].into_iter().flatten()
    }

    pub fn secrets(&self) -> Vec<String> {
        let mut values: Vec<String> = PRIVATE_KEYS
            .iter()
            .filter_map(|&name| self.env.get(name).cloned())
            .filter(|value| !value.is_empty())
            .collect();
        for key in &PATH_KEYS[..2] {
            if let Some(file) = self.env.get(*key).filter(|path| !path.is_empty())
                && fs::metadata(file).is_ok_and(|meta| meta.is_file() && meta.len() < 4096)
                && let Ok(secret) = fs::read_to_string(file)
                && !secret.trim().is_empty()
            {
                values.push(secret.trim().to_owned());
            }
        }
        values
    }
}

fn resolve_install_path(install: &Path, value: &str) -> PathBuf {
    let mut resolved = PathBuf::new();
    for component in install.join(value).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                resolved.pop();
            }
            component => resolved.push(component.as_os_str()),
        }
    }
    resolved
}

fn assignment(line: &str) -> Option<(String, String)> {
    let (key, value) = line.trim().split_once('=')?;
    let key = key.trim();
    if !key.starts_with("RUSTFS_") || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return None;
    }
    let value = value.trim();
    let unquoted = value
        .chars()
        .next()
        .filter(|quote| matches!(quote, '\'' | '"'))
        .and_then(|quote| value.strip_prefix(quote)?.strip_suffix(quote))
        .unwrap_or(value);
    Some((key.into(), unquoted.to_owned()))
}

fn setting<'a>(env: &'a BTreeMap<String, String>, name: &str, fallback: &'a str) -> &'a str {
    env.get(name)
        .filter(|value| !value.is_empty())
        .map_or(fallback, String::as_str)
}

fn enabled(env: &BTreeMap<String, String>, name: &str, default: bool) -> Result<bool> {
    match env.get(name).map(String::as_str) {
        None | Some("") => Ok(default),
        Some("true" | "on" | "1") => Ok(true),
        Some("false" | "off" | "0") => Ok(false),
        _ => Err(Error::new(
            "config",
            format!("Invalid RustFS setting {name}"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_values_and_anchors_relative_key_files_to_the_installation() -> Result<()> {
        let settings = Settings::read(
            "#RUSTFS_ADDRESS=ignored\nRUSTFS_ADDRESS = 127.0.0.1:8123\nRUSTFS_CONSOLE_ENABLE=false\nRUSTFS_SECRET_KEY_FILE='not-existing/../keys/secret key'\nRUSTFS_REGION=before\nRUSTFS_REGION=last=value\n",
            Path::new("/private/tmp/rustfs install/rustfs"),
        )?;
        assert_eq!(settings.api.connect, "127.0.0.1:8123".parse().unwrap());
        assert!(settings.console.is_none());
        assert_eq!(
            settings.env["RUSTFS_SECRET_KEY_FILE"],
            "/private/tmp/rustfs install/keys/secret key"
        );
        assert_eq!(settings.env["RUSTFS_REGION"], "last=value");
        let defaults = Settings::read("", Path::new("/private/tmp/rustfs"))?;
        assert_eq!(defaults.api.bind, "[::]:9000".parse().unwrap());
        assert_eq!(defaults.api.connect, "[::1]:9000".parse().unwrap());
        assert_eq!(defaults.console.unwrap().bind, "[::]:9001".parse().unwrap());
        let dynamic = Settings::read(
            "RUSTFS_ADDRESS=[::1]:0\nRUSTFS_CONSOLE_ADDRESS=[::1]:0\n",
            Path::new("/private/tmp/rustfs"),
        )?;
        assert_ne!(dynamic.api.bind.port(), 0);
        assert_ne!(
            dynamic.api.bind.port(),
            dynamic.console.unwrap().bind.port()
        );
        Ok(())
    }
}
