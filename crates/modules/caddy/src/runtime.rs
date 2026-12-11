use super::*;
use flyenv_platform::command::command_output;
use flyenv_shared::Error;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    process::{Command, Output},
    time::Duration,
};

pub(super) struct Plan {
    pub bin: PathBuf,
    pub directory: tempfile::TempDir,
    pub addresses: BTreeSet<SocketAddr>,
    pub probe: String,
    pub logs: Vec<PathBuf>,
    pub policy: super::archive::Policy,
}

impl Plan {
    pub fn new(module: &CaddyModule, bin: &Path, text: &str) -> Result<Self> {
        module.verified_bin(bin)?;
        module.owner.create_subdirectory(Path::new("home"))?;
        let runtime_root = module.owner.create_subdirectory(Path::new("runtime"))?;
        let directory = tempfile::Builder::new()
            .prefix("run-")
            .tempdir_in(runtime_root)?;
        let original = directory.path().join("Caddyfile");
        fs::write(&original, text)?;
        let output = execute(
            module
                .command(bin)
                .args(["adapt", "--adapter", "caddyfile", "--config"])
                .arg(&original),
            "Caddyfile adaptation failed",
        )?;
        let mut adapted: Value =
            serde_json::from_slice(&output.stdout).map_err(|error| Error::new("config", error))?;
        let probe = format!(
            "/.flyenv-ready-{}",
            directory
                .path()
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
        );
        let addresses = prepare_routes(&mut adapted, &module.owner.path, &probe)?;
        let logs = module.runtime_logs(&mut adapted)?;
        let validation = directory.path().join("validate.json");
        fs::write(
            &validation,
            serde_json::to_vec(&super::journal::validation_config(
                &adapted,
                directory.path(),
            ))
            .map_err(|e| Error::new("config", e))?,
        )?;
        let policy = super::journal::stream_primary(&mut adapted, &module.log_path("error")?)?;
        fs::write(
            directory.path().join("caddy.json"),
            serde_json::to_vec(&adapted).map_err(|error| Error::new("config", error))?,
        )?;
        let plan = Self {
            bin: bin.into(),
            directory,
            addresses,
            probe,
            logs,
            policy,
        };
        execute(
            module
                .command(bin)
                .args(["validate", "--config"])
                .arg(&validation),
            "Caddy rejected the runtime configuration",
        )?;
        Ok(plan)
    }

    pub fn command(&self, module: &CaddyModule, action: &str) -> Command {
        let mut cmd = module.command(&self.bin);
        cmd.args([action, "--config"])
            .arg(self.directory.path().join("caddy.json"));
        cmd
    }
}

impl CaddyModule {
    pub(super) fn command(&self, bin: &Path) -> Command {
        let home = self.owner.path.join("home");
        let mut cmd = Command::new(bin);
        cmd.current_dir(&self.owner.path)
            .env_clear()
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", &home)
            .env("XDG_DATA_HOME", &home)
            .env("PATH", "/usr/bin:/bin")
            .env("LC_ALL", "C");
        cmd
    }
}

fn execute(command: &mut Command, message: &str) -> Result<Output> {
    let output = command_output(command, Duration::from_secs(8))?;
    if !output.status.success() {
        let detail: String = String::from_utf8_lossy(&output.stderr)
            .chars()
            .take(1500)
            .collect();
        return Err(Error::new(
            "config",
            format!("{message}: {}", detail.trim()),
        ));
    }
    Ok(output)
}

fn prepare_routes(config: &mut Value, root: &Path, probe: &str) -> Result<BTreeSet<SocketAddr>> {
    if config.pointer("/admin/disabled") != Some(&Value::Bool(true)) {
        return Err(Error::new("config", "Caddyfile must set 'admin off'"));
    }
    if let Some(storage) = config.get("storage")
        && (storage["module"] != "file_system"
            || storage["root"].as_str().map(Path::new) != Some(root.join("storage").as_path()))
    {
        return Err(Error::new(
            "config",
            "Caddy storage must be inside the private Caddy directory",
        ));
    }
    let apps = config
        .get_mut("apps")
        .and_then(Value::as_object_mut)
        .ok_or_else(|| Error::new("config", "Caddyfile does not define an HTTP server"))?;
    if apps.keys().any(|name| name != "http" && name != "pki") {
        return Err(Error::new(
            "config",
            "The private Caddy service supports plain HTTP",
        ));
    }
    if let Some(authorities) = apps
        .get("pki")
        .and_then(|pki| pki["certificate_authorities"].as_object())
        && authorities
            .values()
            .any(|authority| authority["install_trust"] != false)
    {
        return Err(Error::new(
            "config",
            "Caddy automatic trust installation must be disabled",
        ));
    }
    let servers = apps
        .get_mut("http")
        .and_then(|http| http.get_mut("servers"))
        .and_then(Value::as_object_mut)
        .filter(|servers| !servers.is_empty())
        .ok_or_else(|| Error::new("config", "Caddyfile does not define an HTTP listener"))?;
    let mut addresses = BTreeSet::new();
    for server in servers.values_mut() {
        if server.pointer("/automatic_https/disable") != Some(&Value::Bool(true))
            || server
                .get("tls_connection_policies")
                .is_some_and(|policies| policies.as_array().is_none_or(|rows| !rows.is_empty()))
        {
            return Err(Error::new(
                "config",
                "Disable automatic HTTPS for the private HTTP service",
            ));
        }
        let listeners = server["listen"]
            .as_array()
            .filter(|items| !items.is_empty())
            .ok_or_else(|| Error::new("config", "An explicit Caddy listen address is required"))?;
        for listener in listeners {
            let address = listener.as_str().and_then(|v| v.parse::<SocketAddr>().ok())
                .filter(|address| address.ip().is_loopback() && address.port() >= 1024)
                .ok_or_else(|| Error::new("config", "Caddy listeners must use an explicit loopback address and an unprivileged port"))?;
            addresses.insert(address);
        }
        let routes = server
            .as_object_mut()
            .ok_or_else(|| Error::new("config", "Unexpected Caddy server"))?
            .entry("routes")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .ok_or_else(|| Error::new("config", "Unexpected Caddy routes"))?;
        routes.insert(
            0,
            json!({
                "match": [{"path": [probe]}],
                "handle": [{"handler": "static_response", "body": probe, "status_code": 200}],
                "terminal": true
            }),
        );
    }
    if addresses.len() > 16 {
        return Err(Error::new("config", "Too many Caddy listeners"));
    }
    Ok(addresses)
}

pub(super) fn responds(address: SocketAddr, probe: &str) -> bool {
    let exchange = || -> std::io::Result<bool> {
        let timeout = Duration::from_millis(170);
        let mut socket = TcpStream::connect_timeout(&address, timeout)?;
        socket.set_read_timeout(Some(timeout))?;
        socket.set_write_timeout(Some(timeout))?;
        write!(
            socket,
            "GET {probe} HTTP/1.0\r\nHost: localhost\r\nConnection: close\r\n\r\n"
        )?;
        let mut body = String::new();
        socket.take(16 * 1024).read_to_string(&mut body)?;
        Ok(body.split_once("\r\n\r\n").is_some_and(|(lines, answer)| {
            lines
                .lines()
                .next()
                .and_then(|line| line.split_whitespace().nth(1))
                == Some("200")
                && answer == probe
        }))
    };
    exchange().unwrap_or(false)
}
