mod legacy;
use super::*;
use flyenv_core::{files, web_panel::owned_connection};
use std::io::{Read, Write};

pub(super) enum Index {
    Known,
    Empty,
    Split(Arc<legacy::Stable>),
    Legacy(legacy::Existing),
}

impl Index {
    fn binding(&self) -> Option<Arc<legacy::Stable>> {
        match self {
            Self::Legacy(existing) => Some(existing.stable.clone()),
            Self::Split(stable) => Some(stable.clone()),
            _ => None,
        }
    }

    pub(super) fn before_launch(&self, plan: &Plan) -> Result<()> {
        plan.check_binding()?;
        match self {
            Self::Legacy(existing) => existing.before_launch(&plan.settings.data),
            Self::Split(stable) => stable.check(&plan.settings.data),
            _ => Ok(()),
        }
    }

    pub(super) fn ready(&self, plan: &Plan) -> Result<()> {
        plan.check_binding()?;
        match self {
            Self::Legacy(existing) => existing.record(&plan.settings.data, &plan.version),
            Self::Split(stable) => stable.check(&plan.settings.data),
            _ => Ok(()),
        }
    }
}

fn different_version() -> Error {
    Error::new(
        "dataVersion",
        "Choose a separate data directory for this Typesense release",
    )
}

pub(super) struct Plan {
    pub bin: PathBuf,
    pub version: String,
    pub settings: settings::Settings,
    pub work: tempfile::TempDir,
    pub root: PathBuf,
    // Owned by the active plan and a possible rollback. The engine rebuilds
    // db during boot, so its old identity must never be part of this binding.
    binding: Option<Arc<legacy::Stable>>,
}
impl Plan {
    pub(super) fn check_binding(&self) -> Result<()> {
        if let Some(stable) = &self.binding {
            stable.check(&self.settings.data)?;
        }
        Ok(())
    }

    pub fn prepare(module: &TypesenseModule, bin: &Path) -> Result<(Self, Index)> {
        let version = module.verified_version(bin)?;
        let settings = module.settings()?;
        let work = tempfile::Builder::new()
            .prefix("server-")
            .tempdir_in(module.owner.create_subdirectory(Path::new("runtime"))?)?;
        let binding = lock(&module.runtime)?
            .as_ref()
            .filter(|active| active.settings.data == settings.data)
            .and_then(|active| active.binding.clone());
        let mut plan = Self {
            bin: bin.to_owned(),
            version,
            settings,
            root: module.files_root()?,
            work,
            binding,
        };
        let index = plan.paths(module)?;
        if plan.binding.is_none() {
            plan.binding = index.binding();
        }
        let mut file = tempfile::NamedTempFile::new_in(plan.work.path())?;
        file.write_all(plan.settings.ini.as_bytes())?;
        file.persist_noclobber(plan.work.path().join("typesense.ini"))
            .map_err(|e| e.error)?;
        Ok((plan, index))
    }
    pub fn paths(&self, module: &TypesenseModule) -> Result<Index> {
        self.check_binding()?;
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
        // Only the desktop server root can contain an original FlyEnv
        // index. Never let a new empty name take an existing Raft store.
        let sibling = if cfg!(target_os = "macos") && root != &module.owner.path {
            legacy::sibling(&self.settings.data)?
        } else {
            None
        };
        if !existed
            && let Some(side) = &sibling
            && (side.try_exists()? || side.is_symlink())
        {
            return Err(legacy::unknown());
        }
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
                return Err(different_version());
            }
            private_index_tree(&directory)?;
            if sibling.is_some() {
                return legacy::Stable::marked(root, &directory).map(|s| Index::Split(Arc::new(s)));
            }
            return Ok(Index::Known);
        }
        if fs::read_dir(&directory)?.next().is_some() {
            // The original INI can specify a nested private directory.
            // Bind its root to this module's desktop server directory, then
            // verify both stores against the full path recorded by Typesense.
            let base = relative
                .iter()
                .next()
                .and_then(|v| v.to_str())
                .ok_or_else(legacy::unknown)?;
            if !cfg!(target_os = "macos")
                || !flyenv_core::user_config::desktop_default(
                    &module.owner.path,
                    &root.join(base),
                    base,
                )?
            {
                return Err(legacy::unknown());
            }
            private_index_tree(&directory)?;
            return legacy::Existing::verify(root, &directory, &self.version).map(Index::Legacy);
        }
        if let Some(side) = &sibling
            && (side.try_exists()? || side.is_symlink())
        {
            return Err(legacy::unknown());
        }
        Ok(Index::Empty)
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
