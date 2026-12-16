//! Managed TOML configuration and version-specific launch logs.
use super::NumaModule;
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

pub(super) const CONFIG_FILE: &str = "numa.toml";
pub(super) const DEFAULT_FILE: &str = "numa.default.toml";

impl NumaModule {
    pub(super) fn config_document(&self) -> Result<ConfigFile> {
        let root = &self.owner.path;
        let file = root.join(CONFIG_FILE);
        if !file.try_exists()? && !file.is_symlink() {
            let seed = self.seed()?;
            initialize(&root.join(DEFAULT_FILE), root, &seed)?;
            initialize(&file, root, &seed)?;
        }
        let safe = files::checked_private_file(&file, root)?;
        files::read_config(&safe, root)
    }

    fn seed(&self) -> Result<String> {
        // The original English and Chinese templates are byte-identical at c39c72d.
        let path = self.owner.path.join("data");
        let data = path
            .to_str()
            .ok_or_else(|| Error::new("path", "Invalid Numa data directory"))?;
        Ok(include_str!("numa.toml").replace(
            "\"#FLYENV_DATA_DIR#\"",
            &toml_edit::Value::from(data).to_string(),
        ))
    }

    fn log_path(&self, kind: &str) -> Result<Option<PathBuf>> {
        let stream = match kind {
            "start-error" => "error",
            _ => return Err(Error::new("argument", "Unknown Numa log")),
        };
        Ok(self
            .selected_installation()?
            .map(|entry| self.launch_log(&entry.version, stream)))
    }

    fn launch_log(&self, version: &str, stream: &str) -> PathBuf {
        self.owner
            .path
            .join(format!("numa-{version}-start-{stream}.log"))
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

fn config_target(target: &str) -> Result<()> {
    if target != "config" {
        return Err(Error::new("argument", "Unknown Numa configuration"));
    }
    Ok(())
}

impl ConfigProvider for NumaModule {
    fn read(&self) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        self.config_document()
    }

    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        config_target(target)?;
        self.read()
    }

    fn default_text(&self) -> Result<Option<String>> {
        let _files = lock(&self.files)?;
        self.config_document()?;
        self.seed().map(Some)
    }

    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        config_target(target)?;
        self.default_text()
    }

    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        files::save_private_config(
            &self.owner.path.join(CONFIG_FILE),
            &self.owner.path,
            text,
            revision,
        )
    }
}

impl LogProvider for NumaModule {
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
            .ok_or_else(|| Error::new("selection", "Select a Numa installation"))?;
        files::clear_log(&path, &self.owner.path, kind)
    }

    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        let path = self
            .log_path(kind)?
            .ok_or_else(|| Error::new("selection", "Select a Numa installation"))?;
        files::clear_module_log(&path, &self.owner.path, kind, Some(id))
    }
}
