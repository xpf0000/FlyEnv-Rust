//! Managed YAML and environment configuration and version-specific launch logs.
use super::CliProxyApiModule;
use flyenv_core::files;
use flyenv_module_api::{
    files::{ConfigFile, LogChunk, LogCursor},
    module::{ConfigProvider, LogProvider},
};
use flyenv_shared::{Error, Result, lock};
use std::{
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

const CONFIG_FILE: &str = "config.yaml";
const DEFAULT_FILE: &str = "config.default.yaml";

impl CliProxyApiModule {
    fn template(&self) -> Result<&'static str> {
        Ok(if (self.chinese)()? {
            include_str!("cliproxyapi.zh.yaml")
        } else {
            include_str!("cliproxyapi.yaml")
        })
    }

    fn init_config(&self) -> Result<()> {
        let root = &self.owner.path;
        let config = root.join(CONFIG_FILE);
        if !config.try_exists()? && !config.is_symlink() {
            let seed = self.template()?;
            let default = root.join(DEFAULT_FILE);
            if default.try_exists()? {
                let safe = files::checked_private_file(&default, root)?;
                let old = files::read_config(&safe, root)?;
                files::save_private_config(&safe, root, seed, &old.revision)?;
            } else {
                initialize(&default, root, seed)?;
            }
            initialize(&config, root, seed)?;
        }
        initialize(
            &root.join("cliproxyapi.env"),
            root,
            include_str!("cliproxyapi.env"),
        )
    }

    pub(super) fn document(&self, target: &str) -> Result<ConfigFile> {
        let root = &self.owner.path;
        let file = root.join(file_name(target)?);
        if !file.try_exists()? && !file.is_symlink() {
            self.init_config()?;
        }
        let mut doc = files::read_config(&files::checked_private_file(&file, root)?, root)?;
        doc.revision = format!("{target}:{}", doc.revision);
        Ok(doc)
    }

    fn log_path(&self, kind: &str) -> Result<Option<PathBuf>> {
        let stream = match kind {
            "start-out" => "out",
            "start-error" => "error",
            _ => return Err(Error::new("argument", "Unknown CLIProxyAPI log")),
        };
        Ok(self
            .selected_installation()?
            .map(|entry| self.launch_log(&entry.version, stream)))
    }

    pub(super) fn launch_log(&self, version: &str, stream: &str) -> PathBuf {
        self.owner
            .path
            .join(format!("cliproxyapi-{version}-start-{stream}.log"))
    }

    pub(super) fn open_logs(&self, version: &str) -> Result<(fs::File, fs::File)> {
        let open = |stream| {
            let path = self.launch_log(version, stream);
            initialize(&path, &self.owner.path, "")?;
            files::append_log_handle(&path, &self.owner.path)
        };
        Ok((open("out")?, open("error")?))
    }
}

fn initialize(path: &Path, owner: &Path, text: &str) -> Result<()> {
    if !path.try_exists()? && !path.is_symlink() {
        let mut staged = tempfile::NamedTempFile::new_in(owner)?;
        staged.write_all(text.as_bytes())?;
        if let Err(error) = staged.persist_noclobber(path)
            && error.error.kind() != ErrorKind::AlreadyExists
        {
            return Err(error.error.into());
        }
    }
    files::checked_private_file(path, owner).map(|_| ())
}

pub(super) fn file_name(target: &str) -> Result<&'static str> {
    match target {
        "config" => Ok(CONFIG_FILE),
        "config.default" => Ok(DEFAULT_FILE),
        "env" => Ok("cliproxyapi.env"),
        _ => Err(Error::new("argument", "Unknown CLIProxyAPI configuration")),
    }
}

impl ConfigProvider for CliProxyApiModule {
    fn read(&self) -> Result<ConfigFile> {
        self.read_target("config")
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        self.document(target)
    }
    fn default_text(&self) -> Result<Option<String>> {
        Ok(Some(self.template()?.into()))
    }
    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        file_name(target)?;
        if target == "config" {
            self.default_text()
        } else {
            Ok(None)
        }
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        let (target, digest) = revision
            .split_once(':')
            .filter(|(t, _)| matches!(*t, "config" | "env"))
            .ok_or_else(|| Error::new("conflict", "Reload the selected CLIProxyAPI file"))?;
        let root = &self.owner.path;
        let mut doc =
            files::save_private_config(&root.join(file_name(target)?), root, text, digest)?;
        doc.revision = format!("{target}:{}", doc.revision);
        Ok(doc)
    }
}

impl LogProvider for CliProxyApiModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        if let Some(path) = self.log_path(kind)? {
            files::read_log(&path, &self.owner.path, kind, cursor)
        } else {
            Ok(LogChunk {
                path: PathBuf::new(),
                text: String::new(),
                reset: true,
                exists: false,
                cursor: None,
            })
        }
    }

    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        let path = self
            .log_path(kind)?
            .ok_or_else(|| Error::new("selection", "Select a CLIProxyAPI installation"))?;
        files::clear_log(&path, &self.owner.path, kind)
    }

    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        let path = self
            .log_path(kind)?
            .ok_or_else(|| Error::new("selection", "Select a CLIProxyAPI installation"))?;
        files::clear_module_log(&path, &self.owner.path, kind, Some(id))
    }
}
