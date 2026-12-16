//! The built-in DNS module owns one UDP socket. There is no external daemon or executable.
#![cfg(target_os = "macos")]
use flyenv_platform::interfaces;
mod rules;
mod server;
mod wire;

use flyenv_core::files::{checked_private_file, read_config, save_private_config};
use flyenv_module_api::{
    files::ConfigFile,
    module::{ConfigProvider, ModuleManifest, ModuleOperation, SoftwareModule},
};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory, preferences};
use serde::{Deserialize, Serialize};
use server::{History, Server};
use std::{
    collections::{HashMap, HashSet},
    net::Ipv4Addr,
    path::Path,
    sync::{Arc, Mutex},
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "dns",
    capabilities: &["config"],
};
const ACTIVE: &str = "dns.json";
const DEFAULT: &str = "dns.default.json";
pub type Sites = Arc<dyn Fn() -> Result<Arc<HashSet<String>>> + Send + Sync>;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
struct Config {
    resolve_server: Vec<String>,
    #[serde(rename = "resolveIP")]
    resolve_ip: HashMap<String, Ipv4Addr>,
    bind: Ipv4Addr,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            resolve_server: vec![],
            resolve_ip: HashMap::new(),
            bind: Ipv4Addr::UNSPECIFIED,
        }
    }
}
#[derive(Serialize, Clone, Debug)]
struct Log {
    host: String,
    ip: Ipv4Addr,
    ttl: u32,
}
#[derive(Serialize)]
struct Status {
    warning: Option<String>,
    running: bool,
    bind: Option<Ipv4Addr>,
    addresses: Vec<Ipv4Addr>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum Action {
    Start,
    Stop,
    Restart,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Control {
    action: Action,
}

pub struct Dns {
    owner: ManagedDirectory,
    service: Mutex<Option<Server>>,
    history: History,
    sites: Sites,
    warning: Arc<Mutex<Option<String>>>,
    port: u16,
}
impl Dns {
    pub fn new(root: &Path, chinese: bool, sites: Sites) -> Result<Self> {
        let owner = ManagedDirectory::open(root, "dns")?;
        let current = owner.path.join(ACTIVE);
        if !current.try_exists()? && !current.is_symlink() {
            let initial = Config {
                resolve_server: if chinese {
                    [
                        "223.5.5.5",
                        "119.29.29.29",
                        "180.76.76.76",
                        "114.114.114.119",
                    ]
                } else {
                    ["1.1.1.1", "1.0.0.1", "8.8.8.8", "8.8.4.4"]
                }
                .map(str::to_owned)
                .to_vec(),
                resolve_ip: HashMap::from([("phpmyadmin.test".into(), Ipv4Addr::LOCALHOST)]),
                ..Default::default()
            };
            for file in [DEFAULT, ACTIVE] {
                preferences::write(&owner.path, file, &initial)
                    .map_err(|e| Error::new("config", e))?;
            }
        }
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            service: Mutex::new(None),
            history: History::default(),
            sites,
            warning: Default::default(),
            port: 53,
        })
    }
    fn config_file(&self, name: &str) -> Result<ConfigFile> {
        let path = self.owner.path.join(name);
        checked_private_file(&path, &self.owner.path)?;
        read_config(&path, &self.owner.path)
    }
    fn settings(&self) -> Result<Config> {
        serde_json::from_str(&self.read()?.text).map_err(|e| Error::new("config", e))
    }
    fn stop(server: &mut Option<Server>) -> Result<()> {
        if let Some(s) = server.take() {
            s.stop()?
        }
        Ok(())
    }
    fn status(&self, action: Option<Action>) -> Result<Status> {
        let mut server = lock(&self.service)?;
        if server.as_ref().is_some_and(Server::finished)
            || matches!(action, Some(Action::Stop | Action::Restart))
        {
            Self::stop(&mut server)?;
        }
        let addresses = interfaces::addresses();

        if matches!(action, Some(Action::Start | Action::Restart)) && server.is_none() {
            let local = addresses.first().copied().unwrap_or(Ipv4Addr::LOCALHOST);
            let config = self.settings()?;
            let bind = Some(config.bind);
            let sites = self.sites.clone();
            let warning = self.warning.clone();
            *lock(&warning)? = None;
            let observed: Sites = Arc::new(move || {
                let result = sites();
                *lock(&warning)? = result.as_ref().err().map(ToString::to_string);
                result
            });
            *server = Some(Server::start(
                config,
                self.port,
                observed,
                local,
                self.history.clone(),
            )?);
            return Ok(Status {
                warning: None,
                running: true,
                bind,
                addresses,
            });
        }
        Ok(Status {
            warning: if server.is_some() {
                lock(&self.warning)?.clone()
            } else {
                None
            },
            running: server.is_some(),
            bind: server
                .as_ref()
                .map(|s| s.bind)
                .or_else(|| self.settings().ok().map(|c| c.bind)),
            addresses,
        })
    }
}
impl ConfigProvider for Dns {
    fn read(&self) -> Result<ConfigFile> {
        self.config_file(ACTIVE)
    }
    fn default_text(&self) -> Result<Option<String>> {
        match self.config_file(DEFAULT) {
            Ok(file) => Ok(Some(file.text)),
            Err(e) if e.code == "missing" => Ok(None),
            Err(e) => Err(e),
        }
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        save_private_config(
            &self.owner.path.join(ACTIVE),
            &self.owner.path,
            text,
            revision,
        )
    }
}
impl SoftwareModule for Dns {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("state", |_: Empty| self.status(None)),
            ModuleOperation::new("control", |req: Control| self.status(Some(req.action))),
            ModuleOperation::new("history", |_: Empty| Ok(lock(&self.history)?.clone())),
            ModuleOperation::new("clearHistory", |_: Empty| {
                lock(&self.history)?.clear();
                Ok(true)
            }),
        ]
    }
    fn shutdown(&self) -> Result<()> {
        Self::stop(&mut *lock(&self.service)?)
    }
}
impl Drop for Dns {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

#[cfg(test)]
mod tests;
