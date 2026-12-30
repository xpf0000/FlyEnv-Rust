//! Node's two external version managers own independent probes and managed PTYs.
//! Only the selected manager, operation and release cross the bridge.
mod commands;
mod output;

use super::{NodeModule, managers};
use commands::Manager;
use flyenv_core::package_manager::catalog;
use flyenv_module_api::module::ModuleOperation;
use flyenv_platform::{command::check_active, discovery::version_components};
use flyenv_shared::{Error, Result, lock};
use flyenv_terminal::{OpenMode, Opened, SessionOptions};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

#[derive(Default)]
pub(super) struct Operations {
    fnm: Mutex<Option<u64>>,
    nvm: Mutex<Option<u64>>,
    detected: Mutex<Option<PathBuf>>,
    // Separate from PTY admission. Project launch must never wait for a terminal
    // lifecycle lock or a manager probe while checking a runtime.
    removing: Mutex<Vec<(PathBuf, Option<u64>)>>,
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Tool {
    Fnm,
    Nvm,
}

impl Tool {
    fn name(self) -> &'static str {
        match self {
            Self::Fnm => "fnm",
            Self::Nvm => "nvm",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Probe {
    tool: Tool,
}

#[derive(Default, Serialize)]
struct Status {
    installed: bool,
    version: String,
    current: String,
    versions: Vec<String>,
    brew: bool,
    port: bool,
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
enum Action {
    InstallTool,
    Install,
    Uninstall,
    Default,
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Source {
    Shell,
    Brew,
    Port,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Request {
    tool: Tool,
    action: Action,
    source: Source,
    version: String,
    confirmed: bool,
    deactivate_libuuid: bool,
    cols: u32,
    rows: u32,
    resume_only: bool,
}

impl Request {
    fn options(&self) -> Result<SessionOptions> {
        let verb = match self.action {
            Action::InstallTool => {
                if !self.version.is_empty() {
                    return Err(Error::new("argument", "Unexpected Node version"));
                }
                match self.source {
                    Source::Shell => "official",
                    Source::Brew => "brew",
                    Source::Port => "port",
                }
            }
            action => {
                if version_components(&self.version).is_none_or(|v| v.len() != 3)
                    || self
                        .version
                        .split('.')
                        .any(|n| n.len() > 1 && n.starts_with('0'))
                {
                    return Err(Error::new("argument", "Select an exact Node release"));
                }
                match action {
                    Action::Install => "install",
                    Action::Uninstall => "uninstall",
                    _ => "default",
                }
            }
        };
        Ok(SessionOptions {
            namespace: Some("node".into()),
            key: format!("{}-{verb}-{}", self.tool.name(), self.version),
            cols: u16::try_from(self.cols).map_err(|_| tty("terminal.invalid_size".into()))?,
            rows: u16::try_from(self.rows).map_err(|_| tty("terminal.invalid_size".into()))?,
            mode: if self.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
        })
    }

    fn check_confirmation(&self) -> Result<()> {
        if !self.confirmed {
            return Err(Error::new(
                "confirmation",
                "Confirm the version manager operation",
            ));
        }
        let deactivates = self.action == Action::InstallTool && self.source == Source::Port;
        if self.deactivate_libuuid != deactivates {
            return Err(Error::new(
                "confirmation",
                "MacPorts requires explicit confirmation to deactivate libuuid",
            ));
        }
        Ok(())
    }
}

fn tty(message: String) -> Error {
    Error::new("terminal", message)
}

impl NodeModule {
    pub(super) fn tool_operations(&self) -> [ModuleOperation<'_>; 2] {
        [
            ModuleOperation::new("managerStatus", |req: Probe| self.tool_status(req.tool)),
            ModuleOperation::new("managerOpen", |req| self.open_tool(req)),
        ]
    }

    pub(super) fn detected_fnm_root(&self) -> Result<Option<PathBuf>> {
        Ok(lock(&self.tools.detected)?.clone())
    }

    fn active_tool(&self, tool: Tool) -> &Mutex<Option<u64>> {
        match tool {
            Tool::Fnm => &self.tools.fnm,
            Tool::Nvm => &self.tools.nvm,
        }
    }

    fn check_tool_idle(&self, active: Option<u64>) -> Result<()> {
        if let Some(id) = active
            && self.terminals.running(id).map_err(tty)? == Some(true)
        {
            return Err(Error::new("busy", "This version manager is running"));
        }
        Ok(())
    }

    fn probe_tool(&self, manager: &Manager) -> Result<Status> {
        let mut status = Status::default();
        if let Some(version) = manager.version()? {
            status.installed = true;
            status.version = version;
            (status.versions, status.current) = manager.list()?;
        }
        if manager.tool == Tool::Fnm {
            let detected = if status.installed && managers::absolute_env("FNM_DIR").is_none() {
                manager.detect_root()
            } else {
                None
            };
            let mut previous = lock(&self.tools.detected)?;
            if *previous != detected {
                *previous = detected;
                self.packages
                    .revision
                    .fetch_add(1, std::sync::atomic::Ordering::Release);
            }
        }
        check_active()?;
        Ok(status)
    }

    fn tool_status(&self, tool: Tool) -> Result<Status> {
        let active = lock(self.active_tool(tool))?;
        self.check_tool_idle(*active)?;
        let mut status = self.probe_tool(&Manager::find(tool)?)?;
        let available = catalog::managers(&self.environment)?;
        status.brew = available.brew;
        status.port = available.port;
        Ok(status)
    }

    fn open_tool(&self, req: Request) -> Result<Opened> {
        let options = req.options()?;
        let owner = "node-version-manager";
        let mut active = lock(self.active_tool(req.tool))?;
        if let Some(session) = self.terminals.existing(&options, owner).map_err(tty)? {
            return Ok(session);
        }
        if req.resume_only {
            return Err(tty("terminal.session_missing".into()));
        }
        req.check_confirmation()?;
        self.check_tool_idle(*active)?;
        let manager = Manager::find(req.tool)?;
        let state = self.probe_tool(&manager)?;
        let expected = match req.action {
            Action::InstallTool => !state.installed,
            Action::Install => state.installed && !state.versions.contains(&req.version),
            Action::Default | Action::Uninstall => state.versions.contains(&req.version),
        };
        if !expected {
            return Err(Error::new(
                "superseded",
                "Version manager state changed. Refresh the list.",
            ));
        }
        let mut command = manager.command(&req, &self.environment)?;
        if cfg!(target_os = "macos") && !matches!(req.action, Action::Default) {
            command
                .env
                .extend(flyenv_core::download::proxy_environment());
        }
        let reservation = self
            .terminals
            .reserve_managed(options, owner, command)
            .map_err(tty)?;
        let reservation = if matches!(req.action, Action::Install | Action::Uninstall) {
            let revision = self.packages.revision.clone();
            reservation.after_success(Box::new(move || {
                revision.fetch_add(1, std::sync::atomic::Ordering::Release);
                Ok(())
            }))
        } else {
            reservation
        };
        let launch = || {
            reservation
                .launch(|| check_active().map_err(|e| e.to_string()))
                .map_err(tty)
        };
        let opened = if req.action == Action::Uninstall {
            let bin = manager.runtime(self.detected_fnm_root()?, &req.version)?;
            self.remove_with_tool(bin, launch)?
        } else {
            launch()?
        };
        *active = Some(opened.id);
        Ok(opened)
    }

    pub(super) fn check_tool_runtime(&self, bin: &Path) -> Result<()> {
        let mut removing = lock(&self.tools.removing)?;
        removing.retain(|(_, id)| match id {
            None => true,
            Some(id) => !matches!(self.terminals.running(*id), Ok(None | Some(false))),
        });
        if removing.iter().any(|(path, _)| path == bin) {
            return Err(Error::new("busy", "This Node runtime is being removed"));
        }
        Ok(())
    }

    fn remove_with_tool(
        &self,
        bin: PathBuf,
        launch: impl FnOnce() -> Result<Opened>,
    ) -> Result<Opened> {
        self.while_runtime_idle(&bin, || {
            let root = self
                .projects
                .root()
                .parent()
                .ok_or_else(|| Error::new("path", "Missing application root"))?;
            flyenv_core::command_env::while_unbound(root, &bin, || {
                self.check_tool_runtime(&bin)?;
                lock(&self.tools.removing)?.push((bin.clone(), None));
                Ok(())
            })
        })?;
        let result = launch();
        let mut removing = lock(&self.tools.removing)?;
        removing.retain(|(path, _)| path != &bin);
        if let Ok(opened) = &result {
            removing.push((bin, Some(opened.id)));
        }
        result
    }
}
