use flyenv_core::files;
use flyenv_shared::{Error, Result};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    path::{Component, Path, PathBuf},
};

#[derive(Clone)]
pub(super) struct Listeners {
    pub grpc: u16,
    pub http: Option<u16>,
    pub ui: Option<u16>,
    extra: Vec<u16>,
}

impl Listeners {
    pub fn assigned(&self) -> impl Iterator<Item = u16> + '_ {
        [Some(self.grpc), self.http, self.ui]
            .into_iter()
            .flatten()
            .chain(self.extra.iter().copied())
    }

    pub fn required(&self) -> impl Iterator<Item = u16> {
        [Some(self.grpc), self.http, self.ui].into_iter().flatten()
    }

    fn validate(self) -> Result<Self> {
        let ports: Vec<u16> = self.assigned().collect();
        for (index, port) in ports.iter().enumerate() {
            if ports[..index].contains(port) {
                return Err(Error::new(
                    "config",
                    format!("Temporal port {port} is configured more than once"),
                ));
            }
        }
        Ok(self)
    }
}

fn flags(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.lines().filter_map(|raw| {
        let line = raw.trim();
        let (key, value) = line.split_once('=')?;
        let (key, value) = (key.trim(), value.trim());
        (!line.starts_with('#') && !key.is_empty() && !value.is_empty()).then_some((key, value))
    })
}

pub(super) fn cli_arguments(text: &str, root: &Path) -> Result<(Vec<String>, Listeners)> {
    let mut args = vec!["server".into(), "start-dev".into()];
    let mut settings = BTreeMap::new();
    for (key, value) in flags(text) {
        args.push(format!("--{key}={value}"));
        settings.insert(key, value);
    }

    let port = |key| {
        settings
            .get(key)
            .map(|value| {
                value
                    .parse::<u16>()
                    .map_err(|_| Error::new("config", format!("Invalid Temporal CLI {key}")))
            })
            .transpose()
    };
    let grpc = port("port")?.unwrap_or(7233);
    if grpc == 0 {
        return Err(Error::new("config", "Specify the Temporal CLI gRPC port"));
    }
    let headless = settings
        .get("headless")
        .copied()
        .is_some_and(|value| matches!(value, "1" | "t" | "T" | "true" | "TRUE" | "True"));
    let mut listeners = Listeners {
        grpc,
        http: port("http-port")?.filter(|&port| port != 0),
        ui: None,
        extra: port("metrics-port")?
            .filter(|&port| port != 0)
            .into_iter()
            .collect(),
    };
    if !headless {
        listeners.ui = port("ui-port")?
            .filter(|&port| port != 0)
            .or_else(|| grpc.checked_add(1000));
    }
    if let Some(path) = settings.get("db-filename") {
        validate_sqlite_file(root, Path::new(path))?;
    }
    Ok((args, listeners.validate()?))
}

#[derive(Deserialize)]
struct ServerConfig {
    services: BTreeMap<String, Service>,
    persistence: Option<Persistence>,
    global: Option<Global>,
}

#[derive(Deserialize)]
struct Service {
    rpc: Option<Rpc>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rpc {
    grpc_port: Option<u16>,
    http_port: Option<u16>,
    membership_port: Option<u16>,
}

#[derive(Deserialize)]
struct Global {
    pprof: Option<Profiling>,
}

#[derive(Deserialize)]
struct Profiling {
    port: Option<u16>,
}

#[derive(Deserialize)]
struct Persistence {
    datastores: BTreeMap<String, Store>,
}

#[derive(Deserialize)]
struct Store {
    sql: Option<Sql>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Sql {
    plugin_name: String,
    database_name: String,
}

#[derive(Deserialize)]
struct UiConfig {
    port: Option<u16>,
}

pub(super) fn server_listeners(text: &str, root: &Path) -> Result<Listeners> {
    let config: ServerConfig =
        serde_yaml_ng::from_str(text).map_err(|err| Error::new("config", err))?;
    if let Some(persistence) = config.persistence {
        for sql in persistence
            .datastores
            .values()
            .filter_map(|store| store.sql.as_ref())
        {
            if sql.plugin_name == "sqlite" {
                validate_sqlite_file(root, Path::new(&sql.database_name))?;
            }
        }
    }
    let front = config
        .services
        .get("frontend")
        .and_then(|service| service.rpc.as_ref())
        .ok_or_else(|| Error::new("config", "Temporal YAML is missing services.frontend.rpc"))?;
    let grpc = front
        .grpc_port
        .filter(|&port| port != 0)
        .ok_or_else(|| Error::new("config", "Specify the Temporal Server gRPC port"))?;
    let mut extra: Vec<u16> = config
        .services
        .iter()
        .filter_map(|(name, service)| {
            let rpc = service.rpc.as_ref()?;
            Some([
                rpc.membership_port,
                (name != "frontend").then_some(rpc.grpc_port).flatten(),
                (name != "frontend").then_some(rpc.http_port).flatten(),
            ])
        })
        .flatten()
        .flatten()
        .filter(|&port| port != 0)
        .collect();
    if let Some(port) = config
        .global
        .and_then(|global| global.pprof)
        .and_then(|profiler| profiler.port)
        .filter(|&port| port != 0)
    {
        extra.push(port);
    }
    Listeners {
        grpc,
        http: front.http_port.filter(|&port| port != 0),
        ui: None,
        extra,
    }
    .validate()
}

pub(super) fn ui_port(text: &str) -> Result<u16> {
    let config: UiConfig =
        serde_yaml_ng::from_str(text).map_err(|err| Error::new("config", err))?;
    Ok(config.port.filter(|&port| port != 0).unwrap_or(8233))
}

fn validate_sqlite_file(root: &Path, value: &Path) -> Result<()> {
    let path = root.join(value);
    let rel = path.strip_prefix(root).map_err(|_| {
        Error::new(
            "outsideRoot",
            "Temporal SQLite path must stay in its data root",
        )
    })?;
    let mut current = root.to_owned();
    for component in rel.components() {
        let Component::Normal(part) = component else {
            return Err(Error::new("outsideRoot", "Invalid Temporal SQLite path"));
        };
        current.push(part);
        if current.is_symlink() {
            return Err(Error::new(
                "ownership",
                "Temporal SQLite path contains a symbolic link",
            ));
        }
    }
    if current == root {
        return Err(Error::new("config", "Specify a Temporal SQLite file"));
    }
    let related = |suffix| -> PathBuf {
        let mut path = current.as_os_str().to_owned();
        path.push(suffix);
        path.into()
    };
    for file in [
        current.clone(),
        related("-wal"),
        related("-shm"),
        related("-journal"),
    ] {
        if file.try_exists()? || file.is_symlink() {
            files::checked_private_file(&file, root)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dev_flags_keep_order_and_first_equals() -> Result<()> {
        let root = tempfile::tempdir()?;
        let (args, listeners) = cli_arguments(
            " # skip = foo\nnamespace = first\nno equals\n = missing\nignored= \nport=14840\nheadless=true\nnamespace=second=next\n",
            root.path(),
        )?;
        assert_eq!(
            args,
            [
                "server",
                "start-dev",
                "--namespace=first",
                "--port=14840",
                "--headless=true",
                "--namespace=second=next",
            ]
        );
        assert_eq!(listeners.grpc, 14840);
        assert_eq!(listeners.ui, None);
        Ok(())
    }

    #[test]
    fn rejects_aliasing_another_sqlite_directory() -> Result<()> {
        let root = tempfile::tempdir()?;
        let elsewhere = tempfile::tempdir()?;
        std::os::unix::fs::symlink(elsewhere.path(), root.path().join("data"))?;
        assert!(cli_arguments("db-filename=data/dev.db", root.path()).is_err());
        assert!(cli_arguments("db-filename=../dev.db", root.path()).is_err());
        Ok(())
    }
}
