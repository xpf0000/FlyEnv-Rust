//! A preview is a bounded, single-use capability backed by trusted catalog state.
//! Only a live TerminalManager session takes over the service guard at submission.
mod services;

use super::{HomebrewCoordinator, Installation};
use crate::package_manager::catalog::{
    installation::{formula_command, identify, trust_before_install},
    upgrade::{Preview, Selection, ServiceTarget, Snapshot, require_multiple, with_impact},
};
use flyenv_module_api::package_catalog::{CatalogSpec, PackageSource, related};
use flyenv_platform::command::check_active;
use flyenv_shared::{Error, Result, lock};
use flyenv_terminal::{CommandSpec, OpenMode, Opened, Program, SessionOptions, TerminalManager};
use serde::{Deserialize, Serialize};
use services::{StopMode, stop_all};
use std::path::PathBuf;
use std::{collections::VecDeque, sync::Mutex};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Session {
    pub key: String,
    pub confirmed: bool,
    pub resume_only: bool,
    pub cols: u32,
    pub rows: u32,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpgradeRequest {
    pub session: Session,
    pub preview_id: String,
    pub keep_old_versions: bool,
    #[serde(default)]
    pub unlink_conflicts: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CleanupRequest {
    pub session: Session,
    pub selection: Selection,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Cancel {
    pub key: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RelatedInstall {
    pub session: Session,
    pub bin: PathBuf,
    pub manager_path: PathBuf,
    pub name: String,
    pub source: PackageSource,
}

struct PreparedUpgrade {
    preview: Preview,
    selection: Selection,
    related: Option<related::Change>,
}

fn attach<'a>(
    pty: flyenv_terminal::Reservation<'a>,
    change: Option<related::Change>,
    scope: &Installation,
) -> flyenv_terminal::Reservation<'a> {
    let Some(work) = change.and_then(|c| c.after_success) else {
        return pty;
    };
    let scope = scope.clone();
    pty.after_success(Box::new(move || {
        work(related::Completed::Homebrew {
            prefix: &scope.prefix,
            cellar: &scope.cellar,
        })
        .map_err(|error| error.message)
    }))
}

#[derive(Default)]
struct Pending {
    current: Option<(String, String)>,
    stopping: bool,
    // Bridge workers can deliver cancel before open even starts. Keep canceled
    // keys bounded, independently of the brief window holding admission.
    canceled: VecDeque<(String, String)>,
}

#[derive(Default)]
pub(super) struct State {
    previews: Mutex<VecDeque<PreparedUpgrade>>,
    pending: Mutex<Pending>,
}

fn terminal(error: String) -> Error {
    Error::new("terminal", error)
}

fn changed() -> Error {
    Error::new(
        "catalogChanged",
        "Homebrew or running services changed. Confirm again.",
    )
}

impl Session {
    pub(super) fn options(&self, module: &str) -> Result<SessionOptions> {
        let invalid = |_| Error::new("argument", "Invalid terminal size");
        Ok(SessionOptions {
            key: self.key.clone(),
            namespace: Some(module.to_owned()),
            mode: if self.resume_only {
                OpenMode::ResumeOnly
            } else {
                OpenMode::CreateOrResume
            },
            cols: self.cols.try_into().map_err(invalid)?,
            rows: self.rows.try_into().map_err(invalid)?,
        })
    }
}

impl HomebrewCoordinator {
    pub fn prepare_upgrade(
        &self,
        module: &str,
        spec: &CatalogSpec,
        selection: Selection,
        provider: Option<&dyn related::Provider>,
    ) -> Result<Preview> {
        let related = selection.authorize(provider, related::Action::Upgrade)?;
        let snapshot = with_impact(selection.verify(spec, related.as_ref())?)?;
        let targets = {
            let _starts = self.changing.write().unwrap_or_else(|p| p.into_inner());
            self.targets(&snapshot.installation(), StopMode::ConfirmedOwners)?
        };
        let mut bytes = [0; 16];
        getrandom::fill(&mut bytes).map_err(|e| Error::new("random", e))?;
        let id = u128::from_ne_bytes(bytes);
        let preview = Preview {
            preview_id: format!("{id:032x}"),
            module: module.into(),
            snapshot,
            targets,
        };
        let mut previews = lock(&self.upgrades.previews)?;
        if previews.len() >= 100 {
            previews.pop_front();
        }
        previews.push_back(PreparedUpgrade {
            preview: preview.clone(),
            selection,
            related,
        });
        Ok(preview)
    }

    pub fn cancel_pending(&self, module: &str, request: Cancel) -> Result<bool> {
        if request.key.is_empty() || request.key.len() > 128 {
            return Err(terminal("terminal.invalid_session_key".into()));
        }
        let mut state = lock(&self.upgrades.pending)?;
        let key = (module.into(), request.key);
        if !state.canceled.contains(&key) {
            if state.canceled.len() >= 100 {
                let index = usize::from(state.canceled.front() == state.current.as_ref());
                state.canceled.remove(index);
            }
            state.canceled.push_back(key);
        }
        Ok(true)
    }

    pub fn stopping(&self, module: &str, request: Cancel) -> Result<bool> {
        let state = lock(&self.upgrades.pending)?;
        Ok(state.stopping
            && state
                .current
                .as_ref()
                .is_some_and(|(owner, key)| owner == module && key == &request.key))
    }

    fn check_pending(&self) -> Result<()> {
        check_active()?;
        let state = lock(&self.upgrades.pending)?;
        if state
            .current
            .as_ref()
            .is_none_or(|key| state.canceled.contains(key))
        {
            return Err(Error::new("canceled", "Homebrew operation canceled"));
        }
        Ok(())
    }

    pub fn open_upgrade(
        &self,
        terminals: &TerminalManager,
        module: &str,
        spec: &CatalogSpec,
        request: UpgradeRequest,
        stop: impl Fn(&ServiceTarget) -> Result<()>,
    ) -> Result<Opened> {
        let owner = format!(
            "upgrade:{}:{}:{}",
            request.preview_id, request.keep_old_versions, request.unlink_conflicts
        );
        self.submit(
            terminals,
            module,
            request.session,
            &owner,
            PackageSource::Brew,
            |options| {
                let PreparedUpgrade {
                    preview,
                    selection,
                    related,
                } = {
                    let mut previews = lock(&self.upgrades.previews)?;
                    let index = previews
                        .iter()
                        .position(|p| {
                            p.preview.preview_id == request.preview_id && p.preview.module == module
                        })
                        .ok_or_else(changed)?;
                    previews.remove(index).ok_or_else(changed)?
                };
                if request.unlink_conflicts == preview.snapshot.conflicts.is_empty() {
                    return Err(Error::new(
                        "confirmation",
                        "Confirm the Homebrew link changes first",
                    ));
                }
                let mut scope = preview.snapshot.installation();
                if !request.keep_old_versions {
                    scope.racks = None;
                }
                self.guarded(scope, |scope| {
                    let verify = || {
                        self.check_pending()?;
                        let current = with_impact(selection.verify(spec, related.as_ref())?)?;
                        if current != preview.snapshot {
                            return Err(changed());
                        }
                        self.check_pending()
                    };
                    verify()?;
                    if self.targets(&preview.snapshot.installation(), StopMode::ConfirmedOwners)?
                        != preview.targets
                    {
                        return Err(changed());
                    }
                    if !request.keep_old_versions
                        && self.targets(scope, StopMode::ConfirmedOwners)? != preview.targets
                    {
                        return Err(Error::new(
                            "otherServices",
                            "Stop other Homebrew services before automatic cleanup",
                        ));
                    }
                    let action = if request.keep_old_versions {
                        Action::Upgrade
                    } else {
                        Action::AutomaticCleanup
                    };
                    let snapshot = &preview.snapshot;
                    let pty = terminals
                        .reserve_managed(options, &owner, command(snapshot, action))
                        .map_err(terminal)?;
                    self.check_pending()?;
                    lock(&self.upgrades.pending)?.stopping = !preview.targets.is_empty();
                    stop_all(&preview.targets, &stop)?;
                    lock(&self.upgrades.pending)?.stopping = false;
                    verify()?;
                    self.targets(scope, StopMode::Manual)?;
                    if !request.keep_old_versions {
                        verify_cellar(snapshot)?;
                    }
                    self.launch(attach(pty, related, scope))
                })
            },
        )
    }

    // A local library deletion cannot overlap an installation or its file effects.
    pub fn remove_related(
        &self,
        terminals: &TerminalManager,
        provider: &dyn related::Provider,
        request: related::Removal,
    ) -> Result<()> {
        if !request.confirmed {
            return Err(terminal("terminal.confirmation_required".into()));
        }
        let active = lock(match request.source {
            PackageSource::Brew => &self.active_mutation,
            PackageSource::Port => &self.active_port_mutation,
        })?;
        if let Some(id) = *active
            && terminals.running(id).map_err(terminal)? == Some(true)
        {
            return Err(terminal("terminal.brew_busy".into()));
        }
        check_active()?;
        provider.remove(request)
    }

    pub fn install_related(
        &self,
        terminals: &TerminalManager,
        module: &str,
        provider: &dyn related::Provider,
        request: RelatedInstall,
    ) -> Result<Opened> {
        let owner = format!(
            "related:{:?}:{}:{}",
            request.source,
            request.bin.display(),
            request.name
        );
        self.submit(
            terminals,
            module,
            request.session,
            &owner,
            request.source,
            |options| {
                let change = provider.authorize(
                    &request.bin,
                    &request.manager_path,
                    request.source,
                    &request.name,
                    related::Action::Install,
                )?;
                if request.source == PackageSource::Port {
                    let command = crate::package_manager::catalog::operation::port_command(
                        &request.manager_path,
                        "install",
                        &request.name,
                        None,
                        &[],
                    )?;
                    (change.check)()?;
                    let pty = terminals
                        .reserve_interactive(options, &owner, command)
                        .map_err(terminal)?;
                    let pty = match change.after_success {
                        Some(work) => pty.after_success(Box::new(move || {
                            work(related::Completed::MacPorts).map_err(|e| e.message)
                        })),
                        None => pty,
                    };
                    return pty
                        .launch(|| check_active().map_err(|e| e.to_string()))
                        .map_err(terminal);
                }
                self.check_pending()?;
                let (mut command, scope) =
                    formula_command(Some(&request.manager_path), "install", &request.name, None)?;
                if let Some(tap) = change.brew_install_trust {
                    trust_before_install(&mut command, tap)?;
                }
                self.guarded(scope.ok_or_else(changed)?, |scope| {
                    self.targets(scope, StopMode::Manual)?;
                    (change.check)()?;
                    let pty = terminals
                        .reserve_managed(options, &owner, command)
                        .map_err(terminal)?;
                    self.launch(attach(pty, Some(change), scope))
                })
            },
        )
    }

    pub fn open_cleanup(
        &self,
        terminals: &TerminalManager,
        module: &str,
        spec: &CatalogSpec,
        request: CleanupRequest,
        provider: Option<&dyn related::Provider>,
    ) -> Result<Opened> {
        let owner = format!(
            "cleanup:{}:{}",
            request.selection.name, request.selection.fingerprint
        );
        self.submit(
            terminals,
            module,
            request.session,
            &owner,
            PackageSource::Brew,
            |options| {
                let approved = request
                    .selection
                    .authorize(provider, related::Action::Cleanup)?;
                let row = require_multiple(request.selection.verify(spec, approved.as_ref())?)?;
                self.guarded(row.installation(), |scope| {
                    self.targets(scope, StopMode::Manual)?;
                    self.check_pending()?;
                    let pty = terminals
                        .reserve_managed(options, &owner, command(&row, Action::Cleanup))
                        .map_err(terminal)?;
                    verify_cellar(&row)?;
                    self.launch(pty)
                })
            },
        )
    }

    fn launch(&self, pty: flyenv_terminal::Reservation<'_>) -> Result<Opened> {
        // Preserve a structured cancellation when it arrives during the last
        // Cellar check or while waiting to acquire the terminal lifecycle lock.
        let mut rejected = None;
        let result = pty.launch(|| {
            self.check_pending().map_err(|error| {
                let message = error.to_string();
                rejected = Some(error);
                message
            })
        });
        result.map_err(|message| rejected.unwrap_or_else(|| terminal(message)))
    }

    fn submit(
        &self,
        terminals: &TerminalManager,
        module: &str,
        session: Session,
        owner: &str,
        source: PackageSource,
        begin: impl FnOnce(SessionOptions) -> Result<Opened>,
    ) -> Result<Opened> {
        let options = session.options(module)?;
        let mut active = lock(match source {
            PackageSource::Brew => &self.active_mutation,
            PackageSource::Port => &self.active_port_mutation,
        })?;
        if let Some(opened) = terminals.existing(&options, owner).map_err(terminal)? {
            return Ok(opened);
        }
        if session.resume_only {
            return Err(terminal("terminal.session_missing".into()));
        }
        if !session.confirmed {
            return Err(terminal("terminal.confirmation_required".into()));
        }
        if let Some(id) = *active
            && terminals.running(id).map_err(terminal)? == Some(true)
        {
            return Err(terminal("terminal.brew_busy".into()));
        }
        check_active()?;
        if source == PackageSource::Port {
            let opened = begin(options)?;
            *active = Some(opened.id);
            return Ok(opened);
        }
        lock(&self.upgrades.pending)?.current = Some((module.into(), session.key));
        let result = self.check_pending().and_then(|()| begin(options));
        {
            let mut state = lock(&self.upgrades.pending)?;
            state.current = None;
            state.stopping = false;
        }
        let opened = result?;
        *active = Some(opened.id);
        Ok(opened)
    }

    fn guarded(
        &self,
        scope: Installation,
        run: impl FnOnce(&Installation) -> Result<Opened>,
    ) -> Result<Opened> {
        // Drain starts accepted before the operation. Unrelated starts and other
        // shell sessions remain usable during long checks and scoped stops.
        *self.changing.write().unwrap_or_else(|p| p.into_inner()) = Some((None, scope.clone()));
        let result = run(&scope);
        *self.changing.write().unwrap_or_else(|p| p.into_inner()) =
            result.as_ref().ok().map(|opened| (Some(opened.id), scope));
        result
    }
}

fn verify_cellar(row: &Snapshot) -> Result<()> {
    let now = identify(&row.identity.bin)?;
    if now.cellar != row.identity.cellar || now.prefix != row.identity.prefix {
        return Err(changed());
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Upgrade,
    AutomaticCleanup,
    Cleanup,
}

// Keep unlink and upgrade in the same reserved PTY so cancellation, partial
// failures, output and refresh have a single owner. All data is positional.
const UNLINK_AND_UPGRADE: &str = r#"
brew=$1 target=$2 prefix=$3 cellar=$4
shift 4
while [ "$#" -gt 0 ]; do
    name=${1##*/}
    link="$prefix/var/homebrew/linked/$name"
    keg="$cellar/$name/$2"
    if ! [ "$link" -ef "$keg" ] || ! [ "$prefix/opt/$name" -ef "$keg" ]; then
        echo "Homebrew links changed: $1 $2" >&2
        exit 1
    fi
    echo "brew unlink --formula $1 ($2)"
    "$brew" unlink --formula "$1" || exit $?
    if [ -e "$link" ]; then
        echo "Still linked: $1" >&2
        exit 1
    fi
    echo "Unlinked: $1 $2"
    shift 2
done
exec "$brew" upgrade --formula --verbose "$target"
"#;

fn command(row: &Snapshot, action: Action) -> CommandSpec {
    let program = if action == Action::Cleanup || row.conflicts.is_empty() {
        let mut args = if action == Action::Cleanup {
            vec!["cleanup".into()]
        } else {
            vec!["upgrade".into(), "--formula".into()]
        };
        args.extend(["--verbose".into(), row.formula.clone()]);
        Program::Executable {
            path: row.identity.bin.clone(),
            args,
        }
    } else {
        let mut args = vec![
            "-c".into(),
            UNLINK_AND_UPGRADE.into(),
            "brew-upgrade".into(),
            row.identity.bin.to_string_lossy().into_owned(),
            row.formula.clone(),
            row.identity.prefix.to_string_lossy().into_owned(),
            row.identity.cellar.to_string_lossy().into_owned(),
        ];
        for conflict in &row.conflicts {
            args.extend([&conflict.formula, &conflict.version].into_iter().cloned());
        }
        Program::Executable {
            path: "/bin/sh".into(),
            args,
        }
    };
    let mut spec = CommandSpec {
        program,
        env: crate::download::package_environment(PackageSource::Brew),
        ..CommandSpec::default()
    };
    for key in ["HOMEBREW_NO_AUTO_UPDATE", "HOMEBREW_NO_ANALYTICS"] {
        spec.env.insert(key.into(), "1".into());
    }
    if action != Action::AutomaticCleanup {
        spec.env
            .insert("HOMEBREW_NO_INSTALL_CLEANUP".into(), "1".into());
    }
    spec
}

#[cfg(test)]
mod tests;
