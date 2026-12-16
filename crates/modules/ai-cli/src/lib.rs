//! Independently registered AI clients with shared CLI discovery and managed terminals.
#![cfg(target_os = "macos")]
mod cli;
pub mod hermes;
mod gateway_task;
pub mod openclaw;
mod logs;
mod plugins;
mod skills;
mod stats;
use cli::run_cli;
mod config;
mod discovery;
mod mcp;
mod paths;
mod search;
mod sessions;
pub use search::SearchPath;
mod terminal;
use flyenv_module_api::module::{ModuleManifest, ModuleOperation, SoftwareModule};
use flyenv_platform::{scan::ScanControl, version_cache::VersionCache};
use flyenv_shared::{Error, Result};
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions, TerminalManager};
use paths::Paths;
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

mod kimi {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "kimi",
        capabilities: &["terminal", "config", "logs"],
    };
}
mod claude_code {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "claudeCode",
        capabilities: &["terminal", "config"],
    };
}
mod codex {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "codex",
        capabilities: &["terminal", "config"],
    };
}
mod open_code {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "openCode",
        capabilities: &["terminal", "config"],
    };
}
mod antigravity {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "antigravity",
        capabilities: &["terminal", "config"],
    };
}
mod copilot_cli {
    use super::ModuleManifest;
    pub const MANIFEST: ModuleManifest = ModuleManifest {
        type_flag: "copilotCli",
        capabilities: &["terminal", "config"],
    };
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Client {
    Kimi,
    ClaudeCode,
    Codex,
    OpenCode,
    Antigravity,
    CopilotCli,
}
pub const CLIENTS: [Client; 6] = [
    Client::Kimi,
    Client::ClaudeCode,
    Client::Codex,
    Client::OpenCode,
    Client::Antigravity,
    Client::CopilotCli,
];
impl Client {
    pub fn manifest(self) -> ModuleManifest {
        match self {
            Self::Kimi => kimi::MANIFEST,
            Self::ClaudeCode => claude_code::MANIFEST,
            Self::Codex => codex::MANIFEST,
            Self::OpenCode => open_code::MANIFEST,
            Self::Antigravity => antigravity::MANIFEST,
            Self::CopilotCli => copilot_cli::MANIFEST,
        }
    }
    fn install(self) -> &'static str {
        match self {
            Self::Kimi => "curl -fsSL https://code.kimi.com/kimi-code/install.sh | bash",
            Self::ClaudeCode => "curl -fsSL https://claude.ai/install.sh | bash",
            Self::Codex => "curl -fsSL https://chatgpt.com/codex/install.sh | sh",
            Self::OpenCode => "npm install -g opencode-ai",
            Self::Antigravity => "curl -fsSL https://antigravity.google/cli/install.sh | bash",
            Self::CopilotCli => "npm install -g @github/copilot",
        }
    }
}

pub struct AiCli {
    search: Arc<SearchPath>,
    plugins: plugins::Plugins,
    skills: skills::Skills,
    sessions: std::sync::Mutex<()>,
    config: config::Config,
    client: Client,
    root: PathBuf,
    cache: Arc<VersionCache>,
    scans: ScanControl,
    terminals: Arc<TerminalManager>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Check {
    force: bool,
}
#[derive(Serialize)]
struct ConfigPath {
    index: u32,
    name: &'static str,
    path: PathBuf,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Install {
    confirmed: bool,
    resume_only: bool,
    cols: u16,
    rows: u16,
}

impl AiCli {
    pub fn new(
        client: Client,
        search: Arc<SearchPath>,
        root: &Path,
        cache: Arc<VersionCache>,
        terminals: Arc<TerminalManager>,
    ) -> Self {
        Self {
            client,
            search,
            root: root.to_owned(),
            sessions: Default::default(),
            plugins: Default::default(),
            skills: Default::default(),
            config: config::Config::new(client, root),
            cache,
            scans: Default::default(),
            terminals,
        }
    }
    fn paths(&self) -> Result<Paths> {
        self.profile(false)
    }
    fn profile(&self, force: bool) -> Result<Paths> {
        let mut paths = Paths::for_root(self.client, &self.root)?;
        if !paths.fixture {
            paths.search = self.search.resolve(force)?;
        }
        Ok(paths)
    }
    fn files(&self) -> Result<Vec<ConfigPath>> {
        Ok(Paths::for_root(self.client, &self.root)?
            .files
            .into_iter()
            .enumerate()
            .map(|(i, (name, path))| ConfigPath {
                index: i as u32,
                name,
                path,
            })
            .collect())
    }
    fn install(&self, request: Install) -> Result<Opened> {
        if !request.confirmed && !request.resume_only {
            return Err(Error::new("confirmation", "Installation must be confirmed"));
        }
        let paths = self.paths()?;
        self.open(&paths, request)
    }
    fn options(&self, request: &Install) -> SessionOptions {
        let flag = self.client.manifest().type_flag;
        SessionOptions {
            namespace: Some(flag.into()),
            key: "ai-cli-task".into(),
            cols: request.cols,
            rows: request.rows,
            mode: if request.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        }
    }
    fn open(&self, paths: &Paths, request: Install) -> Result<Opened> {
        let flag = self.client.manifest().type_flag;
        let options = self.options(&request);
        let program = if paths.fixture {
            let script = paths.home.join("install");
            if script.canonicalize()? != script || !script.is_file() {
                return Err(Error::new("permission", "Invalid installer fixture"));
            }
            terminal::isolated_program(
                paths,
                script,
                vec![flag.into(), self.client.install().into()],
            )?
        } else {
            // Only fixed command text reaches the shell. Inherited proxy variables remain data.
            Program::Executable {
                path: "/bin/bash".into(),
                args: vec![
                    "-o".into(),
                    "pipefail".into(),
                    "-c".into(),
                    self.client.install().into(),
                ],
            }
        };
        self.terminals
            .open_managed(
                options,
                "install",
                CommandSpec {
                    program,
                    cwd: Some(paths.home.clone()),
                    env: terminal::environment(paths)?,
                },
                || Ok(()),
            )
            .map_err(|e| Error::new("terminal", e))
    }
}
impl SoftwareModule for AiCli {
    fn manifest(&self) -> ModuleManifest {
        self.client.manifest()
    }
    fn config(&self) -> Option<&dyn flyenv_module_api::module::ConfigProvider> {
        Some(&self.config)
    }
    fn logs(&self) -> Option<&dyn flyenv_module_api::module::LogProvider> {
        (self.client == Client::Kimi).then_some(self)
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        let mut operations = self.config.operations();
        operations.extend(self.mcp_operations());
        operations.extend(self.plugins.operations(self));
        operations.extend(self.skill_operations());
        operations.extend(self.stats_operations());
        if self.client == Client::Kimi {
            operations.push(ModuleOperation::new("logFiles", |_: Empty| {
                logs::list(&self.paths()?)
            }));
            operations.push(ModuleOperation::new(
                "exportSession",
                |req: terminal::Export| self.export(req),
            ));
        }
        operations.extend([
            ModuleOperation::new("listSessions", |_: Empty| {
                let _guard = flyenv_shared::lock(&self.sessions)?;
                sessions::list(self.client, &self.paths()?)
            }),
            ModuleOperation::new("deleteSessions", |req: sessions::Delete| {
                let _guard = flyenv_shared::lock(&self.sessions)?;
                sessions::delete(self.client, &self.paths()?, req)
            }),
            ModuleOperation::new("launchSession", |req: sessions::Launch| self.launch(req)),
            ModuleOperation::new("checkInstalled", |req: Check| {
                discovery::version(
                    self.client,
                    &self.profile(req.force)?,
                    &self.cache,
                    &self.scans,
                    req.force,
                )
            }),
            ModuleOperation::new("getConfigPath", |_: Empty| self.files()),
            ModuleOperation::new("openTerminal", |req: Install| self.install(req)),
        ]);
        operations
    }
}
