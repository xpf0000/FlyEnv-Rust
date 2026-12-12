use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};

impl NginxModule {
    pub(crate) fn read_config(&self) -> Result<ConfigFile> {
        files::read_config(&self.config(), &self.root)
    }
    pub(crate) fn save_config(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _write = lock(&self.file_write)?;
        files::save_config(&self.config(), &self.root, text, revision)
    }
    pub(crate) fn log_path(&self, kind: &str) -> Result<PathBuf> {
        match kind {
            "access" | "error" => Ok(self.prefix().join("logs").join(format!("{kind}.log"))),
            _ => Err(Error::new("argument", "Expected access or error log")),
        }
    }

    pub(crate) fn clear_log(&self, kind: &str, expected_id: Option<&str>) -> Result<LogChunk> {
        let _write = lock(&self.file_write)?;
        files::clear_module_log(
            &self.log_path(kind)?,
            &self.prefix().join("logs"),
            kind,
            expected_id,
        )
    }
    pub(crate) fn logs(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        files::read_log(
            &self.log_path(kind)?,
            &self.prefix().join("logs"),
            kind,
            cursor,
        )
    }
}
