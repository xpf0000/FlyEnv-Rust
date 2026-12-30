//! The editable name never determines an executable. The registry resolves
//! the selected installation, plus Composer's optional interpreter.
use super::windows_local::{conflict, directory, utf8};
use crate::command_env::{AliasRequest, priority::plain};
use flyenv_shared::{Error, Result, preferences};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

const INDEX: &str = "windows-aliases.json";

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Interpreter {
    pub bin: PathBuf,
    pub version: String,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Record {
    pub id: String,
    name: String,
    bin: PathBuf,
    command: PathBuf,
    pub interpreter: Option<Interpreter>,
}
#[derive(Serialize)]
pub(super) struct Alias {
    id: String,
    name: String,
    bin: PathBuf,
    path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    interpreter: Option<Interpreter>,
}

fn valid_name(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or("").to_ascii_lowercase();
    !name.is_empty()
        && name.len() <= 251
        && !name.starts_with(['-', '.'])
        && !name.ends_with('.')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.+-".contains(&b))
        && !matches!(stem.as_str(), "con" | "prn" | "aux" | "nul")
        && !stem
            .strip_prefix("com")
            .or_else(|| stem.strip_prefix("lpt"))
            .is_some_and(|part| part.len() == 1 && matches!(part.as_bytes()[0], b'1'..=b'9'))
}

fn validate(list: &[Record]) -> Result<()> {
    let mut names = HashSet::new();
    let mut ids = HashSet::new();
    for item in list {
        if !valid_name(&item.name) {
            return Err(Error::new("aliasName", "Invalid alias name"));
        }
        if !names.insert(item.name.to_ascii_lowercase()) {
            return Err(Error::new("conflict", "Alias already exists"));
        }
        if item.id.len() != 8
            || !item.id.bytes().all(|b| b.is_ascii_hexdigit())
            || !ids.insert(&item.id)
            || item
                .interpreter
                .as_ref()
                .is_some_and(|php| php.bin != item.command || php.version.trim().is_empty())
        {
            return Err(conflict());
        }
        item.script()?;
    }
    Ok(())
}

impl Record {
    fn file(&self, base: &Path) -> PathBuf {
        base.join("alias").join(format!("{}.bat", self.name))
    }

    fn script(&self) -> Result<Vec<u8>> {
        let quoted = |path: &Path| -> Result<String> {
            let string = utf8(path)?;
            if !path.is_absolute() || string.contains(['"', '\r', '\n', '\0']) {
                return Err(conflict());
            }
            Ok(format!("\"{}\"", string.replace('%', "%%")))
        };
        let mut command = quoted(&self.command)?;
        let bin = quoted(&self.bin)?;
        if self.interpreter.is_some() {
            command.push(' ');
            command.push_str(&bin);
        }
        Ok(format!(
            "@echo off\r\n  chcp 65001>nul\r\n  setlocal DisableDelayedExpansion\r\n  {command} %*"
        )
        .into_bytes())
    }

    fn intact(&self, base: &Path) -> Result<bool> {
        let file = self.file(base);
        let metadata = match fs::symlink_metadata(&file) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
            other => other?,
        };
        let expected = self.script()?;
        if !metadata.is_file()
            || metadata.len() != expected.len() as u64
            || plain(&file.canonicalize()?.to_string_lossy()) != plain(&file.to_string_lossy())
            || fs::read(&file)? != expected
        {
            return Err(Error::new(
                "ownership",
                "Alias has been modified outside FlyEnv",
            ));
        }
        Ok(true)
    }

    fn remove(&self, base: &Path) -> Result<()> {
        if self.intact(base)? {
            fs::remove_file(self.file(base))?
        }
        Ok(())
    }

    pub fn display(&self, base: &Path) -> Alias {
        Alias {
            id: self.id.clone(),
            name: self.name.clone(),
            bin: self.bin.clone(),
            path: self.file(base),
            interpreter: self.interpreter.clone(),
        }
    }
    pub fn reveal(&self, base: &Path, interpreter: bool) -> Result<PathBuf> {
        if directory(base, "alias", false)?.is_none() || !self.intact(base)? {
            return Err(conflict());
        }
        if !interpreter {
            return Ok(self.file(base));
        }
        let php = self.interpreter.as_ref().ok_or_else(conflict)?;
        if php.bin.canonicalize()? != self.command {
            return Err(conflict());
        }
        Ok(php.bin.clone())
    }
}

pub(super) fn load(parent: &Path) -> Result<Vec<Record>> {
    let path = parent.join(INDEX);
    if path.is_symlink() {
        return Err(conflict());
    }
    let records: Vec<Record> =
        preferences::read(parent, INDEX).map_err(|e| Error::new("alias", e))?;
    validate(&records)?;
    Ok(records)
}

pub(super) struct Change {
    previous: Option<Record>,
    next: Option<Record>,
    records: Vec<Record>,
}

impl Change {
    pub fn prepare(
        base: &Path,
        mut records: Vec<Record>,
        request: &AliasRequest,
        command: PathBuf,
        interpreter: Option<Interpreter>,
    ) -> Result<Self> {
        directory(base, "alias", true)?;
        let previous = if let Some(id) = &request.id {
            let at = records
                .iter()
                .position(|row| row.id == *id && row.bin == request.bin)
                .ok_or_else(conflict)?;
            Some(records.remove(at))
        } else {
            None
        };
        let next = if let Some(name) = &request.name {
            let id = if let Some(old) = previous.as_ref() {
                old.id.clone()
            } else {
                let mut bytes = [0u8; 4];
                getrandom::fill(&mut bytes).map_err(|e| Error::new("alias", e))?;
                format!("{:08x}", u32::from_le_bytes(bytes))
            };
            let entry = Record {
                id,
                name: name.trim().into(),
                bin: request.bin.clone(),
                command,
                interpreter,
            };
            records.insert(0, entry.clone());
            Some(entry)
        } else {
            if previous.is_none() {
                return Err(conflict());
            }
            None
        };
        validate(&records)?;
        // A declined choice leaves the new batch file in place. If a
        // second explicit edit prepares exactly that file, accept it as
        // already staged without treating it as an unrelated overwrite.
        let staged = match (&previous, &next) {
            (Some(old), Some(new)) if old.name.eq_ignore_ascii_case(&new.name) => {
                matches!(new.intact(base), Ok(true))
            }
            _ => false,
        };
        if !staged && let Some(old) = &previous {
            old.remove(base)?;
        }
        if let Some(record) = &next
            && !record.intact(base)?
        {
            let mut file = fs::File::create_new(record.file(base))?;
            file.write_all(&record.script()?)?;
            file.sync_all()?;
        }
        Ok(Self {
            previous,
            next,
            records,
        })
    }

    pub fn verify(&self, base: &Path) -> Result<()> {
        if directory(base, "alias", false)?.is_none() {
            return Err(conflict());
        }
        if let Some(next) = &self.next
            && !next.intact(base)?
        {
            return Err(conflict());
        }
        if let Some(old) = &self.previous
            && self
                .next
                .as_ref()
                .is_none_or(|r| !r.name.eq_ignore_ascii_case(&old.name))
            && old.file(base).try_exists()?
        {
            return Err(conflict());
        }
        Ok(())
    }

    pub fn finish(self, base: &Path, parent: &Path) -> Result<Vec<Record>> {
        self.verify(base)?;
        let mut kept = Vec::new();
        for row in self.records {
            if matches!(row.bin.try_exists(), Ok(false))
                || matches!(row.command.try_exists(), Ok(false))
            {
                // The original cleanup is best effort. Never delete a changed wrapper.
                if let Err(error) = row.remove(base) {
                    tracing::debug!(code = error.code, "Could not remove the stale alias");
                }
            } else {
                kept.push(row)
            }
        }
        preferences::write(parent, INDEX, kept).map_err(|e| Error::new("alias", e))
    }
}

#[cfg(test)]
#[path = "aliases_tests.rs"]
mod tests;
