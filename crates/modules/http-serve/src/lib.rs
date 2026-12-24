//! Local static directory sharing through the original Http Serve entry.
#![cfg(target_os = "macos")]

mod http;
mod index;
mod interfaces;
mod qr;
mod root;
mod runtime;

use base64::{Engine, engine::general_purpose::STANDARD};
use flyenv_module_api::module::{ModuleManifest, ModuleOperation, SoftwareModule};
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory, preferences};
use runtime::Server;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};
use tokio::runtime::{Builder, Runtime};

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "httpserver",
    capabilities: &[],
};
const SETTINGS: &str = "directories.json";

pub struct HttpServe {
    owner: ManagedDirectory,
    state: Mutex<State>,
}

struct State {
    configured: Vec<PathBuf>,
    displayed: Vec<PathBuf>,
    manually_stopped: BTreeSet<PathBuf>,
    servers: BTreeMap<PathBuf, Server>,
    runtime: Option<Runtime>,
}

#[derive(Serialize)]
struct Row {
    path: PathBuf,
    run: bool,
    port: u16,
    host: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    path: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LinkTarget {
    path: PathBuf,
    url: String,
    #[serde(default)]
    export: bool,
}

impl HttpServe {
    pub fn new(root: &Path) -> Result<Self> {
        let owner = ManagedDirectory::open(root, MANIFEST.type_flag)?;
        let mut configured: Vec<PathBuf> = preferences::read(&owner.path, SETTINGS)
            .map_err(|error| Error::new("preferences", error))?;
        let mut seen = BTreeSet::new();
        configured.retain(|path| path.is_absolute() && seen.insert(path.clone()));
        owner.mark_initialized()?;
        Ok(Self {
            owner,
            state: Mutex::new(State {
                displayed: configured.clone(),
                configured,
                manually_stopped: BTreeSet::new(),
                servers: BTreeMap::new(),
                runtime: None,
            }),
        })
    }

    fn add_directories(&self, paths: &[PathBuf]) -> Result<()> {
        let paths = paths.iter().filter_map(|path| {
            if !path.is_absolute() {
                return None;
            }
            let path = path.canonicalize().ok()?;
            (path.is_dir() && path.to_str().is_some()).then_some(path)
        });
        let mut state = lock(&self.state)?;
        let mut failure = None;
        for path in paths {
            if state.configured.contains(&path) {
                continue;
            }
            let mut configured = state.configured.clone();
            configured.insert(0, path.clone());
            if let Err(error) = preferences::write(&self.owner.path, SETTINGS, &configured) {
                failure.get_or_insert_with(|| Error::new("preferences", error));
                continue;
            }
            state.configured = configured;
            state.displayed.push(path.clone());
            if let Err(error) = state.start(&path) {
                failure.get_or_insert(error);
            }
        }
        match failure {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn list(&self) -> Result<Vec<Row>> {
        Ok(lock(&self.state)?.rows())
    }

    fn start(&self, target: Target) -> Result<Vec<Row>> {
        let mut state = lock(&self.state)?;
        state.start(&target.path)?;
        Ok(state.rows())
    }

    fn stop(&self, target: Target) -> Result<Vec<Row>> {
        let mut state = lock(&self.state)?;
        state.require(&target.path)?;
        state.stop(&target.path);
        Ok(state.rows())
    }

    fn remove(&self, target: Target) -> Result<Vec<Row>> {
        let mut state = lock(&self.state)?;
        state.require(&target.path)?;
        state.stop(&target.path);
        let mut configured = state.configured.clone();
        configured.retain(|path| path != &target.path);
        preferences::write(&self.owner.path, SETTINGS, &configured)
            .map_err(|error| Error::new("preferences", error))?;
        state.configured = configured;
        state.displayed.retain(|path| path != &target.path);
        state.manually_stopped.remove(&target.path);
        Ok(state.rows())
    }

    fn reveal(&self, target: Target) -> Result<PathBuf> {
        lock(&self.state)?.require(&target.path)?;
        verify_directory(&target.path)?;
        Ok(target.path)
    }

    fn qr(&self, target: LinkTarget) -> Result<String> {
        let mut state = lock(&self.state)?;
        state.require(&target.path)?;
        let server = state
            .servers
            .get_mut(&target.path)
            .filter(|server| server.urls.contains(&target.url))
            .ok_or_else(|| Error::new("selection", "Choose a running Http Serve link"))?;
        // Only the live listener holds prepared exports, bounded by its published URLs.
        if target.export
            && let Some(image) = server.exports.get(&target.url)
        {
            return Ok(image.clone());
        }
        let size = if target.export { 300 } else { 240 };
        let png = qr::png(&target.url, size)?;
        let image = format!("data:image/png;base64,{}", STANDARD.encode(png));
        if target.export {
            server.exports.insert(target.url, image.clone());
        }
        Ok(image)
    }

    fn stop_all(&self) -> Result<()> {
        let mut state = lock(&self.state)?;
        if let Some(runtime) = state.runtime.take() {
            for (_, server) in std::mem::take(&mut state.servers) {
                server.close(&runtime);
            }
            runtime.shutdown_timeout(Duration::from_secs(3));
        }
        Ok(())
    }
}

impl State {
    fn rows(&self) -> Vec<Row> {
        self.displayed
            .iter()
            .map(|path| {
                let server = self.servers.get(path);
                Row {
                    path: path.clone(),
                    run: server.is_some(),
                    port: server.map_or(0, |server| server.port),
                    host: server
                        .map(|server| server.urls.clone())
                        .or_else(|| (!self.manually_stopped.contains(path)).then(Vec::new)),
                }
            })
            .collect()
    }

    fn require(&self, path: &Path) -> Result<()> {
        if self.configured.iter().any(|candidate| candidate == path) {
            Ok(())
        } else {
            Err(Error::new(
                "selection",
                "Choose a registered Http Serve directory",
            ))
        }
    }

    fn start(&mut self, path: &Path) -> Result<()> {
        self.require(path)?;
        verify_directory(path)?;
        if self.runtime.is_none() {
            self.runtime = Some(
                Builder::new_multi_thread()
                    .worker_threads(1)
                    .enable_all()
                    .build()?,
            );
        }
        let runtime = self
            .runtime
            .as_ref()
            .ok_or_else(|| Error::new("internal", "Missing HTTP runtime"))?;
        let next = Server::start(runtime, path)?;
        if let Some(previous) = self.servers.insert(path.to_owned(), next) {
            previous.close(runtime);
        }
        self.manually_stopped.remove(path);
        Ok(())
    }

    fn stop(&mut self, path: &Path) {
        if let Some(server) = self.servers.remove(path)
            && let Some(runtime) = &self.runtime
        {
            server.close(runtime);
        }
        self.manually_stopped.insert(path.to_owned());
    }
}

fn verify_directory(path: &Path) -> Result<()> {
    if path.canonicalize().ok().as_deref() == Some(path) && path.is_dir() {
        Ok(())
    } else {
        Err(Error::new(
            "path",
            format!("Http Serve cannot open {}", path.display()),
        ))
    }
}

impl SoftwareModule for HttpServe {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }

    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("list", |_: Empty| self.list()),
            ModuleOperation::new("start", |target: Target| self.start(target)),
            ModuleOperation::new("stop", |target: Target| self.stop(target)),
            ModuleOperation::new("remove", |target: Target| self.remove(target)),
            ModuleOperation::new("rootPath", |target: Target| self.reveal(target)),
            ModuleOperation::new("qr", |target: LinkTarget| self.qr(target)),
        ]
    }

    fn add_selected_directories(&self, paths: &[PathBuf]) -> Result<()> {
        self.add_directories(paths)
    }

    fn shutdown(&self) -> Result<()> {
        self.stop_all()
    }
}

impl Drop for HttpServe {
    fn drop(&mut self) {
        let _ = self.stop_all();
    }
}
