use super::{Distribution, TemporalModule};
use flyenv_core::service_files as files;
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
    pub(super) fn file_root(&self) -> Result<PathBuf> {
        // The private layout created data for every server config, and config
        // for UI-only installs. Keep that cohort, including its SQLite files.
        for name in ["config", "data"] {
            let path = self.owner.path.join(name);
            if path.is_symlink() || path.try_exists()? {
                return Ok(self.owner.path.clone());
            }
        }
        flyenv_core::user_config::server_directory(&self.owner.path)
    }

    fn directory(&self, root: &Path, relative: &str) -> Result<PathBuf> {
        if !root.try_exists()? {
            fs::create_dir_all(root)?;
        }
        if self.file_root()? != root {
            return Err(Error::new(
                "ownership",
                "The Temporal server directory changed",
            ));
        }
        let dir = flyenv_shared::managed::create_subdirectory_in(root, Path::new(relative))?;
        if root != self.owner.path
            && !flyenv_core::user_config::desktop_default(&self.owner.path, &dir, relative)?
        {
            return Err(Error::new("ownership", dir.display()));
        }
        Ok(dir)
    }

    pub(super) fn service_config(&self, version: &str) -> Result<PathBuf> {
        let root = self.file_root()?;
        let file = if D::DEV_SERVER {
            root.join(format!("temporal-cli-v{version}.conf"))
        } else {
            root.join("config")
                .join(format!("temporal-v{version}.yaml"))
        };
        if file.try_exists()? || file.is_symlink() {
            files::checked_private_file(&file, &root)?;
            return Ok(file);
        }
        let dir = self.directory(&root, "data")?;
        let text = if D::DEV_SERVER {
            let db = dir.join("dev.db");
            let db = db
                .to_str()
                .filter(|path| !path.contains(['\r', '\n']))
                .ok_or_else(|| Error::new("path", "Invalid Temporal CLI database path"))?;
            #[cfg(windows)]
            let plain = flyenv_platform::discovery::windows::external_path(db).replace('\\', "/");
            #[cfg(windows)]
            let db = plain.as_str();
            CLI_DEFAULT.replace("{db_path}", db)
        } else {
            self.directory(&root, "config")?;
            let data_file = |name| -> Result<String> {
                let path = dir.join(name);
                let path = path
                    .to_str()
                    .ok_or_else(|| Error::new("path", "Invalid Temporal database path"))?;
                #[cfg(windows)]
                let plain =
                    flyenv_platform::discovery::windows::external_path(path).replace('\\', "/");
                #[cfg(windows)]
                let path = plain.as_str();
                serde_json::to_string(path).map_err(|err| Error::new("config", err))
            };
            SERVER_DEFAULT
                .replace("{default_db}", &data_file("default.db")?)
                .replace("{visibility_db}", &data_file("visibility.db")?)
        };
        ensure_file(&file, &root, &text)?;
        ensure_file(&default_path(&file), &root, &text)?;
        Ok(file)
    }

    pub(super) fn ui_config(&self) -> Result<PathBuf> {
        let root = self.file_root()?;
        let config = self.directory(&root, "config")?;
        let file = config.join("temporal-ui.yaml");
        if file.try_exists()? || file.is_symlink() {
            files::checked_private_file(&file, &root)?;
            return Ok(file);
        }
        ensure_file(&file, &root, UI_DEFAULT)?;
        ensure_file(&default_path(&file), &root, UI_DEFAULT)?;
        Ok(file)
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

    pub(super) fn service_log_path(&self, root: &Path, version: &str, stream: &str) -> PathBuf {
        root.join(format!(
            "{}-{version}-start-{stream}.log",
            D::MANIFEST.type_flag
        ))
    }

    pub(super) fn open_service_log(&self, version: &str, stream: &str) -> Result<fs::File> {
        let root = self.file_root()?;
        let path = self.service_log_path(&root, version, stream);
        ensure_file(&path, &root, "")?;
        files::append_log_handle(&path, &root)
    }

    fn log_path(&self, target: &str) -> Result<Option<PathBuf>> {
        let root = self.file_root()?;
        let stream = match target {
            "start-out" if D::DEV_SERVER => "out",
            "start-error" if D::DEV_SERVER => "error",
            "server-out" if !D::DEV_SERVER => "out",
            "server-error" if !D::DEV_SERVER => "error",
            "ui-out" if !D::DEV_SERVER => {
                return Ok(Some(root.join("temporal-ui-start-out.log")));
            }
            "ui-error" if !D::DEV_SERVER => {
                return Ok(Some(root.join("temporal-ui-start-error.log")));
            }
            _ => return Err(Error::new("argument", "Unknown Temporal log")),
        };
        Ok(self
            .selected_installation()?
            .map(|selected| self.service_log_path(&root, &selected.version, stream)))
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
        bind_revision(files::read_config(&file, &self.file_root()?)?, target)
    }

    fn config_path_for_reveal(&self, target: &str) -> Result<PathBuf> {
        // The single-file CLI opens the host dialog without a target. Resolve
        // the same default as configRead, keeping explicit target validation.
        if target.is_empty() {
            return self.read().map(|file| file.path);
        }
        self.read_target(target).map(|file| file.path)
    }

    fn default_text(&self) -> Result<Option<String>> {
        self.default_for_target(if D::DEV_SERVER { "config" } else { "server" })
    }

    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        let _files = lock(&self.files)?;
        let Some(file) = self.config_target(target)? else {
            return Ok(None);
        };
        let default = default_path(&file);
        if !default.is_symlink() && !default.try_exists()? {
            return Ok(None);
        }
        let root = self.file_root()?;
        files::checked_private_file(&default, &root)?;
        Ok(Some(files::read_config(&default, &root)?.text))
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
            files::save_private_config(&file, &self.file_root()?, text, digest)?,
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
        files::read_log(&path, &self.file_root()?, kind, cursor)
    }

    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        let path = self
            .log_path(kind)?
            .ok_or_else(|| Error::new("selection", "Select a Temporal log"))?;
        files::clear_log(&path, &self.file_root()?, kind)
    }

    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        let path = self
            .log_path(kind)?
            .ok_or_else(|| Error::new("selection", "Select a Temporal log"))?;
        files::clear_module_log(&path, &self.file_root()?, kind, Some(id))
    }
}

/// The log is shared by successive attempts. An early exit should only show
/// diagnostics appended by this child, even if the path has been rotated.
pub(super) struct StartupStderr(Option<(fs::File, u64)>);

impl StartupStderr {
    pub fn capture(file: &fs::File) -> Self {
        Self(
            file.metadata()
                .ok()
                .and_then(|m| Some((file.try_clone().ok()?, m.len()))),
        )
    }

    pub fn explain(&self, failure: Error) -> Error {
        use flyenv_platform::process::read_log_at;
        if failure.code == "start"
            && let Some((file, start)) = &self.0
            && let Ok(meta) = file.metadata()
        {
            let offset = (*start).max(meta.len().saturating_sub(2048));
            let mut bytes = [0u8; 2048];
            if let Ok(size) = read_log_at(file, &mut bytes, offset) {
                let text = String::from_utf8_lossy(&bytes[..size]);
                if !text.trim().is_empty() {
                    return Error::new("start", format!("{}\n{}", failure.message, text.trim()));
                }
            }
        }
        failure
    }
}

#[cfg(test)]
#[test]
fn startup_error_stays_with_the_original_file_and_attempt() -> Result<()> {
    let mut log = tempfile::NamedTempFile::new()?;
    log.write_all(b"previous launch\n")?;
    let attempt = StartupStderr::capture(log.as_file());
    log.write_all(b"this launch\n")?;
    let detached = log.into_file();
    let failure = attempt.explain(Error::new("start", "exited"));
    assert_eq!(failure.message, "exited\nthis launch");
    assert_eq!(
        attempt
            .explain(Error::new("superseded", "cancelled"))
            .message,
        "cancelled"
    );
    drop(detached);
    Ok(())
}
