use super::{Distribution, TemporalModule};
use flyenv_core::files;
use flyenv_module_api::{
    files::{ConfigFile, LogChunk, LogCursor},
    module::{ConfigProvider, LogProvider},
};
use flyenv_shared::{Error, Result, lock};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

const SERVER_DEFAULT: &str = include_str!("defaults/temporal-server.yaml");
const CLI_DEFAULT: &str = include_str!("defaults/temporal-cli.conf");
const UI_DEFAULT: &str = include_str!("defaults/temporal-ui.yaml");

pub(super) fn ensure_file(path: &Path, root: &Path, text: &str) -> Result<()> {
    if path.try_exists()? || path.is_symlink() {
        files::checked_private_file(path, root)?;
        return Ok(());
    }
    let dir = path
        .parent()
        .ok_or_else(|| Error::new("path", "Missing Temporal file directory"))?;
    if dir.canonicalize()? != dir || !dir.starts_with(root) {
        return Err(Error::new("outsideRoot", dir.display()));
    }
    let mut staged = tempfile::NamedTempFile::new_in(dir)?;
    staged.write_all(text.as_bytes())?;
    match staged.persist_noclobber(path) {
        Ok(_) => Ok(()),
        Err(err) if err.error.kind() == std::io::ErrorKind::AlreadyExists => {
            files::checked_private_file(path, root).map(|_| ())
        }
        Err(err) => Err(err.error.into()),
    }
}

impl<D: Distribution> TemporalModule<D> {
    pub(super) fn service_config(&self, version: &str) -> Result<PathBuf> {
        let dir = self.owner.create_subdirectory(Path::new("data"))?;
        let root = &self.owner.path;
        let (text, file) = if D::DEV_SERVER {
            let db = dir.join("dev.db");
            let db = db
                .to_str()
                .filter(|path| !path.contains(['\r', '\n']))
                .ok_or_else(|| Error::new("path", "Invalid Temporal CLI database path"))?;
            (
                CLI_DEFAULT.replace("{db_path}", db),
                root.join(format!("temporal-cli-v{version}.conf")),
            )
        } else {
            let data_file = |name| -> Result<String> {
                let path = dir.join(name);
                let path = path
                    .to_str()
                    .ok_or_else(|| Error::new("path", "Invalid Temporal database path"))?;
                serde_json::to_string(path).map_err(|err| Error::new("config", err))
            };
            let text = SERVER_DEFAULT
                .replace("{default_db}", &data_file("default.db")?)
                .replace("{visibility_db}", &data_file("visibility.db")?);
            let config = self.owner.create_subdirectory(Path::new("config"))?;
            (text, config.join(format!("temporal-v{version}.yaml")))
        };
        self.initialize_config(&file, &text)?;
        Ok(file)
    }

    pub(super) fn ui_config(&self) -> Result<PathBuf> {
        let config = self.owner.create_subdirectory(Path::new("config"))?;
        let file = config.join("temporal-ui.yaml");
        self.initialize_config(&file, UI_DEFAULT)?;
        Ok(file)
    }

    fn initialize_config(&self, file: &Path, text: &str) -> Result<()> {
        let root = &self.owner.path;
        ensure_file(file, root, text)?;
        ensure_file(&default_path(file), root, text)
    }

    fn config_target(&self, target: &str) -> Result<Option<PathBuf>> {
        match target {
            "ui" if !D::DEV_SERVER => self.ui_config().map(Some),
            "config" if D::DEV_SERVER => self.selected_config(),
            "server" if !D::DEV_SERVER => self.selected_config(),
            _ => Err(Error::new("argument", "Unknown Temporal configuration")),
        }
    }

    fn selected_config(&self) -> Result<Option<PathBuf>> {
        self.selected_installation()?
            .map(|selected| self.service_config(&selected.version))
            .transpose()
    }

    pub(super) fn service_log_path(&self, version: &str, stream: &str) -> PathBuf {
        self.owner.path.join(format!(
            "{}-{version}-start-{stream}.log",
            D::MANIFEST.type_flag
        ))
    }

    pub(super) fn open_service_log(&self, version: &str, stream: &str) -> Result<fs::File> {
        let path = self.service_log_path(version, stream);
        ensure_file(&path, &self.owner.path, "")?;
        files::append_log_handle(&path, &self.owner.path)
    }

    fn log_path(&self, target: &str) -> Result<Option<PathBuf>> {
        let stream = match target {
            "start-out" if D::DEV_SERVER => "out",
            "start-error" if D::DEV_SERVER => "error",
            "server-out" if !D::DEV_SERVER => "out",
            "server-error" if !D::DEV_SERVER => "error",
            "ui-out" if !D::DEV_SERVER => {
                return Ok(Some(self.owner.path.join("temporal-ui-start-out.log")));
            }
            "ui-error" if !D::DEV_SERVER => {
                return Ok(Some(self.owner.path.join("temporal-ui-start-error.log")));
            }
            _ => return Err(Error::new("argument", "Unknown Temporal log")),
        };
        Ok(self
            .selected_installation()?
            .map(|selected| self.service_log_path(&selected.version, stream)))
    }
}

pub(super) fn default_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".default");
    name.into()
}

fn bind_revision(mut file: ConfigFile, target: &str) -> Result<ConfigFile> {
    let name = file
        .path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| Error::new("path", "Invalid Temporal file name"))?;
    file.revision = format!("{target}:{name}:{}", file.revision);
    Ok(file)
}

impl<D: Distribution> ConfigProvider for TemporalModule<D> {
    fn read(&self) -> Result<ConfigFile> {
        self.read_target(if D::DEV_SERVER { "config" } else { "server" })
    }

    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        let file = self
            .config_target(target)?
            .ok_or_else(|| Error::new("selection", "Select an installed Temporal version"))?;
        bind_revision(files::read_config(&file, &self.owner.path)?, target)
    }

    fn default_text(&self) -> Result<Option<String>> {
        self.default_for_target(if D::DEV_SERVER { "config" } else { "server" })
    }

    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        let _files = lock(&self.files)?;
        self.config_target(target)?
            .map(|file| {
                files::read_config(&default_path(&file), &self.owner.path)
                    .map(|document| document.text)
            })
            .transpose()
    }

    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let (target, name, digest) = revision
            .split_once(':')
            .and_then(|(target, rest)| {
                rest.split_once(':')
                    .map(|(name, digest)| (target, name, digest))
            })
            .ok_or_else(|| Error::new("conflict", "Reload the selected Temporal configuration"))?;
        let _files = lock(&self.files)?;
        let file = self
            .config_target(target)?
            .filter(|path| path.file_name().is_some_and(|value| value == name))
            .ok_or_else(|| Error::new("conflict", "Temporal configuration selection changed"))?;
        bind_revision(
            files::save_private_config(&file, &self.owner.path, text, digest)?,
            target,
        )
    }
}

impl<D: Distribution> LogProvider for TemporalModule<D> {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        let Some(path) = self.log_path(kind)? else {
            return Ok(LogChunk {
                path: PathBuf::new(),
                text: String::new(),
                reset: true,
                exists: false,
                cursor: None,
            });
        };
        files::read_log(&path, &self.owner.path, kind, cursor)
    }

    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        let path = self
            .log_path(kind)?
            .ok_or_else(|| Error::new("selection", "Select a Temporal log"))?;
        files::clear_log(&path, &self.owner.path, kind)
    }

    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        let path = self
            .log_path(kind)?
            .ok_or_else(|| Error::new("selection", "Select a Temporal log"))?;
        files::clear_module_log(&path, &self.owner.path, kind, Some(id))
    }
}
