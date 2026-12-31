use flyenv_core::service_files as files;
use flyenv_shared::{Error, Result};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    path::{Component, Path, PathBuf},
};

pub(super) struct RuntimeConfig {
    pub listeners: Listeners,
    pub relative_sqlite: bool,
}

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

pub(super) fn cli_arguments(text: &str, root: &Path) -> Result<(Vec<String>, RuntimeConfig)> {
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
    let database = settings.get("db-filename").map(Path::new);
    if let Some(path) = database {
        validate_sqlite_file(root, path)?;
    }
    Ok((
        args,
        RuntimeConfig {
            listeners: listeners.validate()?,
            relative_sqlite: database.is_some_and(Path::is_relative),
        },
    ))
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

pub(super) fn server_config(text: &str, root: &Path) -> Result<RuntimeConfig> {
    let config: ServerConfig =
        serde_yaml_ng::from_str(text).map_err(|err| Error::new("config", err))?;
    let mut relative_sqlite = false;
    if let Some(persistence) = config.persistence {
        for sql in persistence
            .datastores
            .values()
            .filter_map(|store| store.sql.as_ref())
        {
            if sql.plugin_name == "sqlite" {
                let path = Path::new(&sql.database_name);
                validate_sqlite_file(root, path)?;
                relative_sqlite |= path.is_relative();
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
    let listeners = Listeners {
        grpc,
        http: front.http_port.filter(|&port| port != 0),
        ui: None,
        extra,
    }
    .validate()?;
    Ok(RuntimeConfig {
        listeners,
        relative_sqlite,
    })
}

pub(super) fn cli_web_port(text: &str) -> u16 {
    text.lines()
        .find(|line| line.trim().starts_with("ui-port"))
        .and_then(|line| line.rsplit('=').next())
        .and_then(|value| value.trim().parse::<u16>().ok())
        .filter(|port| *port != 0)
        .unwrap_or(8233)
}

pub(super) fn ui_port(text: &str) -> Result<u16> {
    let config: UiConfig =
        serde_yaml_ng::from_str(text).map_err(|err| Error::new("config", err))?;
    Ok(config.port.filter(|&port| port != 0).unwrap_or(8233))
}

fn validate_sqlite_file(root: &Path, value: &Path) -> Result<()> {
    #[cfg(windows)]
    let normalized = if value.is_absolute() {
        let text = value
            .to_str()
            .ok_or_else(|| Error::new("path", "Invalid SQLite path"))?;
        let plain = flyenv_platform::discovery::windows::external_path(text);
        Some(
            flyenv_platform::discovery::windows::stored_path(&plain)
                .ok_or_else(|| Error::new("outsideRoot", "Invalid SQLite path"))?,
        )
    } else {
        None
    };
    #[cfg(windows)]
    let value = normalized.as_deref().map(Path::new).unwrap_or(value);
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
        #[cfg(windows)]
        if current != path {
            flyenv_platform::paths::check_profile(&current)?;
        }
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
    fn web_port_is_read_independently_of_the_cli_argument_map() {
        assert_eq!(
            cli_web_port("# ui-port=1\n ui-port = 8501\nui-port=8502"),
            8501
        );
        assert_eq!(cli_web_port("ui-port=x=8601"), 8601);
        assert_eq!(cli_web_port("ui-port=\nui-port=3"), 8233);
    }

    #[test]
    fn dev_flags_keep_order_and_first_equals() -> Result<()> {
        let root = tempfile::tempdir()?;
        let (args, config) = cli_arguments(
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
        assert_eq!(config.listeners.grpc, 14840);
        assert_eq!(config.listeners.ui, None);
        assert!(!config.relative_sqlite);
        Ok(())
    }

    #[test]
    fn cli_keeps_the_relative_argument_bound_to_the_validated_directory() -> Result<()> {
        let root = tempfile::tempdir()?;
        let (args, config) = cli_arguments("db-filename=data/dev.db", root.path())?;
        assert!(config.relative_sqlite);
        assert_eq!(args[2], "--db-filename=data/dev.db");
        Ok(())
    }

    #[test]
    fn any_relative_sqlite_store_sets_the_server_directory() -> Result<()> {
        let root = tempfile::tempdir()?;
        let config = r#"
services: {frontend: {rpc: {grpcPort: 7233}}}
persistence:
  datastores:
    default: {sql: {pluginName: sqlite, databaseName: data/default.db}}
    visibility: {sql: {pluginName: postgres, databaseName: temporal_visibility}}
"#;
        assert!(server_config(config, root.path())?.relative_sqlite);
        assert!(
            !server_config(&config.replace("sqlite", "postgres"), root.path())?.relative_sqlite
        );
        assert!(server_config(&config.replace("data/", "../"), root.path()).is_err());
        Ok(())
    }

    #[test]
    fn rejects_aliasing_another_sqlite_directory() -> Result<()> {
        let root = tempfile::tempdir()?;
        let elsewhere = tempfile::tempdir()?;
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(elsewhere.path(), root.path().join("data"))?;
            assert!(cli_arguments("db-filename=data/dev.db", root.path()).is_err());
        }
        #[cfg(windows)]
        {
            let foreign = elsewhere.path().join("elsewhere.db");
            std::fs::write(&foreign, b"foreign")?;
            std::fs::hard_link(&foreign, root.path().join("dev.db"))?;
            assert!(cli_arguments("db-filename=dev.db", root.path()).is_err());
        }
        assert!(cli_arguments("db-filename=../dev.db", root.path()).is_err());
        Ok(())
    }
}
