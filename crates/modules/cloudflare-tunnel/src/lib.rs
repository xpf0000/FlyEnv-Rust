//! A local entry owns a process for its entire lifetime. No remote delete operation.
#![cfg(target_os = "macos")]
mod actions;
mod api;
mod model;
mod runtime;
use flyenv_core::files;
use flyenv_module_api::{
    files::{LogChunk, LogCursor},
    module::{LogProvider, ModuleManifest, ModuleOperation, SoftwareModule},
};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory, preferences};
use model::*;
use runtime::Runtime;
use std::{
    collections::{HashMap, HashSet},
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "cloudflare-tunnel",
    capabilities: &["logs"],
};
pub type Lease = Box<dyn Fn() -> Result<()> + Send + Sync>;
pub type Client = Arc<dyn Fn(&Path) -> Result<Lease> + Send + Sync>;
type Entitlement = Arc<dyn Fn() -> Result<bool> + Send + Sync>;
const STORE: &str = "tunnels.json";
type Instance = Arc<Mutex<Runtime>>;
pub struct Tunnels {
    owner: ManagedDirectory,
    items: Mutex<Vec<Entry>>,
    services: Mutex<HashMap<String, Instance>>,
    accounts: Mutex<HashMap<String, Arc<Mutex<()>>>>,
    zones: Mutex<HashMap<[u8; 32], Vec<Zone>>>,
    adding: Mutex<()>,
    closed: AtomicBool,
    client: Client,
    licensed: Entitlement,
}
fn missing() -> Error {
    Error::new("selection", "Tunnel or rule no longer exists")
}
fn busy() -> Error {
    Error::new("busy", "Tunnel operation in progress")
}
fn validate(items: &[Entry]) -> Result<()> {
    let mut domains = HashSet::new();
    let mut ids = HashSet::new();
    for entry in items {
        let item = &entry.item;
        api::validate_id(&item.account_id)?;
        for id in std::iter::once(&item.id).chain(item.dns.iter().map(|r| &r.id)) {
            api::validate_id(id)?;
            if !ids.insert(id.to_ascii_lowercase()) {
                return Err(Error::new("id", "Duplicate identifier"));
            }
        }
        for rule in &item.dns {
            rule.validate()?;
            if !domains.insert(rule.domain()) {
                return Err(Error::new("duplicate", "Online domain already exists"));
            }
        }
    }
    Ok(())
}
/// The desktop converter checks the actual model and rules without opening
/// a module, contacting an API, loading a license or starting a process.
pub fn validate_desktop_entries(data: &serde_json::Value) -> Result<()> {
    let entries: Vec<Entry> = serde_json::from_value(data.clone())
        .map_err(|_| Error::new("config", "Cannot read tunnel settings"))?;
    validate(&entries)?;
    for entry in entries {
        if entry.item.tunnel_name.is_empty() {
            api::tunnel_name(&entry.api_token)?;
        }
    }
    Ok(())
}
impl Tunnels {
    pub fn new(root: &Path, client: Client, licensed: Entitlement) -> Result<Self> {
        let owner = ManagedDirectory::open(root, MANIFEST.type_flag)?;
        fs::set_permissions(&owner.path, fs::Permissions::from_mode(0o700))?;
        let file = owner.path.join(STORE);
        if file.is_symlink() || file.try_exists()? {
            files::checked_private_file(&file, &owner.path)?;
        }
        let mut items: Vec<Entry> = preferences::read(&owner.path, STORE)
            .map_err(|_| Error::new("config", "Cannot read tunnel settings"))?;
        validate(&items)?;
        for entry in &mut items {
            if entry.item.tunnel_name.is_empty() {
                entry.item.tunnel_name = api::tunnel_name(&entry.api_token)?;
            }
        }
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            items: Mutex::new(items),
            client,
            licensed,
            services: Default::default(),
            accounts: Default::default(),
            zones: Default::default(),
            adding: Default::default(),
            closed: Default::default(),
        })
    }
    fn open(&self) -> Result<()> {
        if self.closed.load(Ordering::Acquire) {
            Err(Error::new("shutdown", "Tunnel manager is closing"))
        } else {
            Ok(())
        }
    }
    fn entry(&self, id: &str) -> Result<Entry> {
        lock(&self.items)?
            .iter()
            .find(|e| e.item.id == id)
            .cloned()
            .ok_or_else(missing)
    }
    fn instance(&self, id: &str) -> Result<Instance> {
        let mut all = lock(&self.services)?;
        self.open()?;
        self.entry(id)?;
        Ok(all.entry(id.to_string()).or_default().clone())
    }
    fn state(&self) -> Result<State> {
        let mut items = lock(&self.items)?
            .iter()
            .map(|e| e.item.clone())
            .collect::<Vec<_>>();
        let all = lock(&self.services)?;
        for item in &mut items {
            if let Some(service) = all.get(&item.id) {
                match service.try_lock() {
                    Ok(mut s) => item.pid = s.pid()?,
                    Err(std::sync::TryLockError::WouldBlock) => item.busy = true,
                    Err(_) => return Err(busy()),
                }
            }
        }
        Ok(State {
            items,
            licensed: (self.licensed)()?,
        })
    }
    fn save(&self, change: impl FnOnce(&mut Vec<Entry>) -> Result<()>) -> Result<()> {
        let mut current = lock(&self.items)?;
        let mut next = current.clone();
        change(&mut next)?;
        validate(&next)?;
        preferences::write(&self.owner.path, STORE, &next).map_err(|e| Error::new("save", e))?;
        *current = next;
        Ok(())
    }
    fn log_path(&self, kind: &str) -> Result<PathBuf> {
        let id = kind
            .strip_suffix("-error")
            .or_else(|| kind.strip_suffix("-out"))
            .ok_or_else(missing)?;
        self.entry(id)?;
        Ok(self.owner.path.join(format!("{kind}.log")))
    }
}
impl LogProvider for Tunnels {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        files::read_log(&self.log_path(kind)?, &self.owner.path, kind, cursor)
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        files::clear_log(&self.log_path(kind)?, &self.owner.path, kind)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        files::clear_module_log(&self.log_path(kind)?, &self.owner.path, kind, Some(id))
    }
}
impl SoftwareModule for Tunnels {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("state", |_: Empty| self.state()),
            ModuleOperation::new("zones", |req: Zones| self.zones(req)),
            ModuleOperation::new("add", |req: Add| self.add(req)),
            ModuleOperation::new("edit", |req: Edit| self.edit(req)),
            ModuleOperation::new("changeRule", |req: Change| self.change(req)),
            ModuleOperation::new("delete", |req: Delete| self.delete(req)),
            ModuleOperation::new("control", |req: Control| self.control(req)),
            ModuleOperation::new("copyToken", |req: CopyToken| self.copy_token(req)),
        ]
    }
    fn shutdown(&self) -> Result<()> {
        self.closed.store(true, Ordering::Release);
        let instances = lock(&self.services)?.values().cloned().collect::<Vec<_>>();
        std::thread::scope(|scope| {
            let jobs = instances
                .into_iter()
                .map(|service| scope.spawn(move || lock(&service)?.stop()))
                .collect::<Vec<_>>();
            let mut result = Ok(());
            for job in jobs {
                result = result.and(job.join().unwrap_or_else(|_| Err(busy())))
            }
            result
        })
    }
}
impl Drop for Tunnels {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
#[cfg(test)]
mod tests;
