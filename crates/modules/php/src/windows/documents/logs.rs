use super::{
    Documents, Error, FileRole, Installation, LogProvider, Path, PathBuf, PhpModule, Result, Write,
    conflict, files, lock,
};
use flyenv_core::files::windows as documents;
pub(super) use flyenv_core::files::windows::protected_log;
use flyenv_module_api::files::{LogChunk, LogCursor};

fn empty(path: PathBuf) -> LogChunk {
    LogChunk {
        path,
        exists: false,
        reset: true,
        text: String::new(),
        cursor: None,
    }
}

impl PhpModule {
    pub(super) fn log_path(
        &self,
        state: &Documents,
        kind: &str,
    ) -> Result<(Installation, PathBuf)> {
        if let Some((row_key, stamp)) = kind.rsplit_once('@') {
            let row = self.resolve(row_key, "error")?;
            return state
                .logs
                .get(row_key)
                .filter(|(id, _)| id == stamp)
                .map(|(_, path)| (row, path.clone()))
                .ok_or_else(conflict);
        }
        // Legacy callers did not select the log at drawer open. Resolve
        // their path read-only; a poll must never generate configuration.
        let row = self.resolve(kind, "error")?;
        let path = self.error_path(&row)?;
        Ok((row, path))
    }
    pub(super) fn error_path(&self, row: &Installation) -> Result<PathBuf> {
        // getErrorLogPathFromIni reads the ini without elevation. It is
        // never an authority to open an arbitrary file from a directive.
        let text = self.ini_text(row)?;
        let Some(raw) = crate::ini::directive(&text, "error_log").filter(|s| !s.is_empty()) else {
            return Ok(PathBuf::new());
        };
        let logs = row.install_dir.join("var/log");
        let path = Path::new(raw);
        let file = if path.is_absolute() {
            path.to_path_buf()
        } else {
            row.install_dir.join("var").join(path)
        };
        #[cfg(windows)]
        let file = if path.is_absolute()
            && path
                .parent()
                .and_then(|dir| dir.canonicalize().ok())
                .as_deref()
                == Some(&logs)
            && let Some(name) = path.file_name()
        {
            logs.join(name)
        } else {
            file
        };
        if file.parent() != Some(&logs)
            || file
                .extension()
                .is_none_or(|s| !s.eq_ignore_ascii_case("log"))
        {
            return Err(Error::new(
                "outsideRoot",
                "PHP error_log must refer to this installation's private var/log directory",
            ));
        }
        Ok(file)
    }
}

impl LogProvider for PhpModule {
    fn log_path_for_reveal(&self, kind: &str) -> Result<PathBuf> {
        if !kind.starts_with("php:") {
            return self.projects.workspace.log_path_for_reveal(kind);
        }
        let guard = lock(&self.files)?;
        let (_, path) = self.log_path(&guard, kind)?;
        let parent = path
            .parent()
            .ok_or_else(|| Error::new("missing", "Log file does not exist"))?;
        files::checked_private_file(&path, parent)
    }

    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        if !kind.starts_with("php:") {
            return self.projects.workspace.read_log(kind, cursor);
        }
        let guard = lock(&self.files)?;
        let (row, path) = self.log_path(&guard, kind)?;
        if path.as_os_str().is_empty() {
            return Ok(empty(path));
        }
        let parent = path.parent().ok_or_else(conflict)?;
        match self.ordinary(&path, || documents::log(&path, parent, kind, cursor)) {
            Ok(chunk) => Ok(chunk),
            Err(error) => self
                .fallback(
                    &row,
                    &path,
                    FileRole::ErrorLog,
                    None,
                    error,
                    super::Next::Log(kind, cursor),
                )
                .map(|file| protected_log(file, path, kind, cursor)),
        }
    }

    fn clear(&self, kind: &str) -> Result<LogChunk> {
        if !kind.starts_with("php:") {
            return self.projects.workspace.clear(kind);
        }
        Err(conflict())
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        if !kind.starts_with("php:") {
            return self.projects.workspace.clear_confirmed(kind, id);
        }
        let guard = lock(&self.files)?;
        let (row, path) = self.log_path(&guard, kind)?;
        let parent = path.parent().ok_or_else(conflict)?;
        let clear = || documents::clear(&path, parent, kind, Some(id));
        let denied = match self.ordinary(&path, clear) {
            Err(e) if e.code == "permission" => e,
            result => return result,
        };
        let (identity, digest) = documents::clear_evidence(&path, parent, id)?;
        let saved = self.fallback(
            &row,
            &path,
            FileRole::ErrorLog,
            Some(Write {
                id: &identity,
                digest: &digest,
                bytes: &[],
            }),
            denied,
            super::Next::Log(kind, None),
        )?;
        Ok(protected_log(saved, path, kind, None))
    }
}
