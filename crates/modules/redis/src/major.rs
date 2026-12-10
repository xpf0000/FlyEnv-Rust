//! The major is derived from an installation observed by the module, never from a caller's path.
use super::RedisModule;
use flyenv_core::files;
use flyenv_module_api::{files::ConfigFile, preferences::VersionPreferencesProvider};
use flyenv_shared::{Error, Result, lock};
use serde::Serialize;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Serialize)]
pub struct DocumentTarget {
    pub major: u32,
    pub kind: String,
}

pub(super) struct MajorFiles {
    pub target: DocumentTarget,
    pub binary: PathBuf,
    pub config: PathBuf,
    pub default: PathBuf,
    pub data: PathBuf,
    pub log: PathBuf,
    pub pid: PathBuf,
}

impl RedisModule {
    pub fn document_target(&self) -> Result<DocumentTarget> {
        self.document_target_for(None)
    }
    pub fn document_target_for(&self, expected_bin: Option<&Path>) -> Result<DocumentTarget> {
        let _files = lock(&self.files)?;
        let target = self.major_files(None)?;
        if expected_bin.is_some_and(|bin| bin != target.binary) {
            return Err(Error::new(
                "superseded",
                "Redis executable selection changed",
            ));
        }
        Ok(target.target)
    }

    pub(super) fn hold_target(
        &self,
        paths: Option<&MajorFiles>,
        bound: bool,
    ) -> Result<Option<std::sync::MutexGuard<'_, ()>>> {
        let Some(paths) = paths else {
            return Ok(None);
        };
        let guard = lock(&self.files)?;
        let target = if bound {
            self.major_for(paths.binary.clone(), Some(&paths.target.kind))
        } else {
            self.major_files(Some(&paths.target.kind))
        };
        target.map_err(|error| {
            if error.code == "selection" {
                Error::new("superseded", "Redis executable selection changed")
            } else {
                error
            }
        })?;
        Ok(Some(guard))
    }

    pub(super) fn major_files(&self, expected: Option<&str>) -> Result<MajorFiles> {
        self.major_for(PathBuf::from(self.get_preferences()?.selected), expected)
    }
    pub(super) fn major_for(&self, bin: PathBuf, expected: Option<&str>) -> Result<MajorFiles> {
        if !self.product {
            return Err(Error::new(
                "unsupported_capability",
                "Version-specific documents require product mode",
            ));
        }
        let root = &self.owner.path;
        if root.canonicalize()? != *root {
            return Err(Error::new("ownership", root.display()));
        }
        let known = lock(&self.bins)?
            .get(&bin)
            .cloned()
            .ok_or_else(|| Error::new("selection", "Select a verified Redis installation"))?;
        let version = self.cache.version(
            &bin,
            "redis/-v/1",
            flyenv_platform::command::check_active,
            Self::valid_version,
            Self::version,
        )?;
        if known != version {
            return Err(Error::new(
                "selection",
                "Redis changed; refresh installations",
            ));
        }
        let major = flyenv_platform::discovery::version_components(&version)
            .and_then(|parts| parts.first().copied())
            .filter(|n| *n > 0)
            .ok_or_else(|| Error::new("version", "Invalid Redis major version"))?;
        let kind = format!("server:{version}:{}", bin.display());
        if expected.is_some_and(|value| value != kind) {
            return Err(Error::new("superseded", "Redis document selection changed"));
        }
        Ok(MajorFiles {
            target: DocumentTarget { major, kind },
            binary: bin,
            config: root.join(format!("redis-{major}.conf")),
            default: root.join(format!("redis-{major}-default.conf")),
            log: root.join(format!("redis-{major}.log")),
            data: root.join(format!("db-{major}")),
            pid: root.join("redis.pid"),
        })
    }

    pub(super) fn prepare(&self, fileset: &MajorFiles) -> Result<()> {
        let root = &self.owner.path;
        let main = private_if_present(&fileset.config, root)?;
        let default = private_if_present(&fileset.default, root)?;
        self.owner
            .create_subdirectory(Path::new(&format!("db-{}", fileset.target.major)))?;
        if main && default {
            return Ok(());
        }
        let template = fileset.template()?;
        for (path, exists) in [(&fileset.config, main), (&fileset.default, default)] {
            if !exists {
                let mut temp = tempfile::NamedTempFile::new_in(root)?;
                temp.write_all(template.as_bytes())?;
                temp.as_file().sync_all()?;
                match temp.persist_noclobber(path) {
                    Ok(_) => (),
                    Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => {
                        files::checked_private_file(path, root)?;
                    }
                    Err(e) => return Err(e.error.into()),
                }
            }
        }
        Ok(())
    }

    pub(super) fn read_major(&self, expected: Option<&str>, default: bool) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let target = self.major_files(expected)?;
        self.prepare(&target)?;
        let path = if default {
            &target.default
        } else {
            &target.config
        };
        let mut doc = files::read_config(path, &self.owner.path)?;
        doc.revision = target.revision(&doc.revision);
        Ok(doc)
    }

    pub(super) fn save_major(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let target = self.major_files(None)?;
        files::checked_private_file(&target.config, &self.owner.path)?;
        let current = files::read_config(&target.config, &self.owner.path)?;
        if revision != target.revision(&current.revision) {
            return Err(Error::new(
                "conflict",
                "Redis document or selection changed",
            ));
        }
        target.options(text)?;
        let mut saved =
            files::save_config(&target.config, &self.owner.path, text, &current.revision)?;
        saved.revision = target.revision(&saved.revision);
        Ok(saved)
    }
}

pub(super) fn private_if_present(path: &Path, root: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
        Ok(_) => {
            files::checked_private_file(path, root)?;
            Ok(true)
        }
    }
}

impl MajorFiles {
    fn revision(&self, digest: &str) -> String {
        format!("{}:{digest}", self.target.kind)
    }

    fn template(&self) -> Result<String> {
        let mut source = if cfg!(windows) {
            include_str!("../templates/redis-windows.conf")
        } else {
            include_str!("../templates/redis-unix.conf")
        }
        .to_owned();
        for (token, path) in [
            ("#PID_PATH#", &self.pid),
            ("#LOG_PATH#", &self.log),
            ("#DB_PATH#", &self.data),
        ] {
            let value = quoted_path(path)?;
            source = source
                .replace(&format!("\"{token}\""), token)
                .replace(token, &value);
        }
        Ok(source)
    }
}

pub(super) fn quoted_path(path: &Path) -> Result<String> {
    let value = path
        .to_str()
        .filter(|p| !p.chars().any(char::is_control))
        .ok_or_else(|| {
            Error::new(
                "ownership",
                "Redis configuration requires a valid text path",
            )
        })?;
    Ok(format!(
        "\"{}\"",
        value.replace('\\', "\\\\").replace('"', "\\\"")
    ))
}

impl MajorFiles {
    pub(super) fn options(&self, text: &str) -> Result<super::config::Options> {
        use std::ffi::OsString;
        let mut port = 6379;
        let mut timeout = 0;
        let mut arguments: Vec<OsString> = Vec::new();
        let mut auth = None;
        for (i, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, value) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            let value = value.trim();
            let bad = || {
                Error::new(
                    "argument",
                    format!(
                        "Invalid or unsupported Redis directive {key} on line {}",
                        i + 1
                    ),
                )
            };
            let word = || value.parse::<u32>().map_err(|_| bad());
            match key.to_ascii_lowercase().as_str() {
                "pidfile" | "logfile" | "dir" => {
                    let path = match key.to_ascii_lowercase().as_str() {
                        "pidfile" => &self.pid,
                        "logfile" => &self.log,
                        _ => &self.data,
                    };
                    if value != quoted_path(path)? && Some(value) != path.to_str() {
                        return Err(bad());
                    }
                }
                "bind" if value == "127.0.0.1" => (),
                "protected-mode" if value == "yes" => (),
                "daemonize" if matches!(value, "yes" | "no") => (),
                "port" => {
                    port = u16::try_from(word()?)
                        .ok()
                        .filter(|p| *p >= 1024)
                        .ok_or_else(bad)?
                }
                "timeout" => timeout = word()?,
                "save" => {
                    if value == "\"\"" {
                        arguments.extend(["--save".into(), "".into()]);
                    } else {
                        let parts: Vec<_> = value.split_whitespace().collect();
                        if parts.len() != 2 || !parts.iter().all(|v| v.parse::<u32>().is_ok()) {
                            return Err(bad());
                        }
                        arguments.push("--save".into());
                        arguments.extend(parts.into_iter().map(OsString::from));
                    }
                }
                "loglevel" if matches!(value, "debug" | "verbose" | "notice" | "warning") => {
                    push(&mut arguments, key, value)
                }
                "databases" | "maxclients" if word().is_ok_and(|v| v > 0) => {
                    push(&mut arguments, key, value)
                }
                "maxmemory" if memory_size(value) => push(&mut arguments, key, value),
                "rdbcompression" | "appendonly" if matches!(value, "yes" | "no") => {
                    push(&mut arguments, key, value)
                }
                "appendfsync" if matches!(value, "always" | "everysec" | "no") => {
                    push(&mut arguments, key, value)
                }
                "dbfilename" if value == "dump.rdb" => push(&mut arguments, key, value),
                "appendfilename" if value == "appendonly.aof" => push(&mut arguments, key, value),
                "appenddirname" if value == "appendonlydir" => push(&mut arguments, key, value),
                "requirepass" => auth = super::auth::Password::parse(value)?,
                _ => return Err(bad()),
            }
        }
        Ok(super::config::Options {
            port,
            timeout,
            arguments,
            auth,
        })
    }
    pub(super) fn check_data(&self, root: &Path) -> Result<()> {
        if self.data.canonicalize()? != self.data {
            return Err(Error::new("ownership", self.data.display()));
        }
        private_if_present(&self.data.join("dump.rdb"), root)?;
        private_if_present(&self.data.join("appendonly.aof"), root)?;
        let parts = self.data.join("appendonlydir");
        if parts.is_symlink() {
            return Err(Error::new("ownership", parts.display()));
        }
        if !parts.try_exists()? {
            return Ok(());
        }
        if parts.canonicalize()? != parts || !parts.is_dir() {
            return Err(Error::new("ownership", parts.display()));
        }
        for part in fs::read_dir(&parts)? {
            files::checked_private_file(&part?.path(), &parts)?;
        }
        let manifest = parts.join("appendonly.aof.manifest");
        if manifest.try_exists()? {
            let doc = files::read_config(&manifest, &parts)?;
            for line in doc
                .text
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
            {
                let mut words = line.split_whitespace();
                let name = words
                    .next()
                    .filter(|v| *v == "file")
                    .and_then(|_| words.next());
                let name = name
                    .filter(|v| {
                        v.starts_with("appendonly.aof.")
                            && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.')
                    })
                    .ok_or_else(|| {
                        Error::new("ownership", "Unexpected file in Redis AOF manifest")
                    })?;
                files::checked_private_file(&parts.join(name), &parts)?;
            }
        }
        Ok(())
    }
}

fn push(arguments: &mut Vec<std::ffi::OsString>, key: &str, value: &str) {
    arguments.push(format!("--{key}").into());
    arguments.push(value.into());
}
fn memory_size(value: &str) -> bool {
    let count = value.bytes().take_while(u8::is_ascii_digit).count();
    count > 0
        && value[..count].parse::<u64>().is_ok()
        && matches!(
            value[count..].to_ascii_lowercase().as_str(),
            "" | "b" | "k" | "kb" | "m" | "mb" | "g" | "gb"
        )
}
