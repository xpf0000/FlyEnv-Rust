use super::*;
use flyenv_core::{files, web_panel::owned_connection};
use std::io::{Read, Write};

pub(super) struct Plan {
    pub bin: PathBuf,
    pub version: String,
    pub settings: settings::Settings,
    pub work: tempfile::TempDir,
    pub root: PathBuf,
}
impl Plan {
    pub fn prepare(module: &TypesenseModule, bin: &Path) -> Result<Self> {
        let version = module.verified_version(bin)?;
        let settings = module.settings()?;
        let work = tempfile::Builder::new()
            .prefix("server-")
            .tempdir_in(module.owner.create_subdirectory(Path::new("runtime"))?)?;
        let plan = Self {
            bin: bin.to_owned(),
            version,
            settings,
            root: module.files_root()?,
            work,
        };
        plan.paths(module, false)?;
        let mut file = tempfile::NamedTempFile::new_in(plan.work.path())?;
        file.write_all(plan.settings.ini.as_bytes())?;
        file.persist_noclobber(plan.work.path().join("typesense.ini"))
            .map_err(|e| e.error)?;
        Ok(plan)
    }
    pub fn paths(
        &self,
        module: &TypesenseModule,
        claim: bool,
    ) -> Result<Option<flyenv_core::release_claim::ReleaseClaim>> {
        if module.files_root()? != self.root {
            return Err(Error::new(
                "ownership",
                "Typesense configuration directory changed",
            ));
        }
        let root = &self.root;
        let relative = self
            .settings
            .data
            .strip_prefix(root)
            .map_err(|_| Error::new("outsideRoot", "Invalid data directory"))?;
        for parent in self
            .settings
            .data
            .ancestors()
            .skip(1)
            .take_while(|p| *p != root)
        {
            if parent.join(".flyenv-release").try_exists()? {
                return Err(Error::new(
                    "ownership",
                    "Choose a directory outside the existing index",
                ));
            }
        }
        let log = flyenv_shared::managed::create_subdirectory_in(root, Path::new("log"))?;
        let existed = self.settings.data.try_exists()?;
        let directory = flyenv_shared::managed::create_subdirectory_in(root, relative)?;
        // The original only waits for the initial data-directory creation.
        if !existed {
            std::thread::sleep(std::time::Duration::from_millis(600));
        }
        for entry in fs::read_dir(log)? {
            files::checked_private_file(&entry?.path(), root)?;
        }
        let marker = directory.join(flyenv_core::release_claim::MARKER);
        if marker.try_exists()? {
            files::checked_private_file(&marker, root)?;
            if fs::read_to_string(marker)?.trim() != self.version {
                return Err(Error::new(
                    "dataVersion",
                    "Choose a separate data directory for this Typesense release",
                ));
            }
            private_index_tree(&directory)?;
            return Ok(None);
        }
        if fs::read_dir(&directory)?.next().is_some() {
            return Err(Error::new(
                "ownership",
                "Existing index has no verified release ownership",
            ));
        }
        if claim {
            return flyenv_core::release_claim::ReleaseClaim::create(&directory, &self.version)
                .map(Some);
        }
        Ok(None)
    }
    fn get(&self, pid: u32, path: &str, key: bool) -> Result<serde_json::Value> {
        let mut http = owned_connection(pid, self.settings.api)?;
        write!(
            http,
            "GET {path} HTTP/1.0\r\nHost: 127.0.0.1\r\nConnection: close\r\n"
        )?;
        if key {
            write!(http, "X-TYPESENSE-API-KEY: {}\r\n", self.settings.key)?;
        }
        http.write_all(b"\r\n")?;
        let mut response = String::new();
        http.take(32768).read_to_string(&mut response)?;
        let (head, body) = response
            .split_once("\r\n\r\n")
            .ok_or_else(|| Error::new("ready", "Incomplete Typesense HTTP response"))?;
        if head.split_whitespace().nth(1) != Some("200") {
            return Err(Error::new(
                "ready",
                "Typesense has not accepted the readiness request",
            ));
        }
        serde_json::from_str(body)
            .map_err(|_| Error::new("ready", "Invalid Typesense readiness response"))
    }
    pub fn ready(&self, pid: u32) -> Result<()> {
        if self.get(pid, "/health", false)?["ok"] != true
            || self.get(pid, "/debug", true)?["version"].as_str() != Some(&self.version)
        {
            return Err(Error::new(
                "ready",
                "Typesense has not confirmed the selected release",
            ));
        }
        drop(owned_connection(pid, self.settings.peer)?);
        Ok(())
    }
}

/// RocksDB snapshots may hard-link immutable tables inside one index. Before
/// handing the store to the engine, reject links that also reach outside it.
fn private_index_tree(root: &Path) -> Result<()> {
    use std::os::unix::fs::MetadataExt;
    let mut dirs = vec![root.to_path_buf()];
    let mut shared = BTreeMap::<(u64, u64), (u64, u64)>::new();
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                dirs.push(entry.path());
                continue;
            }
            if !kind.is_file() {
                return Err(Error::new(
                    "ownership",
                    "The Typesense index contains a linked or special file",
                ));
            }
            let meta = entry.metadata()?;
            if meta.nlink() > 1 {
                shared
                    .entry((meta.dev(), meta.ino()))
                    .or_insert((meta.nlink(), 0))
                    .1 += 1;
            }
        }
    }
    if shared.values().any(|(total, inside)| total != inside) {
        return Err(Error::new(
            "ownership",
            "The Typesense index contains a file linked outside its directory",
        ));
    }
    Ok(())
}
