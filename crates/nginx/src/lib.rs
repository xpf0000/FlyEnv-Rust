//! Nginx operations on a dedicated, exclusively locked application prefix.
//! Call dispatch on native worker threads. Service state and download progress
//! can be queried concurrently with slow operations.
mod archive;
mod download;
mod files;
mod github;
mod scan;
mod service;

use fs2::FileExt;
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fmt,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
};

type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Serialize)]
pub struct Error {
    pub code: &'static str,
    pub message: String,
}

impl Error {
    fn new(code: &'static str, message: impl ToString) -> Self {
        Self {
            code,
            message: message.to_string(),
        }
    }
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}
impl std::error::Error for Error {}
impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        let code = match e.kind() {
            io::ErrorKind::NotFound => "missing",
            io::ErrorKind::PermissionDenied => "permission",
            io::ErrorKind::AddrInUse => "portInUse",
            _ => "io",
        };
        Self::new(code, e)
    }
}
fn lock<T>(mutex: &Mutex<T>) -> Result<MutexGuard<'_, T>> {
    mutex
        .lock()
        .map_err(|_| Error::new("internal", "worker lock poisoned"))
}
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
    transfer: Arc<download::Transfer>,
    service: Mutex<service::Service>,
    operations: Mutex<()>,
    file_write: Mutex<()>,
}

impl Backend {
    pub fn open(root: PathBuf) -> Result<Self> {
        fs::create_dir_all(&root)?;
        let parent = root.canonicalize()?;
        let root = parent.join("nginx");
        if root.is_symlink() {
            return Err(Error::new("outsideRoot", root.display()));
        }
        fs::create_dir_all(&root)?;
        let root = root.canonicalize()?;
        let marker = root.join("initialized");
        let pending = root.join("initializing");
        if !marker.try_exists()? && !pending.try_exists()? {
            for e in fs::read_dir(&root)? {
                if e?.file_name() != "instance.lock" {
                    return Err(Error::new(
                        "ownership",
                        "Choose an empty PoC data directory; this nginx directory already contains files",
                    ));
                }
            }
        }
        if root.join("instance.lock").is_symlink() {
            return Err(Error::new("outsideRoot", "instance.lock"));
        }
        let instance = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(root.join("instance.lock"))?;
        instance
            .try_lock_exclusive()
            .map_err(|e| Error::new("inUse", e))?;
        if !marker.try_exists()? && !pending.try_exists()? {
            File::create_new(&pending)?;
        }
        for sub in [
            "common",
            "common/conf",
            "common/logs",
            "common/run",
            "packages",
        ] {
            let dir = root.join(sub);
            if dir.is_symlink() {
                return Err(Error::new("outsideRoot", sub));
            }
            fs::create_dir_all(&dir)?;
            if !dir.canonicalize()?.starts_with(&root) {
                return Err(Error::new("outsideRoot", sub));
            }
        }
        if !marker.try_exists()? {
            let conf = root.join("common/conf/nginx.conf");
            if !conf.try_exists()? {
                let mut tmp = tempfile::NamedTempFile::new_in(root.join("common/conf"))?;
                tmp.write_all(include_bytes!("nginx.conf"))?;
                tmp.persist_noclobber(conf).map_err(|e| e.error)?;
            }
            fs::rename(&pending, marker)?;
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
            instance: Arc::new(instance),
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
        let target = path.canonicalize()?;
        if !target.starts_with(&self.root) || !target.is_file() {
            return Err(Error::new("outsideRoot", path.display()));
        }
        Ok(target)
    }
    fn checked_log(&self, path: &Path) -> Result<PathBuf> {
        let target = self.checked_file(path)?;
        if !target.starts_with(self.prefix().join("logs")) {
            return Err(Error::new("outsideRoot", path.display()));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if target.metadata()?.nlink() != 1 {
                return Err(Error::new(
                    "ownership",
                    "Refusing a multiply linked log or PID file",
                ));
            }
        }
        Ok(target)
    }
    pub fn dispatch(&self, method: &str, args: Value) -> Result<Value> {
        match method {
            "scan" => self.scan(&args),
            "status" => self.status(),
            "start" | "stop" | "restart" | "check" => self.control(method, &args),
            "configRead" => self.read_config(),
            "configSave" => self.save_config(arg(&args, "text")?, arg(&args, "revision")?),
            "logs" => self.logs(arg(&args, "kind")?, args.get("cursor")),
            "logClear" => self.clear_log(arg(&args, "kind")?),
            "catalog" => self.fetch_catalog(),
            "download" => self.download(arg(&args, "version")?),
            "downloadStatus" => self.transfer.snapshot(),
            "cancel" => self.transfer.cancel(),
            "uninstall" if args["confirmed"] == true => self.uninstall(arg(&args, "version")?),
            "uninstall" => Err(Error::new(
                "confirmation",
                "Confirm removal of this PoC installation",
            )),
            _ => Err(Error::new("method", method)),
        }
    }
}
