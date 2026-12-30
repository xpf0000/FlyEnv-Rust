//! One directory list per application. A registration is a reference, not a
//! grant inferred from an imported projects.json. Do not load project code here.
#[cfg(any(windows, test))]
pub(crate) mod bash;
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

pub(super) fn windows_path(path: &Path) -> Result<String> {
    let text = path
        .to_str()
        .filter(|s| !s.chars().any(char::is_control))
        .ok_or_else(|| Error::new("path", "Invalid Windows shell path"))?;
    Ok(flyenv_platform::discovery::windows::external_path(text))
}

#[cfg(windows)]
fn valid(path: &str) -> bool {
    let dir = Path::new(path);
    dir.is_absolute() && dir.parent().is_some() && windows_path(dir).is_ok()
}

#[cfg(not(windows))]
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

fn windows_lists(items: &[Grant]) -> Result<(String, String)> {
    let paths = items
        .iter()
        .map(|g| windows_path(Path::new(&g.path)))
        .collect::<Result<Vec<_>>>()?;
    let primary = serde_json::to_string(&paths).map_err(|e| Error::new("shell", e))?;
    Ok((primary, format!("{}\n", paths.join("\n"))))
}

enum ListLocation {
    Local,
    InstalledWindows,
    #[cfg(any(windows, test))]
    PortableWindows,
}

struct Store {
    _guard: MutexGuard<'static, ()>,
    dir: ManagedDirectory,
    ledger: PathBuf,
    list: PathBuf,
    before: Vec<Grant>,
    windows: bool,
}
impl Store {
    fn open(root: &Path, windows: bool) -> Result<Self> {
        let location = if windows {
            #[cfg(windows)]
            if flyenv_platform::paths::portable_profile(root)? {
                return Self::open_at(root, ListLocation::PortableWindows);
            }
            ListLocation::InstalledWindows
        } else {
            ListLocation::Local
        };
        Self::open_at(root, location)
    }

    fn open_at(root: &Path, location: ListLocation) -> Result<Self> {
        let guard = lock(&EDIT)?;
        if root.canonicalize()? != root {
            return Err(Error::new("ownership", "Data root changed"));
        }
        let dir = ManagedDirectory::open(root, ROOT)?;
        let ledger = dir.path.join("directories.json");
        // A portable installation has no Native helper. Its original
        // bin/.flyenv.dir may already be consumed by an installed shell.
        let windows = !matches!(location, ListLocation::Local);
        let list = if matches!(location, ListLocation::InstalledWindows) {
            flyenv_shared::managed::create_subdirectory_in(root, Path::new("bin"))?
        } else {
            dir.create_subdirectory(Path::new("bin"))?
        }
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
            windows,
        })
    }

    fn sync(&self, items: &[Grant]) -> Result<Option<String>> {
        let previous = read(&self.list)?;
        if self.windows {
            let (primary, bash) = windows_lists(items)?;
            write(&self.list, &primary, previous.as_ref())?;
            let companion = self.list.with_file_name(".flyenv-bash.dir");
            let result = read(&companion).and_then(|doc| write(&companion, &bash, doc.as_ref()));
            // An empty result acknowledges a successful companion sync, so
            // a later failure with the same warning can be displayed again.
            Ok(Some(
                result
                    .err()
                    .map(|e| format!("Git Bash directory sync failed: {e}"))
                    .unwrap_or_default(),
            ))
        } else {
            write(&self.list, &render(items), previous.as_ref())?;
            Ok(None)
        }
    }

    fn replace(&self, from: &[Grant], to: &[Grant]) -> Result<Option<String>> {
        let doc = read(&self.ledger)?;
        if grants(doc.as_ref())? != from {
            return Err(Error::new("conflict", "Project shell grants changed"));
        }

        let next = serde_json::to_string_pretty(to).map_err(|e| Error::new("shell", e))?;
        write(&self.ledger, &next, doc.as_ref())?;
        let result = self.sync(to);
        if let Err(error) = result {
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
        result
    }
}

pub(super) fn with_rollback(error: Error, result: Result<()>) -> Error {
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
    pub(super) warning: Option<String>,
}
impl Pending {
    #[cfg(any(windows, test))]
    pub(super) fn added(&self, key: &str, directory: &Path) -> bool {
        !self
            .store
            .before
            .iter()
            .any(|g| Path::new(&g.path) == directory && g.owners.iter().any(|owner| owner == key))
    }

    pub(super) fn finish<T>(self, result: Result<T>) -> Result<T> {
        result.map_err(|e| {
            with_rollback(
                e,
                self.store.replace(&self.next, &self.store.before).map(drop),
            )
        })
    }
}

impl LanguageProjects {
    pub(super) fn shell_root(&self) -> Result<&Path> {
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
    pub(super) fn shell_key(&self, id: &str) -> Result<String> {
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
        #[cfg(any(windows, test))]
        if !confirmed && self.windows.start.is_some() {
            let store = Store::open(root, self.uses_windows_shell())?;
            if !store.before.iter().any(|g| g.path == dir) || !root.join("bin/flyenv.ps1").is_file()
            {
                return Err(Error::new("shellPermission", dir));
            }
        }
        if !confirmed && let Some(home) = profile::home(root) {
            let store = Store::open(root, self.uses_windows_shell())?;
            if !store.before.iter().any(|g| g.path == dir)
                || !profile::installed(&home, &store.dir.path.join("server/shell/flyenv.sh"))?
            {
                return Err(Error::new("shellPermission", dir));
            }
        }
        Ok(())
    }
    pub(super) fn sync_shell_list(&self) -> Result<Option<String>> {
        let root = self.shell_root()?;
        if !root.join(ROOT).try_exists()? {
            return Ok(None);
        }
        let store = Store::open(root, self.uses_windows_shell())?;
        // An absent registration is different from an owned empty list.
        // Publishing "[]" without its ledger would trip the foreign-list
        // protection on the very next read.
        if store.ledger.try_exists()? {
            return store.sync(&store.before);
        }
        Ok(None)
    }

    /// Release only this project's provisional reference. Another language
    /// may have authorized the same directory while the installer was waiting.
    #[cfg(any(windows, test))]
    pub(super) fn revoke_provisional(&self, key: &str, path: &Path) -> Result<Option<String>> {
        let store = Store::open(self.shell_root()?, self.uses_windows_shell())?;
        let mut next = store.before.clone();
        let Some(grant) = next.iter_mut().find(|g| Path::new(&g.path) == path) else {
            return Ok(None);
        };
        grant.owners.retain(|owner| owner != key);
        next.retain(|g| g.legacy || !g.owners.is_empty());
        if next != store.before {
            return store.replace(&store.before, &next);
        }
        Ok(None)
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
        let store = Store::open(root, self.uses_windows_shell())?;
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
        let warning = store.replace(&store.before, &next)?;
        let pending = Pending {
            store,
            next,
            warning,
        };
        if target.is_some() && !self.uses_windows_shell() {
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

#[cfg(test)]
mod windows_tests {
    use super::*;
    #[test]
    fn portable_registrations_do_not_replace_or_trust_previous_shell_lists() {
        use std::fs;
        for text in ["[]", r#"["D:/old"]"#, "unreadable"] {
            let home = tempfile::tempdir().unwrap();
            let root = home.path().canonicalize().unwrap();
            let bin = root.join("bin");
            fs::create_dir(&bin).unwrap();
            fs::write(bin.join(".flyenv.dir"), text).unwrap();
            fs::write(bin.join(".flyenv-bash.dir"), "D:/old").unwrap();
            assert!(Store::open_at(&root, ListLocation::InstalledWindows).is_err());
            let store = Store::open_at(&root, ListLocation::PortableWindows).unwrap();
            assert!(store.before.is_empty());
            let entry = Grant {
                path: root.join("new").to_string_lossy().into_owned(),
                legacy: false,
                owners: vec!["bun/fixture".into()],
            };
            store.replace(&[], &[entry]).unwrap();
            assert!(store.list.starts_with(root.join(ROOT)));
            assert_eq!(fs::read_to_string(bin.join(".flyenv.dir")).unwrap(), text);
            assert_eq!(
                fs::read_to_string(bin.join(".flyenv-bash.dir")).unwrap(),
                "D:/old"
            );
            assert!(!fs::read_to_string(&store.list).unwrap().contains("D:/old"));
        }
    }

    #[test]
    fn both_lists_share_native_windows_paths_in_registration_order() {
        let entries = [r"\\?\C:\a'b", r"\\?\UNC\files\shared\中"].map(|path| Grant {
            path: path.into(),
            legacy: false,
            owners: vec!["node/x".into()],
        });
        let (json, bash) = windows_lists(&entries).unwrap();
        let list = serde_json::from_str::<Vec<String>>(&json).unwrap();
        assert_eq!(list, [r"C:\a'b", r"\\files\shared\中"]);
        assert_eq!(bash, format!("{}\n{}\n", list[0], list[1]));
        assert_eq!(windows_lists(&[]).unwrap(), ("[]".into(), "\n".into()));
    }
}
