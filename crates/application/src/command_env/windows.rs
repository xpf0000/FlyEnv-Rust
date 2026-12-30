//! Public commands on Windows reuse the same registered installations as
//! macOS. No shell profile prompt, arbitrary program, environment key, or
//! application-selected filesystem endpoint crosses the bridge.
use super::windows_aliases as aliases;
use super::windows_local::{conflict, directory, utf8};
use super::{AliasRequest, CommandPathRequest, Empty, checked_command, priority};
use crate::{AppContext, installed::CommandSelection, routes};
use flyenv_platform::{
    windows_environment as env,
    windows_helper::{self, ActionMode},
};
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};
mod path;
use aliases::{Alias, Change, Interpreter, Record};
use path::PathPlan;
const METADATA: &str = "command-env";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    revision: String,
    isolated: bool,
    managed: Vec<String>,
    inherited: Vec<String>,
    aliases: Vec<Alias>,
    completed: Vec<String>,
    failures: Vec<String>,
    refresh_error: Option<String>,
}

fn records(root: &Path) -> Result<Vec<Record>> {
    match directory(root, METADATA, false)? {
        Some(path) => aliases::load(&path),
        None => Ok(vec![]),
    }
}

// The editor revision represents committed choices. Creating a junction
// before a cancelled prompt must not invalidate the next explicit click.
// A pending plan additionally binds the actual link targets on disk.
fn revision(root: &Path, records: &[Record], prepared: bool) -> Result<String> {
    let targets = prepared.then(|| path::targets(root)).transpose()?;
    let data = serde_json::to_vec(&(path::saved(root), targets, records))
        .map_err(|e| Error::new("encoding", e))?;
    Ok(format!("{:x}", Sha256::digest(data)))
}

fn current_raw() -> Result<String> {
    let _environment = env::snapshot();
    env::raw_path()
}

fn read_paths() -> Result<Vec<String>> {
    let raw = current_raw()?;
    let mut seen = HashSet::new();
    let mut result = vec![];
    for entry in raw
        .split(';')
        .filter(|entry| Path::new(entry).is_absolute())
    {
        if let Some(path) = path::resolve(entry).filter(|p| Path::new(p).is_dir())
            && seen.insert(priority::identity(&path))
        {
            result.push(path)
        }
    }
    Ok(result)
}

fn describe(
    root: &Path,
    records: &[Record],
    managed: Vec<String>,
    inherited: Vec<String>,
    refresh_error: Option<String>,
) -> Result<Snapshot> {
    let mut managed = managed;
    // Tool.win/path.ts lists all resolved RunPath/env children. These are
    // display annotations only. The mutation plan owns its own links.
    if flyenv_platform::paths::is_desktop_profile(root)
        && let Ok(paths) = flyenv_platform::paths::ServerPaths::current()
        && let Ok(Some(dir)) = directory(&paths.run, "env", false)
        && let Ok(entries) = std::fs::read_dir(dir)
    {
        for entry in entries.flatten() {
            if let Some(target) = entry.path().to_str().and_then(path::resolve)
                && Path::new(&target).is_dir()
            {
                managed.push(priority::identity(&target));
            }
        }
        managed.sort();
        managed.dedup();
    }
    Ok(Snapshot {
        revision: revision(root, records, false)?,
        isolated: !crate::windows_privilege::is_default_root(root),
        aliases: records.iter().map(|a| a.display(root)).collect(),
        managed,
        inherited,
        completed: vec![],
        failures: vec![],
        refresh_error,
    })
}

enum Action {
    Binding(PathPlan),
    Alias(Change),
}

struct Selection {
    module: String,
    item: CommandSelection,
}
impl Selection {
    fn check(&self, app: &AppContext) -> Result<()> {
        self.item.check_scan(
            app.modules
                .command_item(&self.module, &self.item.item.bin)?,
        )
    }
}

pub(crate) struct Prepared {
    selected: Selection,
    interpreter: Option<Selection>,
    revision: String,
    prior: Snapshot,
    action: Action,
}
impl Prepared {
    pub(crate) fn reason(&self, root: &Path) -> (&'static str, serde_json::Value) {
        use serde_json::json;
        match &self.action {
            Action::Alias(_) => (
                "tools/setSystemEnv",
                json!({"items":[{
                    "kind":"setSystemEnv","target":format!("FLYENV_ALIAS = {}",root.join("alias").display())
                }]}),
            ),
            Action::Binding(plan) => {
                let reason = crate::windows_privilege::path_reason(
                    &plan.entries,
                    &plan.snapshot,
                    plan.home().map(|value| value.pair()),
                );
                ("tools/setSystemPath", reason)
            }
        }
    }

    pub(crate) fn commit(self, app: &AppContext, mode: ActionMode) -> Result<String> {
        let root = &app.root;
        let owner = ManagedDirectory::open(root, METADATA)?;
        let mut records = aliases::load(&owner.path)?;
        if revision(root, &records, true)? != self.revision {
            return Err(conflict());
        }
        self.selected.check(app)?;
        if let Some(binding) = &self.interpreter {
            binding.check(app)?;
        }
        let mut retained = self.prior.managed;
        let mut saved = true;
        let mut notice = Notify(false);
        let mut clear = || {
            env::invalidate();
            if let Some(cache) = &app.modules.environment {
                cache.invalidate();
            }
            notice.0 = true;
        };
        match self.action {
            Action::Binding(plan) => {
                let mut first = Some(plan.snapshot.clone());
                priority::rebuild(
                    || first.take().map_or_else(current_raw, Ok),
                    |snapshot| {
                        self.selected.check(app)?;
                        let entries = plan.rebuild(root, snapshot)?;
                        if snapshot == plan.snapshot && entries != plan.entries {
                            return Err(conflict());
                        }
                        Ok(entries)
                    },
                    |paths, expected| {
                        windows_helper::write_path(root, paths, expected, plan.home(), mode)
                    },
                    false,
                )?;
                clear();
                // PHP prepares its own ini after the system write. Files
                // stay unprivileged and cannot reverse the commit.
                if plan.enabled
                    && let Ok(module) = app.modules.get(&self.selected.module)
                    && let Some(provider) = module.installations()
                    && let Err(error) = provider.path_committed(&self.selected.item.item)
                {
                    tracing::warn!(
                        code = error.code,
                        "Local command setup failed after saving PATH"
                    );
                }
                saved = plan.remember(root, &owner.path, &mut retained);
            }
            Action::Alias(change) => {
                change.verify(root)?;
                windows_helper::set_alias_directory(root, mode)?;
                clear();
                priority::rebuild(
                    current_raw,
                    |raw| {
                        Ok(priority::prefer(
                            raw.split(';').map(String::from).collect(),
                            vec!["%FLYENV_ALIAS%".into()],
                        ))
                    },
                    |entries, snapshot| {
                        windows_helper::set_machine_path(root, entries, snapshot, mode)?;
                        clear();
                        Ok(())
                    },
                    true,
                )?;
                records = change.finish(root, &owner.path)?;
            }
        }
        // A failed local preference write cannot undo the confirmed machine
        // mutation. On a non-NTFS volume the old file would lose the new choice.
        let next = read_paths().and_then(|all| {
            let current = if saved {
                path::targets(root)?
            } else {
                retained.clone()
            };
            Ok((current, all))
        });
        let result = match next {
            Ok((managed, all)) => describe(root, &records, managed, all, None)?,
            Err(error) => describe(
                root,
                &records,
                retained,
                self.prior.inherited,
                Some(error.message),
            )?,
        };
        routes::encode(result)
    }
}

struct Notify(bool);
impl Drop for Notify {
    fn drop(&mut self) {
        if self.0 {
            env::notify()
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Resume {
    choice_id: String,
}

impl AppContext {
    pub fn alias_for_reveal(&self, id: &str) -> Result<PathBuf> {
        self.windows_alias(id, false)
    }
    pub fn alias_interpreter_for_reveal(&self, id: &str) -> Result<PathBuf> {
        self.windows_alias(id, true)
    }
    fn windows_alias(&self, id: &str, interpreter: bool) -> Result<PathBuf> {
        self.admission.request(false, || {
            records(&self.root)?
                .iter()
                .find(|row| row.id == id)
                .ok_or_else(conflict)?
                .reveal(&self.root, interpreter)
        })
    }

    pub(crate) fn windows_commands(&self, op: &str, body: &str) -> Result<String> {
        let root = &self.root;
        if op == "commandEnvironment" {
            routes::parse::<Empty>(body)?;
            let entries = records(root)?;
            // Existing aliases are ordinary user data. A failed registry
            // read must never make their names, paths or interpreters vanish.
            let (inherited, refresh_error) = match read_paths() {
                Ok(paths) => (paths, None),
                Err(e) => (vec![], Some(e.message)),
            };
            return routes::encode(describe(
                root,
                &entries,
                path::targets(root)?,
                inherited,
                refresh_error,
            )?);
        }
        if !crate::windows_privilege::is_default_root(root) {
            return Err(Error::new(
                "ownership",
                "Machine changes are unavailable in an isolated profile",
            ));
        }
        if op == "resumeWindowsCommand" {
            let resume: Resume = routes::parse(body)?;
            return self
                .windows_privilege
                .resume_command(self, &resume.choice_id);
        }
        let (module, bin, version, enabled, alias) = match op {
            "setCommandPath" => {
                let req: CommandPathRequest = routes::parse(body)?;
                (req.module, req.bin, req.revision, Some(req.enabled), None)
            }
            "changeAlias" => {
                let req: AliasRequest = routes::parse(body)?;
                (
                    req.module.clone(),
                    req.bin.clone(),
                    req.revision.clone(),
                    None,
                    Some(req),
                )
            }
            _ => return Err(Error::new("unknown_operation", op)),
        };
        let main = self.modules.command_item(&module, &bin)?;
        let selected = Selection {
            module: module.clone(),
            item: main,
        };
        let instance = self.modules.get(&module)?;
        let provider = instance.installations().ok_or_else(conflict)?;
        let owner = ManagedDirectory::open(root, METADATA)?;
        owner.mark_initialized()?;
        let records = aliases::load(&owner.path)?;
        let before = path::targets(root)?;
        if revision(root, &records, false)? != version {
            return Err(conflict());
        }
        let prior = describe(root, &records, before, vec![], None)?;
        let item = &selected.item.item;
        let mut interpreter = None;
        let action = if let Some(enabled) = enabled {
            Action::Binding(PathPlan::prepare(
                root,
                instance.manifest().type_flag,
                item,
                enabled,
            )?)
        } else {
            let request = alias.ok_or_else(conflict)?;
            let command;
            let mut php = None;
            if let Some(bin) = &request.interpreter {
                let id = provider
                    .alias_interpreter()
                    .filter(|_| request.name.is_some())
                    .ok_or_else(conflict)?;
                let row = self.modules.command_item(id, bin)?;
                let service = self.modules.get(id)?;
                let source = service.installations().ok_or_else(conflict)?;
                command = checked_command(source, &row.item)?.1;
                php = Some(Interpreter {
                    bin: command.clone(),
                    version: row.item.version.clone(),
                });
                interpreter = Some(Selection {
                    module: id.into(),
                    item: row,
                });
            } else if request.name.is_some() {
                command = checked_command(provider, item)?.1;
            } else {
                command = item.bin.clone();
            }
            Action::Alias(Change::prepare(
                root,
                records.clone(),
                &request,
                command,
                php,
            )?)
        };
        let revision = revision(root, &records, true)?;
        drop(owner);
        self.windows_privilege.run_command(
            self,
            Prepared {
                selected,
                interpreter,
                revision,
                prior,
                action,
            },
        )
    }
}
