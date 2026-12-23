//! Hermes has a gateway owned by the external CLI. It is not a FlyEnv group service.
use super::{Check, ConfigPath, Empty, Paths, SearchPath, config, discovery, logs, terminal};
use flyenv_core::files;
use flyenv_module_api::{
    files::{ConfigFile, LogChunk, LogCursor},
    module::{ConfigProvider, LogProvider, ModuleManifest, ModuleOperation, SoftwareModule},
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
mod skills;
mod tasks;
#[cfg(test)]
mod tests;

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "hermes",
    capabilities: &["terminal", "config", "logs"],
};
pub struct Hermes {
    root: PathBuf,
    search: Arc<SearchPath>,
    cache: Arc<VersionCache>,
    scans: ScanControl,
    terminals: Arc<TerminalManager>,
    gateway: Mutex<()>,
    sessions: Mutex<Vec<Session>>,
    skills: skills::Catalog,
}
fn invalid() -> Error {
    Error::new("selection", "Refresh the Hermes selection")
}
fn failed() -> Error {
    Error::new("cli", "Hermes did not complete this operation")
}

impl Hermes {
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
            sessions: Default::default(),
            skills: Default::default(),
        }
    }
    fn paths(&self) -> Result<Paths> {
        let (home, fixture) = Paths::profile_home(&self.root)?;
        let config = home.join(".hermes");
        let files = ["config.yaml", ".env", "SOUL.md"]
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
        let mut cmd = Command::new(discovery::named_command("hermes", &paths)?);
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
    fn list_sessions(&self) -> Result<Vec<Session>> {
        let mut sessions = lock(&self.sessions)?;
        let list = parse_sessions(&self.run(&["sessions", "list"])?);
        sessions.clone_from(&list);
        Ok(list)
    }
}

impl SoftwareModule for Hermes {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn config(&self) -> Option<&dyn ConfigProvider> {
        Some(self)
    }
    fn logs(&self) -> Option<&dyn LogProvider> {
        Some(self)
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        let mut operations = vec![
            ModuleOperation::new("checkInstalled", |req: Check| {
                discovery::probe(
                    discovery::Tool::Hermes,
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
            ModuleOperation::new("logFiles", |_: Empty| logs::list(&self.paths()?)),
            ModuleOperation::new("listSessions", |_: Empty| self.list_sessions()),
            ModuleOperation::new("gatewayStatus", |_: Empty| self.status()),
            ModuleOperation::new("setGateway", |req: gateway::Change| self.gateway(req)),
            ModuleOperation::new("openTerminal", |req: tasks::Request| self.open(req)),
        ];
        operations.extend(self.skill_operations());
        operations
    }
}

impl ConfigProvider for Hermes {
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
impl LogProvider for Hermes {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let (file, root) = logs::target(&self.paths()?, kind)?;
        files::read_log(&file, &root, kind, cursor)
    }
    fn clear(&self, _: &str) -> Result<LogChunk> {
        Err(Error::new(
            "confirmation",
            "Confirm the selected Hermes log",
        ))
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let (file, root) = logs::target(&self.paths()?, kind)?;
        files::clear_module_log(&file, &root, kind, Some(id))
    }
}

#[derive(Clone, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
struct Session {
    name: String,
    last_active: String,
    src: String,
    id: String,
}

fn parse_sessions(text: &str) -> Vec<Session> {
    if text.trim_start().starts_with("No sessions found") {
        return vec![];
    }
    let Ok(split) = regex::Regex::new(r"\s{3,}") else {
        return vec![];
    };
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.contains('─') || (line.starts_with("Preview") && line.contains("Last Active"))
            {
                return None;
            }
            let mut parts: Vec<_> = split.split(line).filter(|s| !s.is_empty()).collect();
            if parts.len() < 4 {
                return None;
            }
            Some(Session {
                id: parts.pop()?.into(),
                src: parts.pop()?.into(),
                last_active: parts.pop()?.into(),
                name: parts.join(" "),
            })
        })
        .collect()
}
