//! macOS commands chosen on the installed software table. The managed
//! bindings commit first. A failed shell profile can be repaired separately.
mod aliases;
mod profiles;
mod slots;

use crate::language_projects::shell;
use flyenv_module_api::service::Installation;
use flyenv_shared::{Error, Result, lock, managed::ManagedDirectory};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const DIR: &str = "command-env";

/// Serialize direct profile I/O with managed PATH, SDK and project hook edits.
/// Only perform the synchronous file transaction here, never UI or subprocess work.
pub fn with_profile_edit<T>(edit: impl FnOnce() -> Result<T>) -> Result<T> {
    let _guard = lock(&shell::EDIT)?;
    edit()
}

// Unlike a service lease this lock never outlives the synchronous edit.
// macOS can retain a duplicate descriptor briefly while spawning a child.
struct Transaction(ManagedDirectory);

impl Transaction {
    fn open(root: &Path) -> Result<Self> {
        ManagedDirectory::open(root, DIR).map(Self)
    }
}
impl std::ops::Deref for Transaction {
    type Target = ManagedDirectory;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl Drop for Transaction {
    fn drop(&mut self) {
        if let Err(error) = self.lease.unlock() {
            eprintln!("Could not release command profile lock: {error}");
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AliasInterpreter {
    pub bin: PathBuf,
    pub version: String,
}

#[derive(Serialize)]
pub struct CommandAlias {
    pub id: String,
    pub name: String,
    pub bin: PathBuf,
    pub path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interpreter: Option<AliasInterpreter>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub revision: String,
    pub isolated: bool,
    pub managed: Vec<PathBuf>,
    /// The host can recognize superseded bindings without exposing slot names over IPC.
    #[serde(skip)]
    pub managed_flags: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub desktop_paths: Vec<PathBuf>,
    pub aliases: Vec<CommandAlias>,
    pub completed: Vec<String>,
    pub failures: Vec<String>,
    pub refresh_error: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ProfileReceipt {
    revision: String,
    completed: Vec<String>,
    failures: Vec<String>,
}

impl Snapshot {
    fn restore(mut self, owner: &ManagedDirectory) -> Result<Self> {
        if let Some(doc) = shell::read(&owner.path.join("profiles.json"))? {
            let last: ProfileReceipt =
                serde_json::from_str(&doc.text).map_err(|e| Error::new("profile", e))?;
            if last.revision == self.revision {
                self.completed = last.completed;
                self.failures = last.failures;
                return Ok(self);
            }
        } else if self.managed.is_empty() && self.aliases.is_empty() {
            return Ok(self);
        }
        self.failures.push(".bashrc, .zshrc".into());
        Ok(self)
    }
    fn record(&self, owner: &ManagedDirectory) -> Result<()> {
        let path = owner.path.join("profiles.json");
        let text = serde_json::to_string(&ProfileReceipt {
            revision: self.revision.clone(),
            completed: self.completed.clone(),
            failures: self.failures.clone(),
        })
        .map_err(|e| Error::new("profile", e))?;
        shell::write(&path, &text, shell::read(&path)?.as_ref())
    }
}

pub struct ProfileApproval {
    pub confirmed: bool,
}

pub enum Change<'a> {
    Path {
        flag: &'a str,
        item: &'a Installation,
        enabled: bool,
        python: bool,
    },
    Alias {
        bin: &'a Path,
        command: &'a Path,
        interpreter: Option<&'a AliasInterpreter>,
        id: Option<&'a str>,
        name: Option<&'a str>,
    },
    Repair,
}

#[derive(Default, Serialize)]
struct Bindings {
    paths: Vec<slots::Slot>,
    aliases: Vec<aliases::Alias>,
}
impl Bindings {
    fn read(dir: &ManagedDirectory) -> Result<Self> {
        Ok(Self {
            paths: slots::read(dir)?,
            aliases: aliases::read(dir)?,
        })
    }
    fn revision(&self) -> Result<String> {
        let bytes = serde_json::to_vec(self).map_err(|e| Error::new("encoding", e))?;
        Ok(format!("{:x}", Sha256::digest(bytes)))
    }
    fn snapshot(self, root: &Path, home: Option<&Path>) -> Result<Snapshot> {
        let alias = root.join(DIR).join("alias");
        Ok(Snapshot {
            revision: self.revision()?,
            isolated: home.is_none(),
            managed_flags: self.paths.iter().map(|slot| slot.flag.clone()).collect(),
            desktop_paths: Vec::new(),
            managed: self.paths.into_iter().map(|slot| slot.bin).collect(),
            aliases: self
                .aliases
                .into_iter()
                .map(|a| CommandAlias {
                    path: alias.join(&a.name),
                    id: a.id,
                    name: a.name,
                    bin: a.bin,
                    interpreter: a.interpreter,
                })
                .collect(),
            completed: vec![],
            failures: vec![],
            refresh_error: None,
        })
    }
}

fn home(root: &Path) -> Result<Option<PathBuf>> {
    #[cfg(target_os = "linux")]
    let home = if flyenv_platform::paths::is_desktop_profile(root) {
        let directory = PathBuf::from(
            std::env::var_os("HOME")
                .ok_or_else(|| Error::new("ownership", "Missing home directory"))?,
        );
        if !directory.is_absolute() || directory.parent().is_none() {
            return Err(Error::new("ownership", "Invalid home directory"));
        }
        flyenv_platform::paths::check_profile(&directory)?;
        Some(directory.canonicalize()?)
    } else {
        None
    };
    #[cfg(not(target_os = "linux"))]
    let home = shell::profile::home(root);
    if home.is_some() && std::env::var_os("FLYENV_POC_HOME").is_some() {
        return Err(Error::new(
            "ownership",
            "Choose a separate private data directory",
        ));
    }
    Ok(home)
}

/// Serialize explicit SDK exports with command bindings and project shell hooks.
/// Development data roots use the same private profile as command_env::change.
#[cfg(target_os = "macos")]
pub fn update_zsh_profile(
    root: &Path,
    confirmed: bool,
    update: impl FnOnce(&str) -> Result<String>,
) -> Result<()> {
    if !confirmed {
        return Err(Error::new("shellPermission", "Update .zshrc"));
    }
    let _edit = lock(&shell::EDIT)?;
    let root = root.canonicalize()?;
    let profile = home(&root)?;
    let owner = Transaction::open(&root)?;
    let directory = match profile {
        Some(home) => home,
        None => owner.create_subdirectory(Path::new("profiles"))?,
    };
    owner.mark_initialized()?;
    let path = directory.join(".zshrc");
    let doc = shell::read(&path)?;
    let current = doc.as_ref().map_or("", |file| file.text.as_str());
    let normalized = current.replace("\r\n", "\n");
    let crlf = normalized != current;
    if normalized.contains(['\r', '\0']) || crlf && normalized.replace('\n', "\r\n") != current {
        return Err(Error::new(
            "profile",
            "Unsupported or mixed .zshrc line endings",
        ));
    }
    let appended = update(&normalized)?;
    if !appended.starts_with(&normalized) || appended.contains(['\r', '\0']) {
        return Err(Error::new(
            "profile",
            "Expected an append-only shell profile change",
        ));
    }
    if appended == normalized {
        return Ok(());
    }
    let text = if crlf {
        appended.replace('\n', "\r\n")
    } else {
        appended
    };
    shell::write(&path, &text, doc.as_ref())
}

#[cfg(target_os = "macos")]
pub fn quote_profile_path(path: &Path) -> Result<String> {
    profiles::path_entry(path)
}

/// Keep path and alias changes serialized with the final runtime removal.
pub fn while_unbound<T>(root: &Path, bin: &Path, remove: impl FnOnce() -> Result<T>) -> Result<T> {
    let _edit = lock(&shell::EDIT)?;
    if root.join(DIR).try_exists()? || root.join(DIR).is_symlink() {
        let dir = Transaction::open(root)?;
        let bindings = Bindings::read(&dir)?;
        if bindings.paths.iter().any(|p| p.bin == bin)
            || bindings.aliases.iter().any(|a| {
                a.bin == bin
                    || a.command == bin
                    || a.interpreter.as_ref().is_some_and(|i| i.bin == bin)
            })
        {
            return Err(Error::new(
                "inUse",
                "Remove PATH and alias bindings before uninstalling this version",
            ));
        }
    }
    remove()
}

pub fn snapshot(root: &Path) -> Result<Snapshot> {
    let _edit = lock(&shell::EDIT)?;
    if !root.join(DIR).try_exists()? && !root.join(DIR).is_symlink() {
        return Bindings::default().snapshot(root, home(root)?.as_deref());
    }
    let root = root.canonicalize()?;
    let dir = Transaction::open(&root)?;
    Bindings::read(&dir)?
        .snapshot(&root, home(&root)?.as_deref())?
        .restore(&dir)
}

pub fn reveal(root: &Path, id: &str) -> Result<PathBuf> {
    reveal_target(root, id, |alias, dir| Some(dir.join(alias.name)))
}

pub fn reveal_interpreter(root: &Path, id: &str) -> Result<PathBuf> {
    reveal_target(root, id, |alias, _| {
        alias
            .interpreter
            .map(|i| i.bin)
            .filter(|path| path.is_file() && path.canonicalize().is_ok_and(|p| p == alias.command))
    })
}

fn reveal_target(
    root: &Path,
    id: &str,
    target: impl FnOnce(aliases::Alias, &Path) -> Option<PathBuf>,
) -> Result<PathBuf> {
    let _edit = lock(&shell::EDIT)?;
    let owner = Transaction::open(root)?;
    let dir = owner.path.join("alias");
    for a in aliases::read(&owner)? {
        if a.id == id && a.verify(&dir)? {
            return target(a, &dir).ok_or_else(|| Error::new("missing", "Alias target not found"));
        }
    }
    Err(Error::new("missing", "Alias not found"))
}

pub fn change(
    root: &Path,
    revision: &str,
    approval: ProfileApproval,
    edit: Change<'_>,
    revalidate: impl FnOnce() -> Result<()>,
) -> Result<Snapshot> {
    let _edit = lock(&shell::EDIT)?;
    let root = root.canonicalize()?;
    let home = home(&root)?;
    if home.is_some() && !approval.confirmed {
        return Err(Error::new("shellPermission", "Update .bashrc and .zshrc"));
    }
    let owner = Transaction::open(&root)?;
    let mut current = Bindings::read(&owner)?;
    if revision != current.revision()? {
        return Err(Error::new(
            "conflict",
            "Command bindings changed. Refresh and try again.",
        ));
    }
    // Waiting for a profile edit can outlive the scan or its executables.
    // Validate the selected programs again inside the transaction.
    revalidate()?;
    profiles::path_entry(&owner.path)?;
    let alias = owner.create_subdirectory(Path::new("alias"))?;
    let profile = match &home {
        Some(home) => home.clone(),
        None => owner.create_subdirectory(Path::new("profiles"))?,
    };
    owner.mark_initialized()?;
    let mut publish = || -> Result<()> {
        match edit {
            Change::Path {
                flag,
                item,
                enabled,
                python,
            } => {
                let inherited = std::env::var_os("PATH").is_some_and(|value| {
                    std::env::split_paths(&value).any(|p| {
                        p.is_absolute()
                            && !p.starts_with(&owner.path)
                            && p.canonicalize().is_ok_and(|dir| dir == item.install_dir)
                    })
                });
                if enabled && !python && inherited {
                    if let Some(old) = current.paths.iter().find(|p| p.flag == flag) {
                        let mut previous = item.clone();
                        previous.bin = old.bin.clone();
                        slots::change(&owner, flag, &previous, false, false)?;
                    }
                } else {
                    slots::change(&owner, flag, item, enabled, python)?;
                }
                current.paths = slots::read(&owner).map_err(|e| Error::new("savedRefresh", e))?;
            }
            Change::Alias {
                bin,
                command,
                interpreter,
                id,
                name,
            } => {
                current.aliases = aliases::change(&owner, bin, command, interpreter, id, name)?;
            }
            Change::Repair => {}
        }
        Ok(())
    };
    let mut refresh_error = None;
    if let Err(error) = publish() {
        if error.code != "savedRefresh" {
            return Err(error);
        }
        // The selected binding is already on disk. Try to project it again
        // from disk, without repeating any mutation of the binding itself.
        refresh_error = Some(error.to_string());
        current = Bindings::read(&owner).map_err(|e| Error::new("savedRefresh", e))?;
    }
    let applied = profiles::apply(&profile, &alias, &current.paths);
    let mut snapshot = current.snapshot(&root, home.as_deref())?;
    match applied {
        Ok((completed, failures)) => {
            snapshot.completed = completed;
            snapshot.failures = failures;
        }
        Err(e) => snapshot.failures.push(e.to_string()),
    }
    snapshot.refresh_error = refresh_error;
    if let Err(error) = snapshot.record(&owner) {
        snapshot.refresh_error = Some(error.to_string());
    }
    Ok(snapshot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inherited_descriptor_cannot_extend_a_completed_command_transaction() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let inherited = {
            let owner = Transaction::open(tmp.path())?;
            let child = owner.lease.try_clone()?;
            assert!(snapshot(tmp.path()).is_err());
            child
        };
        snapshot(tmp.path())?;
        drop(inherited);
        Ok(())
    }

    #[test]
    fn rechecks_the_selection_under_the_edit_lock_before_publishing() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let before = snapshot(root).unwrap();
        let result = change(
            root,
            &before.revision,
            ProfileApproval { confirmed: false },
            Change::Alias {
                bin: Path::new("/usr/bin/true"),
                command: Path::new("/usr/bin/true"),
                interpreter: None,
                id: None,
                name: Some("queued"),
            },
            || {
                assert!(matches!(
                    shell::EDIT.try_lock(),
                    Err(std::sync::TryLockError::WouldBlock)
                ));
                Err(Error::new("selection", "Scan invalidated while waiting"))
            },
        );
        assert_eq!(result.err().unwrap().code, "selection");
        assert!(!root.join(DIR).join("alias").exists());
        assert!(!root.join(DIR).join("profiles").exists());
        assert_eq!(snapshot(root).unwrap().revision, before.revision);
    }
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn zsh_sdk_exports_only_append_to_the_private_profile_after_confirmation() {
    use std::{fs, os::unix::fs::symlink};
    let root = tempfile::tempdir().unwrap();
    let apply = |ok| update_zsh_profile(root.path(), ok, |s| Ok(format!("{s}export A=1\n")));
    assert!(apply(false).is_err());
    assert!(!root.path().join(DIR).exists());
    apply(true).unwrap();
    let dir = root.path().join(DIR).join("profiles");
    let path = dir.join(".zshrc");
    assert!(!dir.join(".bashrc").exists());
    fs::write(&path, "# user\r\n").unwrap();
    apply(true).unwrap();
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "# user\r\nexport A=1\r\n"
    );
    assert!(update_zsh_profile(root.path(), true, |_| Ok(String::new())).is_err());
    fs::write(&path, "# user\r\n# local\n").unwrap();
    assert!(apply(true).is_err());
    fs::rename(&path, dir.join("other")).unwrap();
    symlink(dir.join("other"), &path).unwrap();
    assert!(apply(true).is_err());
}
