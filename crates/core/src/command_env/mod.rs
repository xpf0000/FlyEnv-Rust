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

#[derive(Serialize)]
pub struct CommandAlias {
    pub id: String,
    pub name: String,
    pub bin: PathBuf,
    pub path: PathBuf,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub revision: String,
    pub isolated: bool,
    pub managed: Vec<PathBuf>,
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
            managed: self.paths.into_iter().map(|slot| slot.bin).collect(),
            aliases: self
                .aliases
                .into_iter()
                .map(|a| CommandAlias {
                    path: alias.join(&a.name),
                    id: a.id,
                    name: a.name,
                    bin: a.bin,
                })
                .collect(),
            completed: vec![],
            failures: vec![],
            refresh_error: None,
        })
    }
}

fn home(root: &Path) -> Result<Option<PathBuf>> {
    let home = shell::profile::home(root);
    if home.is_some() && std::env::var_os("FLYENV_POC_HOME").is_some() {
        return Err(Error::new(
            "ownership",
            "Choose a separate private data directory",
        ));
    }
    Ok(home)
}

pub fn snapshot(root: &Path) -> Result<Snapshot> {
    let _edit = lock(&shell::EDIT)?;
    if !root.join(DIR).try_exists()? && !root.join(DIR).is_symlink() {
        return Bindings::default().snapshot(root, home(root)?.as_deref());
    }
    let root = root.canonicalize()?;
    let dir = ManagedDirectory::open(&root, DIR)?;
    Bindings::read(&dir)?
        .snapshot(&root, home(&root)?.as_deref())?
        .restore(&dir)
}

pub fn reveal(root: &Path, id: &str) -> Result<PathBuf> {
    let _edit = lock(&shell::EDIT)?;
    let owner = ManagedDirectory::open(root, DIR)?;
    let dir = owner.path.join("alias");
    for a in aliases::read(&owner)? {
        if a.id == id && a.verify(&dir)? {
            return Ok(dir.join(&a.name));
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
    let owner = ManagedDirectory::open(&root, DIR)?;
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
                id,
                name,
            } => {
                current.aliases = aliases::change(&owner, bin, command, id, name)?;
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
