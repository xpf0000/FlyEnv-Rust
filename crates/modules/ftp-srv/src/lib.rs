//! ftp-srv has no installation or OS service. One module owns its in-process listener.
#![cfg(target_os = "macos")]
mod server;
mod users;
use flyenv_module_api::module::{ModuleManifest, ModuleOperation, SoftwareModule};
use flyenv_platform::{command::command_output, interfaces};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use rand::distr::{Alphanumeric, SampleString};
use serde::{Deserialize, Serialize};
use server::Server;
use std::{
    fs,
    net::{Ipv4Addr, SocketAddr},
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
    sync::{Arc, Mutex},
    time::Duration,
};
use users::{Save, Store, Target, User};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "ftp-srv",
    capabilities: &[],
};
type Accounts = Arc<dyn Fn() -> Result<Vec<User>> + Send + Sync>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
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
#[derive(Serialize)]
struct State {
    users: Vec<User>,
    revision: String,
    running: bool,
    port: u16,
    addresses: Vec<Ipv4Addr>,
}
pub struct FtpSrv {
    store: Arc<Store>,
    server: Mutex<Option<Server>>,
    address: SocketAddr,
}

fn password() -> String {
    Alphanumeric.sample_string(&mut rand::rng(), 16)
}

impl FtpSrv {
    pub fn new(root: &Path) -> Result<Self> {
        let owner = ManagedDirectory::open(root, MANIFEST.type_flag)?;
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        owner.mark_initialized()?;
        Ok(Self {
            store: Arc::new(Store::new(owner)),
            server: Default::default(),
            address: (Ipv4Addr::UNSPECIFIED, 21).into(),
        })
    }
    fn running(&self) -> Result<bool> {
        Ok(lock(&self.server)?.as_ref().is_some_and(Server::running))
    }
    fn state(&self) -> Result<State> {
        let (users, revision) = self.store.list()?;
        Ok(State {
            users,
            revision,
            running: self.running()?,
            port: self.address.port(),
            addresses: interfaces::addresses(),
        })
    }
    fn stop(current: &mut Option<Server>) -> Result<()> {
        if let Some(s) = current {
            s.stop()?;
        }
        *current = None;
        Ok(())
    }
    fn control(&self, req: Control) -> Result<bool> {
        let mut current = self
            .server
            .try_lock()
            .map_err(|_| Error::new("busy", "FTP operation in progress"))?;
        match req.action {
            Action::Stop => {
                Self::stop(&mut current)?;
                return Ok(true);
            }
            Action::Start => {
                if let Some(server) = current.as_ref()
                    && server.running()
                {
                    return server.ensure_started();
                }
                Self::stop(&mut current)?;
            }
            Action::Restart => Self::stop(&mut current)?,
        }
        let store = self.store.clone();
        store.list()?;
        flyenv_platform::command::check_active()?;
        *current = Some(Server::start(
            self.address,
            Arc::new(move || store.list().map(|v| v.0)),
        )?);
        Ok(true)
    }
    fn remove(&self, req: Target) -> Result<bool> {
        let current = lock(&self.server)?;
        // New logins must see the revoked user before we drain old connections.
        self.store.remove(&req)?;
        if let Some(server) = current.as_ref() {
            server.disconnect(&req.user).map_err(|_| {
                Error::new(
                    "disconnect",
                    "Account removed. Stop FTP to close remaining sessions.",
                )
            })?;
        }
        Ok(true)
    }
    fn open(&self, req: Target) -> Result<bool> {
        let path = self.store.directory(&req)?;
        Ok(command_output(
            Command::new("/usr/bin/open").arg(path),
            Duration::from_secs(8),
        )?
        .status
        .success())
    }
}
impl SoftwareModule for FtpSrv {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("state", |_: Empty| self.state()),
            ModuleOperation::new("running", |_: Empty| self.running()),
            ModuleOperation::new("control", |req: Control| self.control(req)),
            ModuleOperation::new("password", |_: Empty| Ok(password())),
            ModuleOperation::new("open", |req: Target| self.open(req)),
            ModuleOperation::new("save", |req: Save| {
                // Serialize recreation with deletion through its final disconnect.
                let _current = lock(&self.server)?;
                self.store.save(req)
            }),
            ModuleOperation::new("remove", |req: Target| self.remove(req)),
        ]
    }
    fn shutdown(&self) -> Result<()> {
        Self::stop(&mut *lock(&self.server)?)
    }
}
impl Drop for FtpSrv {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
#[cfg(test)]
mod tests;
