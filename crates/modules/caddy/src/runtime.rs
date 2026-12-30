use super::*;
use flyenv_platform::command::command_output;
use flyenv_shared::Error;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    process::{Command, Output},
    time::Duration,
};

fn explicit_site_tls(content: &mut String) {
    if content
        .lines()
        .any(|line| line.split_whitespace().next() == Some("auto_https"))
    {
        return;
    }
    // Only the FlyEnv global block. Leave custom global directives and
    // templates without a global block to the existing strict validator.
    let text = content.trim_start();
    if text
        .lines()
        .next()
        .is_some_and(|line| line.trim_end() == "{")
    {
        content.insert_str(content.len() - text.len() + 1, "\n  auto_https off");
    }
}

pub(super) struct Plan {
    pub observed: [u8; 32],
    pub pending: Option<[u8; 32]>,
    pub bin: PathBuf,
    pub directory: tempfile::TempDir,
    pub addresses: BTreeSet<SocketAddr>,
    pub probe: String,
    pub logs: Vec<PathBuf>,
    pub storage: PathBuf,
    pub policy: Option<super::archive::Policy>,
    pub version: String,
    pub sites: SiteConfiguration,
    pub site_revision: tls::Revision,
    pub tls_probes: Vec<tls::Probe>,
}

impl Plan {
    pub fn new(module: &CaddyModule, bin: &Path, text: &str) -> Result<Self> {
        let version = module.verified_bin(bin)?;
        module.owner.create_subdirectory(Path::new("home"))?;
        let runtime_root = module.owner.create_subdirectory(Path::new("runtime"))?;
        let directory = tempfile::Builder::new()
            .prefix("run-")
            .tempdir_in(runtime_root)?;
        let original = directory.path().join("Caddyfile");
        let (mut content, storage_name, import) = module.runtime_input(text)?;
        let sites = module.effective_sites(text, storage_name, import)?;
        let snapshots = tls::snapshot(&module.owner.path, &sites, module.engine.label())?;
        let site_revision = snapshots.revision;
        let storage = module.owner.path.join(storage_name);
        if !sites.tls.is_empty() || storage_name == "ssl" {
            module.owner.create_subdirectory(Path::new(storage_name))?;
            tls::check_storage(&storage)?;
        }
        let (tls, site_content) = tls::Tls::prepare(&storage, directory.path(), &sites, snapshots)?;
        if !site_content.is_empty() {
            module.owner.create_subdirectory(Path::new("logs"))?;
            content.insert_str(
                import.unwrap_or(content.len()),
                &format!("\n{site_content}\n"),
            );
        }
        // Caddy 2.8 defers TLS policy generation to Automatic HTTPS. This
        // private runtime already disables that phase in prepare_routes.
        // Do it before adaptation for registered TLS sites so the adapter
        // emits explicit policies for the exact listeners we later verify.
        if !sites.tls.is_empty()
            && import.is_some()
            && (storage_name == "ssl" || module.engine == Engine::FrankenPhp)
        {
            explicit_site_tls(&mut content);
        }
        fs::write(&original, content)?;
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
        let handlers = match module.engine {
            Engine::Caddy => json!([{"handler":"static_response","body":probe,"status_code":200}]),
            Engine::FrankenPhp => {
                // Require the selected PHP SAPI to serve this generation before publishing its PID.
                fs::write(
                    directory.path().join("ready.php"),
                    format!("<?php if (PHP_SAPI === 'frankenphp') echo '{probe}';"),
                )?;
                json!([{"handler":"vars","root":directory.path()}, {"handler":"rewrite","uri":"/ready.php"}, {"handler":"php","split_path":[".php"]}])
            }
        };
        let addresses = prepare_routes(
            &mut adapted,
            &storage,
            &probe,
            module.engine,
            &handlers,
            &tls,
        )?;
        let logs = module.runtime_logs(&mut adapted)?;
        let validation = directory.path().join("validate.json");
        let mut validation_config = super::journal::validation_config(&adapted, directory.path());
        if adapted.get("storage").is_some() {
            validation_config["storage"]["root"] =
                json!(directory.path().join("validation-storage"));
        }
        fs::write(
            &validation,
            serde_json::to_vec(&validation_config).map_err(|e| Error::new("config", e))?,
        )?;
        let policy = match module.engine {
            Engine::Caddy => Some(super::journal::stream_primary(
                &mut adapted,
                &module.log_path("error")?,
            )?),
            Engine::FrankenPhp => None,
        };
        fs::write(
            directory.path().join("caddy.json"),
            serde_json::to_vec(&adapted).map_err(|error| Error::new("config", error))?,
        )?;
        let plan = Self {
            observed: Sha256::digest(text).into(),
            pending: None,
            bin: bin.into(),
            directory,
            addresses,
            probe,
            logs,
            storage,
            policy,
            version,
            sites,
            site_revision,
            tls_probes: tls.probes,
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
        if module.engine == Engine::FrankenPhp || self.addresses.is_empty() {
            cmd.arg("--pidfile")
                .arg(self.directory.path().join("engine.pid"));
        }
        cmd
    }
}

impl CaddyModule {
    // Preserve the literal FlyEnv substitutions on disk. Caddy needs quoted
    // path tokens when the application's data directory contains spaces.
    pub(super) fn effective_sites(
        &self,
        text: &str,
        storage: &str,
        import: Option<usize>,
    ) -> Result<SiteConfiguration> {
        // The old Native template injected sites without an import. Limit this
        // compatibility path to its private storage block. Removing the wildcard
        // from the FlyEnv template must remove the corresponding listeners.
        if import.is_none() {
            let implicit = match self.engine {
                Engine::Caddy => storage != "ssl",
                Engine::FrankenPhp => {
                    let path = document::quote(&self.owner.path.join("storage"))?;
                    text.contains(&format!("storage file_system {{\n  root {path}\n }}"))
                }
            };
            if !implicit {
                return Ok(SiteConfiguration::default());
            }
        }
        self.registered_sites(import.is_some())
    }

    pub(super) fn runtime_input(
        &self,
        text: &str,
    ) -> Result<(String, &'static str, Option<usize>)> {
        let mut import = None;
        let root = &self.owner.path;
        let ssl = root.join("ssl");
        let hosts = self.vhosts()?;
        let mut content = String::with_capacity(text.len());
        let mut name = "storage";
        let tokens = [
            ("root", ssl),
            ("output file", root.join(self.engine.journal())),
            ("import", hosts.join("*")),
        ];
        for line in text.split_inclusive('\n') {
            let trimmed = line.trim_start();
            let mut rewritten = None;
            for (directive, path) in &tokens {
                let Some(value) = trimmed
                    .strip_prefix(directive)
                    .and_then(|s| s.strip_prefix(char::is_whitespace))
                else {
                    continue;
                };
                let value = value.trim_start();
                let quoted = document::quote(path)?;
                let Some(tail) = value
                    .strip_prefix(path.to_string_lossy().as_ref())
                    .or_else(|| value.strip_prefix(&quoted))
                else {
                    continue;
                };
                if !tail.is_empty() && !tail.starts_with(char::is_whitespace) {
                    continue;
                }
                if *directive == "root" && self.engine == Engine::Caddy {
                    name = "ssl";
                }
                rewritten = Some(format!(
                    "{}{}{}",
                    &line[..line.len() - value.len()],
                    quoted,
                    tail
                ));
                if *directive == "import" {
                    import.get_or_insert(content.len() + rewritten.as_ref().map_or(0, String::len));
                }
                break;
            }
            content.push_str(rewritten.as_deref().unwrap_or(line));
        }
        Ok((content, name, import))
    }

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
        if self.engine == Engine::FrankenPhp {
            cmd.current_dir(bin.parent().unwrap_or(&self.owner.path))
                .env("PHPRC", &home)
                .env("PHP_INI_SCAN_DIR", &home)
                .env("TMPDIR", &home);
        }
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

fn prepare_routes(
    config: &mut Value,
    storage_dir: &Path,
    probe: &str,
    engine: Engine,
    handlers: &Value,
    tls: &tls::Tls,
) -> Result<BTreeSet<SocketAddr>> {
    // The original template intentionally has no listener or admin override.
    // Enforce supervision only in the disposable JSON, never in the editor.
    let original = engine == Engine::Caddy && storage_dir.ends_with("ssl");
    if (original || engine == Engine::FrankenPhp) && config.get("admin").is_none() {
        config["admin"] = json!({"disabled":true});
    }
    if config.pointer("/admin/disabled") != Some(&Value::Bool(true)) {
        return Err(Error::new("config", "Caddyfile must set 'admin off'"));
    }
    if let Some(storage) = config.get("storage")
        && (storage["module"] != "file_system"
            || storage["root"].as_str().map(Path::new) != Some(storage_dir))
    {
        return Err(Error::new(
            "config",
            "Caddy storage must be inside the private Caddy directory",
        ));
    }
    if !tls.probes.is_empty() && config.get("storage").is_none() {
        config["storage"] = json!({"module": "file_system", "root": storage_dir});
    }
    tls.approve(config)?;
    let apps = config
        .get_mut("apps")
        .and_then(Value::as_object_mut)
        .ok_or_else(|| Error::new("config", "Caddyfile does not define an HTTP server"))?;
    if engine == Engine::FrankenPhp {
        let php = apps
            .get("frankenphp")
            .and_then(Value::as_object)
            .ok_or_else(|| Error::new("config", "Enable the embedded frankenphp app"))?;
        if php.contains_key("workers") {
            return Err(Error::new(
                "config",
                "FrankenPHP worker mode requires a separately registered project",
            ));
        }
    }
    if apps.keys().any(|name| {
        !matches!(name.as_str(), "http" | "pki" | "tls")
            && !(engine == Engine::FrankenPhp && name == "frankenphp")
    }) {
        return Err(Error::new(
            "config",
            "Caddyfile contains an unsupported app for the private service",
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
    if !apps.contains_key("http")
        && tls.probes.is_empty()
        && ((original && apps.contains_key("pki")) || engine == Engine::FrankenPhp)
    {
        return Ok(BTreeSet::new());
    }
    let servers = apps
        .get_mut("http")
        .and_then(|http| http.get_mut("servers"))
        .and_then(Value::as_object_mut)
        .filter(|servers| !servers.is_empty())
        .ok_or_else(|| Error::new("config", "Caddyfile does not define an HTTP listener"))?;
    let expected_tls = tls.names.keys().copied().collect::<BTreeSet<_>>();
    let mut addresses = BTreeSet::new();
    let mut active_tls = BTreeSet::new();
    for server in servers.values_mut() {
        if (original || engine == Engine::FrankenPhp)
            && server.pointer("/automatic_https/disable").is_none()
        {
            server["automatic_https"]["disable"] = json!(true);
        }
        if server.pointer("/automatic_https/disable") != Some(&Value::Bool(true)) {
            return Err(Error::new(
                "config",
                "Disable automatic HTTPS for the private HTTP service",
            ));
        }
        let uses_tls = match server.get("tls_connection_policies") {
            Some(rows) => !rows
                .as_array()
                .ok_or_else(|| Error::new("config", "Invalid TLS connection policies"))?
                .is_empty(),
            None => false,
        };
        let listeners = server["listen"]
            .as_array()
            .filter(|items| !items.is_empty())
            .ok_or_else(|| Error::new("config", "An explicit Caddy listen address is required"))?;
        let mut server_tls = BTreeSet::new();
        for listener in listeners {
            let address = listener.as_str().and_then(|v| v.parse::<SocketAddr>().ok())
                .filter(|address| address.ip().is_loopback() && address.port() >= if cfg!(target_os="linux") {1} else {1024})
                .ok_or_else(|| Error::new("config", if cfg!(target_os="linux") {"Caddy listeners must use an explicit loopback address and a nonzero port"} else {"Caddy listeners must use an explicit loopback address and an unprivileged port"}))?;
            if uses_tls != expected_tls.contains(&address) || !addresses.insert(address) {
                return Err(Error::new(
                    "certificate",
                    "TLS listener does not match the registered local site",
                ));
            }
            if uses_tls {
                active_tls.insert(address);
                server_tls.insert(address);
            }
        }
        if uses_tls {
            tls.configure_server(server, &server_tls)?;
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
                "handle": handlers,
                "terminal": true
            }),
        );
    }
    if active_tls != expected_tls {
        return Err(Error::new(
            "certificate",
            "A registered TLS listener is missing",
        ));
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

#[test]
fn registered_tls_adapter_keeps_explicit_settings_and_existing_global_block() {
    for original in [
        "{}\n",
        "{\n auto_https disable_redirects\n}",
        "http://localhost:8000 {\n}",
    ] {
        let mut text = original.to_owned();
        explicit_site_tls(&mut text);
        assert_eq!(text, original);
    }
    for original in [
        include_str!("Caddyfile"),
        include_str!("frankenphp.Caddyfile"),
        include_str!("frankenphp.zh.Caddyfile"),
    ] {
        let mut text = original.to_owned();
        explicit_site_tls(&mut text);
        explicit_site_tls(&mut text);
        assert_eq!(text, original.replacen('{', "{\n  auto_https off", 1));
    }
}
