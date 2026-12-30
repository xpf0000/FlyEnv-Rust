//! The one environment file and the selected release's two original launch logs.
use super::ZincSearchModule;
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

pub(super) const ENV_FILE: &str = "zincsearch.env";
pub(super) const DEFAULT_FILE: &str = "zincsearch.env.default";

impl ZincSearchModule {
    pub(super) fn files_root(&self) -> Result<PathBuf> {
        flyenv_core::user_config::server_file_root(&self.owner.path, ENV_FILE)
    }
    pub(super) fn config_document(&self) -> Result<ConfigFile> {
        let root = &flyenv_core::user_config::prepare_server_root(&self.owner.path, ENV_FILE)?;
        let file = root.join(ENV_FILE);
        if !file.try_exists()? && !file.is_symlink() {
            let data = root.join("data");
            let data = data
                .to_str()
                .filter(|path| !path.contains(['\r', '\n']))
                .ok_or_else(|| Error::new("path", "Invalid ZincSearch data directory"))?;
            let seed = format!(
                "# ZincSearch Environment Variables\n# Reference: https://zincsearch-docs.zinc.dev/quickstart/\n\nZINC_FIRST_ADMIN_USER=admin\nZINC_FIRST_ADMIN_PASSWORD=admin\nZINC_DATA_PATH={data}\nZINC_SERVER_ADDRESS=127.0.0.1\nZINC_SERVER_PORT=4080\nZINC_LOG_LEVEL=info\n"
            );
            initialize(&file, root, &seed)?;
            initialize(&root.join(DEFAULT_FILE), root, &seed)?;
        }
        flyenv_core::user_config::read_server_config(&self.owner.path, ENV_FILE)
    }

    fn log_path(&self, kind: &str) -> Result<Option<PathBuf>> {
        let stream = match kind {
            "start-out" => "out",
            "start-error" => "error",
            _ => return Err(Error::new("argument", "Unknown ZincSearch log")),
        };
        let root = self.files_root()?;
        Ok(self
            .selected_installation()?
            .map(|entry| Self::launch_log(&root, &entry.version, stream)))
    }

    pub(super) fn launch_log(root: &Path, version: &str, stream: &str) -> PathBuf {
        root.join(format!("zincsearch-{version}-start-{stream}.log"))
    }

    pub(super) fn open_logs(&self, version: &str) -> Result<(fs::File, fs::File)> {
        let root = self.files_root()?;
        let open = |stream| {
            let path = Self::launch_log(&root, version, stream);
            initialize(&path, &root, "")?;
            files::append_log_handle(&path, &root)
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
        return Err(Error::new("argument", "Unknown ZincSearch configuration"));
    }
    Ok(())
}

impl ConfigProvider for ZincSearchModule {
    fn read(&self) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        files::check_editor_path(&self.files_root()?.join(ENV_FILE))?;
        self.config_document()
    }

    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        config_target(target)?;
        self.read()
    }

    fn default_text(&self) -> Result<Option<String>> {
        let _files = lock(&self.files)?;
        files::check_editor_path(&self.files_root()?.join(ENV_FILE))?;
        let root = self.files_root()?;
        let default = root.join(DEFAULT_FILE);
        if !default.try_exists()? && !default.is_symlink() {
            return Ok(None);
        }
        let path = files::checked_private_file(&default, &root)?;
        Ok(Some(files::read_config(&path, &root)?.text))
    }

    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        config_target(target)?;
        self.default_text()
    }

    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        files::check_editor_path(&self.files_root()?.join(ENV_FILE))?;
        flyenv_core::user_config::save_server_config(
            &self.owner.path,
            &self.files_root()?.join(ENV_FILE),
            text,
            revision,
        )
    }
}

impl LogProvider for ZincSearchModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        if let Some(path) = self.log_path(kind)? {
            files::read_log(&path, &self.files_root()?, kind, cursor)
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
            .ok_or_else(|| Error::new("selection", "Select a ZincSearch installation"))?;
        files::clear_log(&path, &self.files_root()?, kind)
    }

    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        let path = self
            .log_path(kind)?
            .ok_or_else(|| Error::new("selection", "Select a ZincSearch installation"))?;
        files::clear_module_log(&path, &self.files_root()?, kind, Some(id))
    }
}
