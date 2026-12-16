//! App-owned MCP service for the macOS desktop.
#![cfg(target_os = "macos")]
use flyenv_module_api::{
    module::{LogProvider, ModuleManifest, ModuleOperation, ServiceProvider, SoftwareModule},
    service::{Phase, ServiceAction, ServiceStatus},
};
use flyenv_platform::command::check_active;
use flyenv_shared::{Error, Result, lock};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

mod approval;
mod audit;
mod bridge;
pub mod catalog;
mod config;
mod rpc;
mod transport;
use catalog::CATALOG;
use config::Config;
use transport::Listener;

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "mcp",
    capabilities: &["service", "logs"],
};
/// None rechecks current permission. Some also asks for approval if required,
/// checking the captured installation before granting persistent permission.
pub type PluginAuthorization<'a> = dyn Fn(Option<&dyn Fn() -> bool>) -> Result<()> + 'a;
pub trait Backend: Send + Sync {
    fn plugin_tools(&self) -> Result<Vec<Value>>;
    /// Return the tool result and its separate content-free persistent projection.
    /// The callback checks permission both before confirmation and at dispatch.
    fn plugin_call(
        &self,
        name: &str,
        args: &Value,
        authorize: &PluginAuthorization<'_>,
    ) -> Result<Option<(Value, Value)>>;
    fn revision(&self, name: &str, args: &Value) -> Result<Option<String>>;
    fn invoke(&self, name: &str, args: &Value, mask: bool, expected: Option<&str>)
    -> Result<Value>;
    fn register_client(&self, client: &str, url: &str, token: &str) -> Result<bool>;
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Client {
    client: String,
    #[serde(rename = "expectedUrl")]
    expected_url: Option<String>,
    #[serde(rename = "expectedToken")]
    expected_token: Option<String>,
}

#[derive(Default)]
struct Changes {
    revision: u64,
    // Only catalog flags and the Sites owner may appear. A later observation
    // of one flag coalesces all earlier notifications of the same kind.
    revisions: std::collections::BTreeMap<(String, &'static str), u64>,
}
impl Changes {
    fn mark(&mut self, flag: &str, kind: &'static str) {
        self.revision += 1;
        self.revisions
            .insert((flag.to_owned(), kind), self.revision);
    }
    fn observe(&mut self, name: &str, args: &Value) {
        match name {
            "create_site" | "update_site" | "delete_site" => {
                self.mark("hosts", "sites");
                for engine in ["apache", "nginx", "caddy", "frankenphp", "php", "tomcat"] {
                    self.mark(engine, "status")
                }
            }
            "install_service" | "start_service" | "stop_service" | "restart_service" => {
                if let Some(flag) = args["flag"]
                    .as_str()
                    .filter(|flag| CATALOG.queryable.iter().any(|f| f == flag))
                {
                    self.mark(
                        flag,
                        if name == "install_service" {
                            "installed"
                        } else {
                            "status"
                        },
                    );
                }
            }
            _ => (),
        }
    }
    fn snapshot(&self) -> Vec<Value> {
        self.revisions.iter().map(|((module,kind),revision)|json!({"module":module,"kind":kind,"revision":revision})).collect()
    }
}
struct Runtime {
    changes: Mutex<Changes>,
    root: PathBuf,
    settings: Mutex<Config>,
    backend: Arc<dyn Backend>,
    queue: approval::Queue,
    epoch: AtomicU64,
}
impl Runtime {
    fn known(&self, name: &str) -> bool {
        CATALOG.tool(name).is_some()
            || self
                .backend
                .plugin_tools()
                .is_ok_and(|tools| tools.iter().any(|tool| tool["name"] == name))
    }
    fn cancel(&self) {
        self.epoch.fetch_add(1, Ordering::AcqRel);
        self.queue.cancel()
    }
    fn tools(&self) -> Result<Vec<Value>> {
        let mut tools:Vec<Value>=CATALOG.ui.iter().map(|name|{
            let risky=CATALOG.risky.contains(name);
            json!({"name":name,"risky":risky,"readOnly":!risky,"pluginId":"","pluginName":"","description":"","descriptionZh":""})
        }).collect();
        for mut tool in self.backend.plugin_tools()? {
            if let Some(fields) = tool.as_object_mut() {
                fields.remove("inputSchema");
            }
            tools.push(tool);
        }
        Ok(tools)
    }
    fn register(&self, r: Client) -> Result<bool> {
        let cfg = self.config()?;
        let host = if cfg.allow_remote && !matches!(cfg.host.as_str(), "0.0.0.0" | "::" | "[::]") {
            cfg.host.as_str()
        } else {
            "127.0.0.1"
        };
        let host = if host.parse::<std::net::Ipv6Addr>().is_ok() {
            format!("[{host}]")
        } else {
            host.to_owned()
        };
        let url = format!("http://{host}:{}", cfg.port);
        match (&r.expected_url, &r.expected_token) {
            (None, None) => (),
            (Some(server), Some(token)) if server == &url && token == &cfg.token => (),
            _ => {
                return Err(Error::new(
                    "mcp_config_changed",
                    "MCP connection settings changed",
                ));
            }
        }
        self.backend.register_client(&r.client, &url, &cfg.token)
    }
}
#[derive(Default)]
struct State {
    listener: Option<Listener>,
    generation: u64,
    error: Option<String>,
}
impl State {
    fn status(&self) -> ServiceStatus {
        let running = self.listener.as_ref().is_some_and(Listener::running);
        ServiceStatus {
            generation: self.generation,
            state: if running {
                Phase::Running
            } else if self.error.is_some() {
                Phase::Error
            } else {
                Phase::Stopped
            },
            error: self.error.clone(),
            ..Default::default()
        }
    }
}
pub struct Mcp {
    runtime: Arc<Runtime>,
    state: Mutex<State>,
}
impl Mcp {
    pub fn new(root: &Path, backend: Arc<dyn Backend>) -> Result<Self> {
        let config = Config::load(root)?;
        Ok(Self {
            runtime: Arc::new(Runtime {
                changes: Default::default(),
                root: root.to_owned(),
                settings: Mutex::new(config),
                backend,
                queue: Default::default(),
                epoch: AtomicU64::new(0),
            }),
            state: Default::default(),
        })
    }
    pub fn auto_start(root: &Path) -> Result<bool> {
        if !root.join("mcp.json").try_exists()? {
            return Ok(false);
        }
        Config::load(root).map(|c| c.auto_start)
    }
    fn status_value(&self, action: Option<ServiceAction>) -> Result<Value> {
        let status = match action {
            Some(a) => self.control(a, None)?,
            None => self.status()?,
        };
        Ok(
            json!({"running":status.state==Phase::Running, "changes":lock(&self.runtime.changes)?.snapshot()}),
        )
    }
}
impl ServiceProvider for Mcp {
    fn status(&self) -> Result<ServiceStatus> {
        Ok(lock(&self.state)?.status())
    }
    fn control(&self, action: ServiceAction, _bin: Option<&Path>) -> Result<ServiceStatus> {
        let mut state = lock(&self.state)?;
        if matches!(action,ServiceAction::RestartSaved{generation} if generation!=state.generation)
        {
            return Err(Error::new("selection", "MCP service changed"));
        }
        if !matches!(action, ServiceAction::Start | ServiceAction::StartVersion) {
            self.runtime.cancel();
            if let Some(mut listener) = state.listener.take() {
                listener.stop()
            }
            state.generation += 1;
            state.error = None;
        }
        if action != ServiceAction::Stop && state.status().state != Phase::Running {
            check_active()?;
            state.generation += 1;
            let cfg = self.runtime.config()?;
            match Listener::start(self.runtime.clone(), &cfg) {
                Ok(listener) => {
                    state.listener = Some(listener);
                    state.error = None
                }
                Err(e) => {
                    state.error = Some(e.message.clone());
                    return Err(e);
                }
            }
        }
        Ok(state.status())
    }
}

impl SoftwareModule for Mcp {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn service(&self) -> Option<&dyn ServiceProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    fn shutdown(&self) -> Result<()> {
        self.control(ServiceAction::Stop, None).map(|_| ())
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        let rt = &self.runtime;
        vec![
            ModuleOperation::new("getConfig", move |_: Empty| Ok(rt.config()?.wire())),
            ModuleOperation::new("setConfig", move |r: config::Patch| rt.patch(r)),
            ModuleOperation::new("status", |_: Empty| self.status_value(None)),
            ModuleOperation::new("start", |_: Empty| {
                self.status_value(Some(ServiceAction::Start))
            }),
            ModuleOperation::new("stop", |_: Empty| {
                self.status_value(Some(ServiceAction::Stop))
            }),
            ModuleOperation::new("listTools", move |_: Empty| rt.tools()),
            ModuleOperation::new("setToolsEnabled", move |r: config::Enable| rt.enable(r)),
            ModuleOperation::new("getBridgePath", move |_: Empty| bridge::ensure(&rt.root)),
            ModuleOperation::new("oneClick", move |r: Client| rt.register(r)),
            ModuleOperation::new("pendingApproval", move |_: Empty| rt.queue.pending()),
            ModuleOperation::new("answerApproval", move |r: approval::Answer| {
                rt.queue.answer(r)
            }),
        ]
    }
}
