//! One directory list per application. A registration is a reference, not a
//! grant inferred from an imported projects.json. Do not load project code here.
pub(crate) mod profile;

use super::LanguageProjects;
use crate::files;
use flyenv_module_api::files::ConfigFile;
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use serde::{Deserialize, Serialize};
use std::{
    io::Write,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
};

pub(crate) static EDIT: Mutex<()> = Mutex::new(());
const ROOT: &str = "project-shell";

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
struct Grant {
    path: String,
    // A legacy grant has no known owner and cannot be revoked by one new row.
    legacy: bool,
    owners: Vec<String>,
}

pub(crate) fn read(path: &Path) -> Result<Option<ConfigFile>> {
    let parent = path
        .parent()
        .ok_or_else(|| Error::new("path", "Missing parent"))?;
    if parent.canonicalize()? != parent {
        return Err(Error::new("ownership", "Shell directory changed"));
    }
    if !path.is_symlink() && !path.try_exists()? {
        return Ok(None);
    }
    files::checked_private_file(path, parent)?;
    files::read_config(path, parent).map(Some)
}

pub(crate) fn write(path: &Path, text: &str, previous: Option<&ConfigFile>) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| Error::new("path", "Missing parent"))?;
    if parent.canonicalize()? != parent {
        return Err(Error::new("ownership", "Shell directory changed"));
    }
    if let Some(doc) = previous {
        if doc.text != text {
            files::save_private_config(path, parent, text, &doc.revision)?;
        }
    } else {
        let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
        tmp.write_all(text.as_bytes())?;
        tmp.as_file().sync_all()?;
        tmp.persist_noclobber(path).map_err(|e| e.error)?;
    }
    Ok(())
}

fn valid(path: &str) -> bool {
    path.starts_with('/') && path != "/" && !path.contains(['\0', '\n', '\r'])
}

fn grants(source: Option<&ConfigFile>) -> Result<Vec<Grant>> {
    let Some(doc) = source else {
        return Ok(Vec::new());
    };
    let entries: Vec<Grant> =
        serde_json::from_str(&doc.text).map_err(|e| Error::new("shell", e))?;
    let mut dirs = std::collections::BTreeSet::new();
    let mut refs = std::collections::BTreeSet::new();
    for item in &entries {
        if !valid(&item.path)
            || !dirs.insert(&item.path)
            || (!item.legacy && item.owners.is_empty())
            || item
                .owners
                .iter()
                .any(|key| key.is_empty() || !refs.insert(key))
        {
            return Err(Error::new("shell", "Invalid project shell grants"));
        }
    }
    Ok(entries)
}

fn render(items: &[Grant]) -> String {
    items
        .iter()
        .map(|g| g.path.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

struct Store {
    _guard: MutexGuard<'static, ()>,
    dir: ManagedDirectory,
    ledger: PathBuf,
    list: PathBuf,
    before: Vec<Grant>,
}
impl Store {
    fn open(root: &Path) -> Result<Self> {
        let guard = lock(&EDIT)?;
        if root.canonicalize()? != root {
            return Err(Error::new("ownership", "Data root changed"));
        }
        let dir = ManagedDirectory::open(root, ROOT)?;
        let ledger = dir.path.join("directories.json");
        let list = dir
            .create_subdirectory(Path::new("bin"))?
            .join(".flyenv.dir");
        let doc = read(&ledger)?;
        if doc.is_none() && read(&list)?.is_some_and(|file| !file.text.is_empty()) {
            return Err(Error::new(
                "ownership",
                "No record owns this project shell list",
            ));
        }
        let before = grants(doc.as_ref())?;
        dir.mark_initialized()?;
        Ok(Self {
            _guard: guard,
            dir,
            ledger,
            list,
            before,
        })
    }

    fn replace(&self, from: &[Grant], to: &[Grant]) -> Result<()> {
        let doc = read(&self.ledger)?;
        if grants(doc.as_ref())? != from {
            return Err(Error::new("conflict", "Project shell grants changed"));
        }
        let list = read(&self.list)?;
        let next = serde_json::to_string_pretty(to).map_err(|e| Error::new("shell", e))?;
        write(&self.ledger, &next, doc.as_ref())?;
        if let Err(error) = write(&self.list, &render(to), list.as_ref()) {
            let rollback = || {
                let current = read(&self.ledger)?;
                if grants(current.as_ref())? != to {
                    return Err(Error::new("conflict", "Project shell grants changed"));
                }
                write(
                    &self.ledger,
                    doc.as_ref().map_or("[]", |d| d.text.as_str()),
                    current.as_ref(),
                )
            };
            return Err(with_rollback(error, rollback()));
        }
        Ok(())
    }
}

fn with_rollback(error: Error, result: Result<()>) -> Error {
    match result {
        Ok(()) => error,
        Err(rollback) => Error::new(
            "shellRollback",
            format!("{error}. Failed to restore project shell grants: {rollback}"),
        ),
    }
}

/// Held through publication of a new registration or a deletion. No process
/// wait occurs while holding this lock.
pub(super) struct Pending {
    store: Store,
    next: Vec<Grant>,
}
impl Pending {
    pub(super) fn finish<T>(self, result: Result<T>) -> Result<T> {
        result.map_err(|e| with_rollback(e, self.store.replace(&self.next, &self.store.before)))
    }
}

impl LanguageProjects {
    fn shell_root(&self) -> Result<&Path> {
        let root = self
            .root()
            .parent()
            .ok_or_else(|| Error::new("ownership", "Missing application root"))?;
        if std::env::var_os("FLYENV_POC_HOME").is_some() && profile::home(root).is_some() {
            return Err(Error::new(
                "ownership",
                "Choose a private data directory separate from the user installation",
            ));
        }
        Ok(root)
    }
    fn shell_key(&self, id: &str) -> Result<String> {
        let module = self
            .root()
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| Error::new("ownership", "Missing project owner"))?;
        Ok(format!("{module}/{id}"))
    }
    pub(super) fn shell_approval(&self, path: &Path, confirmed: bool) -> Result<()> {
        let root = self.shell_root()?;
        let dir = path
            .to_str()
            .filter(|s| valid(s))
            .ok_or_else(|| Error::new("path", "Invalid project shell directory"))?;
        if !confirmed && let Some(home) = profile::home(root) {
            let store = Store::open(root)?;
            if !store.before.iter().any(|g| g.path == dir)
                || !profile::installed(&home, &store.dir.path.join("server/shell/flyenv.sh"))?
            {
                return Err(Error::new("shellPermission", dir));
            }
        }
        Ok(())
    }
    pub(super) fn sync_shell_list(&self) -> Result<()> {
        let root = self.shell_root()?;
        if !root.join(ROOT).try_exists()? {
            return Ok(());
        }
        let store = Store::open(root)?;
        if store.ledger.try_exists()? {
            write(
                &store.list,
                &render(&store.before),
                read(&store.list)?.as_ref(),
            )?;
        }
        Ok(())
    }
    pub(super) fn update_shell(
        &self,
        id: &str,
        target: Option<&Path>,
        confirmed: bool,
    ) -> Result<Option<Pending>> {
        let root = self.shell_root()?;
        if target.is_none() && !root.join(ROOT).try_exists()? {
            return Ok(None);
        }
        let store = Store::open(root)?;
        let owner = self.shell_key(id)?;
        let mut next = store.before.clone();
        let home = profile::home(root);
        let path = target
            .map(|p| {
                p.to_str()
                    .filter(|s| valid(s))
                    .ok_or_else(|| Error::new("path", "Invalid project shell directory"))
            })
            .transpose()?;
        if let Some(dir) = path {
            if Path::new(dir).canonicalize()? != Path::new(dir) {
                return Err(Error::new("ownership", "Project directory changed"));
            }
            files::checked_private_file(&Path::new(dir).join(".flyenv"), Path::new(dir))?;
            if !confirmed && home.is_some() && !next.iter().any(|g| g.path == dir) {
                return Err(Error::new("shellPermission", dir));
            }
        }
        for g in &mut next {
            if Some(g.path.as_str()) != path {
                g.owners.retain(|s| s != &owner);
            }
        }
        next.retain(|g| g.legacy || !g.owners.is_empty());
        if let Some(dir) = path {
            if let Some(g) = next.iter_mut().find(|g| g.path == dir) {
                if !g.owners.contains(&owner) {
                    g.owners.push(owner)
                }
            } else {
                next.push(Grant {
                    path: dir.into(),
                    legacy: false,
                    owners: vec![owner],
                });
            }
        } else if next == store.before {
            return Ok(None);
        }
        store.replace(&store.before, &next)?;
        let pending = Pending { store, next };
        if target.is_some() {
            let install = || {
                let script = pending
                    .store
                    .dir
                    .create_subdirectory(Path::new("server/shell"))?
                    .join("flyenv.sh");
                profile::install(&script, &pending.store.list, home.as_deref(), confirmed)
            };
            if let Err(error) = install() {
                return pending.finish(Err(error));
            }
        }
        Ok(Some(pending))
    }
}
