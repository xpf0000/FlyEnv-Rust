//! The module serializes all configuration operations, including startup and raw saves.
mod files;
mod lang;
#[cfg(test)]
mod tests;

use crate::proxy::{self, Proxies, ProxyRow};
pub(crate) use files::{directory, exists};
pub use files::{read, write};
use flyenv_shared::{Error, Result};
pub(crate) use lang::Lang;
use serde::Serialize;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const DEFAULT: &str = "frpc.toml";
const STATE: &str = "configs.json";

#[derive(Serialize)]
pub struct ConfigRow {
    pub name: String,
    pub path: PathBuf,
    pub active: bool,
    pub note: String,
}

#[derive(Serialize)]
pub struct RawConfig {
    pub name: String,
    pub content: String,
}

#[derive(Serialize)]
struct State {
    active: String,
    notes: BTreeMap<String, String>,
}

pub struct Profiles<'a> {
    root: &'a Path,
    lang: Lang,
}

fn valid_name(name: &str) -> bool {
    if name.len() <= 5
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return false;
    }
    let device = name
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    !matches!(
        device.as_bytes(),
        b"con"
            | b"prn"
            | b"aux"
            | b"nul"
            | [b'c', b'o', b'm', b'1'..=b'9']
            | [b'l', b'p', b't', b'1'..=b'9']
    )
}

impl<'a> Profiles<'a> {
    pub fn new(root: &'a Path, zh: bool) -> Self {
        Self {
            root,
            lang: Lang(zh),
        }
    }

    fn template(&self) -> String {
        [
            self.lang.text("configComment"),
            r#"serverAddr = "127.0.0.1""#,
            "serverPort = 7000",
            "",
            self.lang.text("tokenComment"),
            r#"auth.method = "token""#,
            r#"auth.token = """#,
            "",
            r#"log.to = "console""#,
            r#"log.level = "info""#,
            self.lang.text("logComment"),
            "log.disablePrintColor = true",
            "",
        ]
        .join("\n")
    }

    fn snapshot(&self) -> Result<(Vec<String>, State)> {
        directory(self.root)?;
        let mut names = Vec::new();
        for entry in fs::read_dir(self.root)? {
            let entry = entry?;
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            if name.to_ascii_lowercase().ends_with(".toml")
                && entry.file_type()?.is_file()
                && exists(&entry.path())?
            {
                names.push(name);
            }
        }
        names.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
        let path = self.root.join(STATE);
        let old: serde_json::Map<String, Value> = if exists(&path)? {
            serde_json::from_str(&read(&path)?)
                .map_err(|_| self.lang.error("invalidProfileState"))?
        } else {
            Default::default()
        };
        if names.is_empty() {
            write(&self.root.join(DEFAULT), &self.template(), true)?;
            names.push(DEFAULT.to_owned());
        }
        let requested = old.get("active").and_then(Value::as_str);
        let active = names
            .iter()
            .find(|n| Some(n.as_str()) == requested)
            .or_else(|| names.iter().find(|n| n.as_str() == DEFAULT))
            .or_else(|| names.first())
            .ok_or_else(|| self.lang.error("fileMissing"))?
            .to_owned();
        let notes = names
            .iter()
            .filter_map(|name| {
                let note = old.get("notes")?.get(name)?.as_str()?;
                Some((name.to_owned(), note.to_owned()))
            })
            .collect();
        Ok((names, State { active, notes }))
    }

    fn save(&self, state: &State) -> Result<()> {
        let mut json = serde_json::to_string_pretty(state)
            .map_err(|_| self.lang.error("invalidProfileState"))?;
        json.push('\n');
        write(&self.root.join(STATE), &json, false)
    }

    fn find(&self, names: &[String], name: &str) -> Result<PathBuf> {
        if !names.iter().any(|n| n == name) {
            return Err(self.lang.error("fileMissing"));
        }
        Ok(self.root.join(name))
    }

    pub fn list(&self) -> Result<Vec<ConfigRow>> {
        let (names, mut state) = self.snapshot()?;
        Ok(names
            .into_iter()
            .map(|name| ConfigRow {
                active: name == state.active,
                path: self.root.join(&name),
                note: state.notes.remove(&name).unwrap_or_default(),
                name,
            })
            .collect())
    }

    pub fn get(&self, name: Option<&str>) -> Result<ConfigRow> {
        self.list()?
            .into_iter()
            .find(|row| name.map_or(row.active, |n| row.name == n))
            .ok_or_else(|| self.lang.error("fileMissing"))
    }

    pub fn active(&self) -> Result<PathBuf> {
        Ok(self.get(None)?.path)
    }

    pub fn create(&self, name: &str, note: &str) -> Result<()> {
        let mut name = name.trim().to_owned();
        if !name.to_ascii_lowercase().ends_with(".toml") {
            name.push_str(".toml")
        }
        if !valid_name(&name) {
            return Err(self.lang.error("invalidFileName"));
        }
        let (names, mut state) = self.snapshot()?;
        if names.iter().any(|n| n.eq_ignore_ascii_case(&name)) {
            return Err(self.lang.with("profileExists", "{name}", &name));
        }
        let path = self.root.join(&name);
        write(&path, &self.template(), true)?;
        if !note.trim().is_empty() {
            state.notes.insert(name, note.trim().to_owned());
            if let Err(err) = self.save(&state) {
                files::remove(&path)
                    .map_err(|rollback| self.rollback("noteWriteFailed", &err, &rollback))?;
                return Err(err);
            }
        }
        Ok(())
    }

    fn rollback(&self, code: &'static str, err: &Error, rollback: &Error) -> Error {
        Error::new(
            code,
            format!("{} ({err}, {rollback})", self.lang.text(code)),
        )
    }

    pub fn set_note(&self, name: &str, note: &str) -> Result<()> {
        let (names, mut state) = self.snapshot()?;
        self.find(&names, name)?;
        let note = note.trim();
        if state
            .notes
            .get(name)
            .map(String::as_str)
            .unwrap_or_default()
            == note
        {
            return Ok(());
        }
        if note.is_empty() {
            state.notes.remove(name);
        } else {
            state.notes.insert(name.to_owned(), note.to_owned());
        }
        self.save(&state)
    }

    pub fn activate(&self, name: &str) -> Result<bool> {
        let (names, mut state) = self.snapshot()?;
        self.find(&names, name)?;
        if state.active == name {
            return Ok(false);
        }
        state.active = name.to_owned();
        self.save(&state)?;
        Ok(true)
    }

    pub fn remove(&self, name: &str) -> Result<bool> {
        self.remove_with(name, files::remove)
    }

    fn remove_with(&self, name: &str, unlink: impl FnOnce(&Path) -> Result<()>) -> Result<bool> {
        let (names, state) = self.snapshot()?;
        let path = self.find(&names, name)?;
        let fallback = names
            .iter()
            .find(|n| n.as_str() != name)
            .ok_or_else(|| self.lang.error("lastProfile"))?;
        let changed = state.active == name;
        let update = changed || state.notes.contains_key(name);
        if update {
            let mut notes = state.notes.clone();
            notes.remove(name);
            self.save(&State {
                active: if changed {
                    fallback.clone()
                } else {
                    state.active.clone()
                },
                notes,
            })?;
        }
        if let Err(err) = unlink(&path) {
            if update {
                self.save(&state)
                    .map_err(|rollback| self.rollback("deleteFailed", &err, &rollback))?;
            }
            return Err(err);
        }
        Ok(changed)
    }

    pub fn raw(&self, name: Option<&str>) -> Result<RawConfig> {
        let row = self.get(name)?;
        Ok(RawConfig {
            name: row.name,
            content: read(&row.path)?,
        })
    }

    pub fn save_raw(&self, name: &str, previous: &str, content: &str) -> Result<bool> {
        let row = self.get(Some(name))?;
        if content.trim().is_empty() {
            return Err(self.lang.error("emptyConfig"));
        }
        if read(&row.path)? != previous {
            return Err(self.lang.error("conflict"));
        }
        if previous == content {
            return Ok(false);
        }
        write(&row.path, content, false)?;
        Ok(row.active)
    }

    pub fn proxies(&self) -> Result<Proxies> {
        let raw = self.raw(None)?;
        Ok(Proxies {
            profile: raw.name,
            rows: proxy::parse(&raw.content, self.lang)?,
        })
    }

    pub fn change_proxy(
        &self,
        profile: &str,
        name: Option<&str>,
        input: Option<ProxyRow>,
    ) -> Result<bool> {
        if self.get(None)?.name != profile {
            return Err(self.lang.error("profileChanged"));
        }
        let path = self.root.join(profile);
        let content = read(&path)?;
        let updated = proxy::edit(&content, name, input, self.lang)?;
        if content == updated {
            return Ok(false);
        }
        if self.get(None)?.name != profile {
            return Err(self.lang.error("profileChanged"));
        }
        if read(&path)? != content {
            return Err(self.lang.error("conflict"));
        }
        write(&path, &updated, false)?;
        Ok(true)
    }
}
