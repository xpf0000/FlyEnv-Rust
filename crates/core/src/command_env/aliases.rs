//! The caller holds the command environment's writer lock and resolves both
//! paths from the installed row. PHP's CLI may differ from the row's bin.
use super::AliasInterpreter;
use crate::{files, language_projects::shell};
use flyenv_module_api::files::ConfigFile;
use flyenv_shared::{Error, Result, managed::ManagedDirectory};
use rustix::fs::{CWD, RenameFlags, renameat_with};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    io::{ErrorKind, Write},
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
};

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Alias {
    pub id: String,
    pub name: String,
    pub bin: PathBuf,
    pub command: PathBuf,
    // Keep the original serialization (and profile revision) for unbound aliases.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interpreter: Option<AliasInterpreter>,
}

fn valid_path(path: &Path) -> bool {
    path.is_absolute()
        && path
            .to_str()
            .is_some_and(|s| !s.contains(['\0', '\r', '\n']))
}

fn validate(entries: &[Alias]) -> Result<()> {
    let mut ids = HashSet::new();
    let mut names = HashSet::new();
    for entry in entries {
        let name = &entry.name;
        if !(1..=255).contains(&name.len())
            || name.starts_with(['-', '.'])
            || !name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"_.+-".contains(&c))
        {
            return Err(Error::new("aliasName", "Invalid alias name"));
        }
        if entry.id.len() != 8
            || !entry.id.bytes().all(|c| c.is_ascii_hexdigit())
            || !ids.insert(&entry.id)
            || !valid_path(&entry.bin)
            || !valid_path(&entry.command)
            || entry.interpreter.as_ref().is_some_and(|i| {
                !valid_path(&i.bin) || entry.command == entry.bin || i.version.trim().is_empty()
            })
        {
            return Err(Error::new("ownership", "Invalid alias registration"));
        }
        if !names.insert(name.to_ascii_lowercase()) {
            return Err(Error::new(
                "conflict",
                format!("Alias already exists: {name}"),
            ));
        }
    }
    Ok(())
}

fn entries(doc: Option<&ConfigFile>) -> Result<Vec<Alias>> {
    let Some(doc) = doc else {
        return Ok(Vec::new());
    };
    let list: Vec<Alias> = serde_json::from_str(&doc.text).map_err(|e| Error::new("alias", e))?;
    validate(&list)?;
    Ok(list)
}

pub(super) fn read(owner: &ManagedDirectory) -> Result<Vec<Alias>> {
    entries(shell::read(&owner.path.join("alias.json"))?.as_ref())
}

impl Alias {
    fn script(&self, inode: u64) -> String {
        // Only validated absolute UTF-8 paths can reach this point. Disable
        // user startup files and keep empty arguments and glob characters.
        let quote = |path: &Path| format!("'{}'", path.to_string_lossy().replace('\'', "'\\''"));
        let command = quote(&self.command);
        let exec = if let Some(interpreter) = &self.interpreter {
            // Keep the selected CLI link for the editor, but never follow it
            // to a different executable after a switch outside FlyEnv.
            format!(
                "cli={}\n[[ -f \"$cli\" && \"${{cli:A}}\" == {command} ]] || exit 126\nexec {command} {}",
                quote(&interpreter.bin),
                quote(&self.bin)
            )
        } else {
            format!("exec {command}")
        };
        // Plain executable aliases only need POSIX argument forwarding.
        // The macOS interpreter binding also uses zsh's path expansion.
        let shell = if cfg!(target_os = "linux") && self.interpreter.is_none() {
            "/bin/sh"
        } else {
            "/bin/zsh"
        };
        format!(
            "#!{shell} -f\n# FlyEnv alias {} {inode}\n{exec} \"$@\"\n",
            self.id
        )
    }

    fn missing_target(&self) -> bool {
        // Permission errors and transient I/O failures do not prove removal.
        [&self.bin, &self.command]
            .into_iter()
            .chain(self.interpreter.iter().map(|i| &i.bin))
            .any(|path| matches!(fs::metadata(path), Err(e) if e.kind() == ErrorKind::NotFound))
    }

    pub(super) fn verify(&self, dir: &Path) -> Result<bool> {
        let path = dir.join(&self.name);
        let Some(doc) = shell::read(&path)? else {
            return Ok(false);
        };
        let meta = path.symlink_metadata()?;
        if !meta.is_file()
            || doc.text != self.script(meta.ino())
            || meta.len() != doc.text.len() as u64
            || meta.permissions().mode() & 0o7777 != 0o700
        {
            return Err(Error::new(
                "ownership",
                format!("Alias changed: {}", self.name),
            ));
        }
        Ok(true)
    }

    fn publish(&self, dir: &Path) -> Result<()> {
        if dir.canonicalize()? != dir {
            return Err(Error::new("ownership", "Alias directory changed"));
        }
        let mut file = tempfile::NamedTempFile::new_in(dir)?;
        file.write_all(self.script(file.as_file().metadata()?.ino()).as_bytes())?;
        file.as_file()
            .set_permissions(fs::Permissions::from_mode(0o700))?;
        file.as_file().sync_all()?;
        file.persist_noclobber(dir.join(&self.name))
            .map_err(|e| e.error)?;
        Ok(())
    }

    fn move_to(&self, from: &Path, to: &Path) -> Result<()> {
        if from.canonicalize()? != from || to.canonicalize()? != to {
            return Err(Error::new("ownership", "Alias directory changed"));
        }
        renameat_with(
            CWD,
            from.join(&self.name),
            CWD,
            to.join(&self.name),
            RenameFlags::NOREPLACE,
        )
        .map_err(std::io::Error::from)?;
        Ok(())
    }
}

fn ensure_free(dir: &Path, name: &str, old: Option<&Alias>) -> Result<()> {
    // Also enforce uniqueness on case-sensitive APFS volumes.
    for file in fs::read_dir(dir)? {
        let existing = file?.file_name();
        if existing.eq_ignore_ascii_case(name) && old.is_none_or(|a| existing != a.name.as_str()) {
            return Err(Error::new(
                "conflict",
                format!("Alias path already exists: {name}"),
            ));
        }
    }
    Ok(())
}

pub(super) fn change(
    owner: &ManagedDirectory,
    bin: &Path,
    command: &Path,
    interpreter: Option<&AliasInterpreter>,
    id: Option<&str>,
    name: Option<&str>,
) -> Result<Vec<Alias>> {
    let ledger = owner.path.join("alias.json");
    let doc = shell::read(&ledger)?;
    let before = entries(doc.as_ref())?;
    let old = id
        .map(|key| {
            before
                .iter()
                .find(|a| a.bin == bin && a.id == key)
                .ok_or_else(|| {
                    Error::new("missing", "Alias no longer belongs to this installation")
                })
        })
        .transpose()?;
    let mut next = Vec::new();
    if let Some(name) = name {
        if !bin.is_file()
            || !command.is_file()
            || command.metadata()?.permissions().mode() & 0o111 == 0
            || interpreter.is_some_and(|i| !i.bin.canonicalize().is_ok_and(|path| path == command))
        {
            return Err(Error::new("missing", "Missing alias executable"));
        }
        let id = match id {
            Some(id) => id.to_owned(),
            None => format!(
                "{:08x}",
                getrandom::u32().map_err(|e| Error::new("random", e))?
            ),
        };
        next.push(Alias {
            id,
            name: name.trim().to_owned(),
            bin: bin.to_owned(),
            command: command.to_owned(),
            interpreter: interpreter.cloned(),
        });
    } else if old.is_none() {
        return Err(Error::new("aliasName", "Missing alias name or id"));
    }
    let mut retired = Vec::new();
    for entry in &before {
        if Some(entry) == old || entry.missing_target() {
            retired.push(entry);
        } else {
            next.push(entry.clone());
        }
    }
    validate(&next)?;
    let text = serde_json::to_string(&next).map_err(|e| Error::new("alias", e))?;
    let dir = owner.create_subdirectory(Path::new("alias"))?;
    let added = next.first().filter(|_| name.is_some());
    if let Some(entry) = added {
        ensure_free(&dir, &entry.name, old)?;
    }

    // Preserve the previous inodes until the ledger commits. Recheck each
    // displaced wrapper before permitting TempDir to delete it.
    let stage = tempfile::tempdir_in(&owner.path)?;
    let mut removed = Vec::new();
    let mut published = None;
    let result = (|| -> Result<()> {
        for entry in retired {
            if entry.verify(&dir)? {
                entry.move_to(&dir, stage.path())?;
                removed.push(entry);
                if !entry.verify(stage.path())? {
                    return Err(Error::new("ownership", "Displaced alias disappeared"));
                }
            }
        }
        if let Some(entry) = added {
            entry.publish(&dir)?;
            published = Some(entry);
            if !entry.verify(&dir)? {
                return Err(Error::new("missing", "New alias disappeared"));
            }
        }
        shell::write(&ledger, &text, doc.as_ref())
    })();
    if let Err(error) = result {
        let mut failures = Vec::new();
        if let Some(entry) = published {
            let rollback = entry.verify(&dir).and_then(|present| {
                if present {
                    files::remove_private_files(
                        &owner.path,
                        Path::new("alias"),
                        std::slice::from_ref(&entry.name),
                    )?;
                }
                Ok(())
            });
            if let Err(e) = rollback {
                failures.push(e.to_string());
            }
        }
        for entry in removed {
            if let Err(e) = entry.move_to(stage.path(), &dir) {
                failures.push(e.to_string());
            }
        }
        return if failures.is_empty() {
            Err(error)
        } else {
            Err(Error::new(
                "alias",
                format!(
                    "{error}. Alias recovery failed in {}: {}",
                    stage.keep().display(),
                    failures.join(", ")
                ),
            ))
        };
    }
    stage.close().map_err(|e| Error::new("savedRefresh", e))?;
    let saved = read(owner).map_err(|e| Error::new("savedRefresh", e))?;
    if saved != next {
        return Err(Error::new(
            "savedRefresh",
            "Alias registration changed after saving",
        ));
    }
    Ok(saved)
}
