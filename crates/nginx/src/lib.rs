//! Nginx operations on a dedicated, exclusively locked application prefix.
//! Call dispatch on native worker threads. Service state and download progress
//! can be queried concurrently with slow operations.
pub const HOMEBREW_FORMULA: &str = "nginx";
pub use flyenv_shared::Error;
use flyenv_shared::{Result, lock};
mod download;
mod files;
mod github;
mod scan;
mod service;

use flyenv_shared::managed::ManagedDirectory;
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

fn arg<'a>(args: &'a Value, name: &str) -> Result<&'a str> {
    args[name]
        .as_str()
        .ok_or_else(|| Error::new("argument", name))
}

pub struct Backend {
    root: PathBuf,
    instance: Arc<File>,
    versions: Mutex<BTreeMap<PathBuf, scan::Installed>>,
    catalog: Mutex<Vec<download::Release>>,
    transfer: Arc<flyenv_core::download::Transfer>,
    service: Mutex<service::Service>,
    operations: Mutex<()>,
    file_write: Mutex<()>,
}

impl Backend {
    pub fn open(root: PathBuf) -> Result<Self> {
        let owned = ManagedDirectory::open(&root, "nginx")?;
        let root = owned.path.clone();
        for sub in [
            "common",
            "common/conf",
            "common/logs",
            "common/run",
            "packages",
        ] {
            owned.create_subdirectory(Path::new(sub))?;
        }
        if !owned.initialized()? {
            let conf = root.join("common/conf/nginx.conf");
            if !conf.try_exists()? {
                let mut tmp = tempfile::NamedTempFile::new_in(root.join("common/conf"))?;
                tmp.write_all(include_bytes!("nginx.conf"))?;
                tmp.persist_noclobber(conf).map_err(|e| e.error)?;
            }
            owned.mark_initialized()?;
        }
        // Staging directories are private to this exclusively locked prefix.
        // After a crash an interrupted install has no published package.
        for entry in fs::read_dir(root.join("packages"))? {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if (name.starts_with(".transfer-") || name.starts_with(".uninstall-"))
                && entry.file_type()?.is_dir()
            {
                fs::remove_dir_all(entry.path())?;
            }
        }
        Ok(Self {
            root,
            instance: owned.lease,
            versions: Mutex::default(),
            catalog: Mutex::default(),
            transfer: Arc::default(),
            service: Mutex::default(),
            operations: Mutex::default(),
            file_write: Mutex::default(),
        })
    }
    fn prefix(&self) -> PathBuf {
        self.root.join("common")
    }
    fn config(&self) -> PathBuf {
        self.prefix().join("conf/nginx.conf")
    }
    fn packages(&self) -> PathBuf {
        self.root.join("packages")
    }
    fn checked_file(&self, path: &Path) -> Result<PathBuf> {
        flyenv_core::files::checked_file(path, &self.root)
    }
    fn checked_log(&self, path: &Path) -> Result<PathBuf> {
        flyenv_core::files::checked_private_file(path, &self.prefix().join("logs"))
    }
    pub fn dispatch(&self, method: &str, args: Value) -> Result<Value> {
        match method {
            "scan" => self.scan(&args),
            "status" => Ok(json!(self.status()?)),
            "start" | "stop" | "restart" | "check" => self.control(method, &args),
            "configRead" => Ok(json!(self.read_config()?)),
            "configSave" => Ok(json!(
                self.save_config(arg(&args, "text")?, arg(&args, "revision")?)?
            )),
            "logs" => {
                // Unknown or malformed cursors request a fresh tail, as in the legacy wire protocol.
                let cursor = args
                    .get("cursor")
                    .and_then(|value| serde_json::from_value(value.clone()).ok());
                Ok(json!(self.logs(arg(&args, "kind")?, cursor.as_ref())?))
            }
            "logClear" => Ok(json!(self.clear_log(arg(&args, "kind")?)?)),
            "catalog" => self.fetch_catalog().map(|value| json!(value)),
            "download" => self
                .download(arg(&args, "version")?)
                .map(|value| json!(value)),
            "downloadStatus" => self.transfer.snapshot().map(|value| json!(value)),
            "cancel" => self.transfer.cancel().map(|value| json!(value)),
            "uninstall" if args["confirmed"] == true => self.uninstall(arg(&args, "version")?),
            "uninstall" => Err(Error::new(
                "confirmation",
                "Confirm removal of this PoC installation",
            )),
            _ => Err(Error::new("method", method)),
        }
    }
}
