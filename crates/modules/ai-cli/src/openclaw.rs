//! OpenClaw has a gateway owned by the external CLI. It is not a FlyEnv group service.
use super::{Check, ConfigPath, Empty, Paths, SearchPath, config, discovery, terminal};
use flyenv_module_api::{
    files::ConfigFile,
    module::{ConfigProvider, ModuleManifest, ModuleOperation, SoftwareModule},
};
use flyenv_platform::{
    command::{catalog_output, check_active, isolated_output},
    scan::ScanControl,
    version_cache::VersionCache,
};
use flyenv_shared::{Error, Result, lock};
use flyenv_terminal::TerminalManager;
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex},
    time::Duration,
};

mod gateway;
mod tasks;
#[cfg(test)]
mod tests;

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "openclaw",
    capabilities: &["terminal", "config"],
};
pub struct OpenClaw {
    root: PathBuf,
    search: Arc<SearchPath>,
    cache: Arc<VersionCache>,
    scans: ScanControl,
    terminals: Arc<TerminalManager>,
    gateway: Mutex<()>,
}
fn invalid() -> Error {
    Error::new("selection", "Refresh the OpenClaw selection")
}
fn failed() -> Error {
    Error::new("cli", "OpenClaw did not complete this operation")
}

impl OpenClaw {
    pub fn new(
        root: &Path,
        search: Arc<SearchPath>,
        cache: Arc<VersionCache>,
        terminals: Arc<TerminalManager>,
    ) -> Self {
        Self {
            root: root.into(),
            search,
            cache,
            terminals,
            scans: Default::default(),
            gateway: Default::default(),
        }
    }
    fn paths(&self) -> Result<Paths> {
        let (home, fixture) = Paths::profile_home(&self.root)?;
        let config = home.join(".openclaw");
        let files = ["openclaw.json"]
            .into_iter()
            .map(|name| (name, config.join(name)))
            .collect();
        Ok(Paths {
            home,
            fixture,
            files,
            config: config.clone(),
            data: config,
            mcp: PathBuf::new(),
            search: vec![],
        })
    }
    fn profile(&self, force: bool) -> Result<Paths> {
        let mut paths = self.paths()?;
        if !paths.fixture {
            paths.search = self.search.resolve(force)?;
        }
        Ok(paths)
    }
    fn run(&self, args: &[&str]) -> Result<String> {
        let paths = self.profile(false)?;
        let mut cmd = Command::new(tasks::binary(&paths)?);
        cmd.current_dir(&paths.home).args(args);
        if paths.fixture {
            cmd.env_clear();
        }
        cmd.envs(terminal::environment(&paths)?);
        let timeout = Duration::from_secs(25);
        let output = if paths.fixture {
            isolated_output(&mut cmd, timeout, check_active)
        } else {
            catalog_output(&mut cmd, timeout)
        }
        .map_err(|_| failed())?;
        if !output.status.success() {
            return Err(failed());
        }
        let mut bytes = output.stdout;
        if !output.stderr.is_empty() {
            bytes.push(b'\n');
            bytes.extend(output.stderr);
        }
        Ok(String::from_utf8_lossy(&bytes).trim().to_owned())
    }
}
impl SoftwareModule for OpenClaw {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("checkInstalled", |req: Check| {
                discovery::probe(
                    discovery::Tool::OpenClaw,
                    &self.profile(req.force)?,
                    &self.cache,
                    &self.scans,
                    req.force,
                )
            }),
            ModuleOperation::new("getConfigPath", |_: Empty| {
                Ok(self
                    .paths()?
                    .files
                    .into_iter()
                    .enumerate()
                    .map(|(index, (name, path))| ConfigPath {
                        index: index as u32,
                        name,
                        path,
                    })
                    .collect::<Vec<_>>())
            }),
            ModuleOperation::new("gatewayStatus", |req: Check| self.status(req.force)),
            ModuleOperation::new("setGateway", |req: gateway::Change| self.gateway(req)),
            ModuleOperation::new("openTerminal", |req: tasks::Request| self.open(req)),
        ]
    }
}

impl ConfigProvider for OpenClaw {
    fn read(&self) -> Result<ConfigFile> {
        self.read_target("")
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        config::read_target(&self.paths()?, target)
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&config::EDIT)?;
        config::save(&self.paths()?, text, revision)
    }
}
