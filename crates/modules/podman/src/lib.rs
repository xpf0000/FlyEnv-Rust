//! macOS Podman delegates machine management and containers to the installed CLI.
#![cfg(target_os = "macos")]
use flyenv_module_api::module::{ModuleManifest, ModuleOperation, SoftwareModule};
use flyenv_platform::{command::check_active, version_cache::VersionCache};
use flyenv_shared::{Error, Result, lock};
use flyenv_terminal::TerminalManager;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

mod build;
mod cli;
mod compose;
mod projects;
mod tags;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Preview {
    json: String,
}
mod inventory;
mod machine;
mod tasks;
use cli::Profile;

pub const MANIFEST: ModuleManifest = ModuleManifest {
    type_flag: "podman",
    capabilities: &["terminal", "config"],
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Check {
    force: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Named {
    name: String,
}

pub struct Podman {
    root: PathBuf,
    profile: Mutex<Option<Profile>>,
    cache: Arc<VersionCache>,
    terminals: Arc<TerminalManager>,
    busy: Mutex<HashSet<String>>,
}
fn invalid() -> Error {
    Error::new("selection", "Refresh the Podman selection")
}
fn valid_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 256
        && !value.starts_with(['-', '.'])
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-.".contains(&c))
}
impl Podman {
    pub fn new(root: &Path, cache: Arc<VersionCache>, terminals: Arc<TerminalManager>) -> Self {
        Self {
            root: root.into(),
            profile: Default::default(),
            cache,
            terminals,
            busy: Default::default(),
        }
    }
    fn profile(&self, force: bool) -> Result<Profile> {
        let mut slot = lock(&self.profile)?;
        if !force && let Some(p) = slot.as_ref() {
            return Ok(p.clone());
        }
        let next = Profile::resolve(&self.root)?;
        *slot = Some(next.clone());
        Ok(next)
    }
    fn exclusive<T>(&self, name: &str, run: impl FnOnce(&Profile) -> Result<T>) -> Result<T> {
        if !valid_name(name) {
            return Err(invalid());
        }
        if !lock(&self.busy)?.insert(name.to_owned()) {
            return Err(Error::new("busy", "Podman machine is busy"));
        }
        let result = self.profile(false).and_then(|p| run(&p));
        lock(&self.busy)?.remove(name);
        result
    }
}
impl SoftwareModule for Podman {
    fn manifest(&self) -> ModuleManifest {
        MANIFEST
    }
    fn config(&self) -> Option<&dyn flyenv_module_api::module::ConfigProvider> {
        Some(self)
    }
    fn operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("projects", |_: Empty| self.library()),
            ModuleOperation::new("saveProject", |r: projects::Change| self.change(r, false)),
            ModuleOperation::new("removeProject", |r: projects::Change| self.change(r, true)),
            ModuleOperation::new("compose", |r: compose::Command| self.compose(r)),
            ModuleOperation::new("hasCompose", |_: Empty| {
                Ok(self.profile(false)?.has_compose())
            }),
            ModuleOperation::new("build", |r: projects::Build| self.generate(r)),
            ModuleOperation::new("preview", |r: Preview| build::preview(&r.json)),
            ModuleOperation::new("subdirs", |r: Named| self.profile(false)?.subdirs(&r.name)),
            ModuleOperation::new("catalog", |_: Empty| self.catalog()),
            ModuleOperation::new("init", |r: Check| self.init(r.force)),
            ModuleOperation::new("inspect", |r: Named| self.profile(false)?.inspect(&r.name)),
            ModuleOperation::new("machineAction", |r: machine::Action| self.machine_action(r)),
            ModuleOperation::new("saveMachine", |r: machine::Edit| self.save_machine(r)),
            ModuleOperation::new("inventory", |r: inventory::Query| {
                self.profile(false)?.inventory(&r.name, &r.panel)
            }),
            ModuleOperation::new("resourceAction", |r: inventory::Action| {
                self.resource_action(r)
            }),
            ModuleOperation::new("containerInfo", |r: inventory::Selection| {
                self.profile(false)?.container_info(r)
            }),
            ModuleOperation::new("openTask", |r: tasks::Task| self.open_task(r)),
            ModuleOperation::new("openInstaller", |r: tasks::Installer| self.install(r)),
        ]
    }
}
