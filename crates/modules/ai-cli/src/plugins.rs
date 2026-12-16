//! Plugins.vue uses different catalog formats and different verbs for the two clients.
mod catalog;
#[cfg(test)]
mod tests;

use super::{AiCli, Client, Empty, Install, Paths, discovery, terminal};
use flyenv_module_api::module::ModuleOperation;

use flyenv_shared::{Error, Result, lock};
use flyenv_terminal::{CommandSpec, Opened, Program};
use serde::Deserialize;
use std::{collections::HashMap, sync::Mutex};

#[derive(Default)]
pub(super) struct Plugins {
    // The latest successful query supplies the only IDs eligible for a command.
    known: Mutex<HashMap<String, (bool, bool)>>,
}
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
enum Action {
    Enable,
    Disable,
    Uninstall,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Change {
    plugin_id: String,
    action: Action,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct InstallPlugin {
    plugin_id: String,
    terminal: Install,
}

fn failed() -> Error {
    Error::new(
        "pluginCli",
        "Plugin operation failed. Refresh the list and try again.",
    )
}

fn run(client: Client, paths: &Paths, args: &[&str]) -> Result<Vec<u8>> {
    let mut argv = vec!["plugin"];
    argv.extend_from_slice(args);
    super::run_cli(client, paths, &argv).map_err(|_| failed())
}

fn verb(client: Client, action: Option<Action>) -> Result<&'static str> {
    match (client, action) {
        (Client::ClaudeCode, None) => Ok("install"),
        (Client::ClaudeCode, Some(Action::Enable)) => Ok("enable"),
        (Client::ClaudeCode, Some(Action::Disable)) => Ok("disable"),
        (Client::ClaudeCode, Some(Action::Uninstall)) => Ok("uninstall"),
        (Client::Codex, None | Some(Action::Enable)) => Ok("add"),
        (Client::Codex, Some(Action::Disable | Action::Uninstall)) => Ok("remove"),
        _ => Err(failed()),
    }
}

impl Plugins {
    pub(super) fn operations<'a>(&'a self, owner: &'a AiCli) -> Vec<ModuleOperation<'a>> {
        if !matches!(owner.client, Client::ClaudeCode | Client::Codex) {
            return vec![];
        }
        let mut ops = vec![
            ModuleOperation::new("listPlugins", move |_: Empty| {
                self.list(owner.client, &owner.paths()?)
            }),
            ModuleOperation::new("changePlugin", move |request: Change| {
                self.change(owner.client, &owner.paths()?, request)
            }),
            ModuleOperation::new("installPlugin", move |request: InstallPlugin| {
                self.install(owner, request)
            }),
        ];
        if owner.client == Client::ClaudeCode {
            ops.push(ModuleOperation::new("listMarketplaces", move |_: Empty| {
                catalog::marketplaces(&owner.paths()?)
            }));
        }
        ops
    }
    fn list(&self, client: Client, paths: &Paths) -> Result<Vec<catalog::Row>> {
        let mut known = lock(&self.known)?;
        let data = run(client, paths, &["list", "--available", "--json"])?;
        let rows = catalog::parse(client, &data)?;
        *known = rows
            .iter()
            .map(|r| (r.plugin_id.clone(), (r.installed, r.enabled)))
            .collect();
        Ok(rows)
    }
    fn change(&self, client: Client, paths: &Paths, request: Change) -> Result<bool> {
        let mut known = lock(&self.known)?;
        let id = &request.plugin_id;
        let Some(&(true, enabled)) = known.get(id) else {
            return Err(failed());
        };
        if matches!(
            (request.action, enabled),
            (Action::Enable, true) | (Action::Disable, false)
        ) {
            return Err(failed());
        }
        run(client, paths, &[verb(client, Some(request.action))?, id])?;
        known.remove(id);
        Ok(true)
    }
    fn install(&self, owner: &AiCli, request: InstallPlugin) -> Result<Opened> {
        if !(request.terminal.confirmed || request.terminal.resume_only) {
            return Err(failed());
        }
        let id = request.plugin_id;
        let task = format!("plugin:{id}");
        let options = owner.options(&request.terminal);
        if let Some(existing) = owner
            .terminals
            .existing(&options, &task)
            .map_err(|e| Error::new("terminal", e))?
        {
            return Ok(existing);
        }
        let known = lock(&self.known)?;
        if !matches!(known.get(&id), Some((false, _))) {
            return Err(failed());
        }
        let paths = owner.paths()?;
        let path = discovery::command(owner.client, &paths)?;
        let mut args = vec!["plugin".into(), verb(owner.client, None)?.into(), id];
        let program = if paths.fixture {
            terminal::isolated_program(&paths, path, args)?
        } else if path.is_absolute() {
            Program::Executable { path, args }
        } else {
            args.insert(0, path.to_str().ok_or_else(failed)?.to_owned());
            Program::Executable {
                path: "/usr/bin/env".into(),
                args,
            }
        };
        owner
            .terminals
            .open_managed(
                options,
                &task,
                CommandSpec {
                    program,
                    cwd: Some(paths.home.clone()),
                    env: terminal::environment(&paths)?,
                },
                || Ok(()),
            )
            .map_err(|e| Error::new("terminal", e))
    }
}
