//! The one configuration file and the selected release's two original launch logs.
use super::RustFsModule;
use flyenv_core::files;
use flyenv_module_api::{
    files::{ConfigFile, LogChunk, LogCursor},
    module::{ConfigProvider, LogProvider},
};
use flyenv_shared::{Error, Result, lock};
use std::{
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

pub(super) const CONFIG: &str = "rustfs.conf";

impl RustFsModule {
    pub(super) fn config_document(&self) -> Result<ConfigFile> {
        let root = &self.owner.path;
        let file = flyenv_core::user_config::server_config_path(root, CONFIG)?;
        if file.parent() == Some(root) {
            initialize(&file, root, "")?;
        }
        flyenv_core::user_config::read_server_config(root, CONFIG)
    }

    fn log_path(&self, kind: &str) -> Result<Option<PathBuf>> {
        let stream = match kind {
            "start-out" => "out",
            "start-error" => "error",
            _ => return Err(Error::new("argument", "Unknown RustFS log")),
        };
        Ok(self
            .selected_installation()?
            .map(|entry| self.launch_log(&entry.version, stream)))
    }

    pub(super) fn launch_log(&self, version: &str, stream: &str) -> PathBuf {
        self.owner
            .path
            .join(format!("rustfs-{version}-start-{stream}.log"))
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

fn config_target(target: &str) -> Result<()> {
    if target != "config" {
        return Err(Error::new("argument", "Unknown RustFS configuration"));
    }
    Ok(())
}

impl ConfigProvider for RustFsModule {
    fn read(&self) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        self.config_document()
    }

    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        config_target(target)?;
        self.read()
    }

    fn default_text(&self) -> Result<Option<String>> {
        Ok(None)
    }

    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        config_target(target)?;
        self.default_text()
    }

    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        let root = &self.owner.path;
        let file = flyenv_core::user_config::server_config_path(root, CONFIG)?;
        flyenv_core::user_config::save_server_config(root, &file, text, revision)
    }
}

impl LogProvider for RustFsModule {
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
            .ok_or_else(|| Error::new("selection", "Select a RustFS installation"))?;
        files::clear_log(&path, &self.owner.path, kind)
    }

    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        let path = self
            .log_path(kind)?
            .ok_or_else(|| Error::new("selection", "Select a RustFS installation"))?;
        files::clear_module_log(&path, &self.owner.path, kind, Some(id))
    }
}
