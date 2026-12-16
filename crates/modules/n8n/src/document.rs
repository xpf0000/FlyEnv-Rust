use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use std::{fs, io::Write};

pub(super) const MAIN: &str = "n8n.env";
pub(super) const DEFAULT: &str = "n8n.env.default";

impl N8n {
    // Callers own files until the last dependent read or conditional save.
    pub(super) fn document(&self) -> Result<ConfigFile> {
        let root = &self.owner.path;
        if !root.join(MAIN).try_exists()? {
            for name in [DEFAULT, MAIN] {
                let path = root.join(name);
                if path.try_exists()? || path.is_symlink() {
                    files::checked_private_file(&path, root)?;
                    continue;
                }
                let mut file = tempfile::NamedTempFile::new_in(root)?;
                file.write_all(env::TEMPLATE.as_bytes())?;
                file.persist_noclobber(path).map_err(|e| e.error)?;
            }
        }
        self.read_file(MAIN)
    }
    fn read_file(&self, name: &str) -> Result<ConfigFile> {
        let path = self.owner.path.join(name);
        files::checked_private_file(&path, &self.owner.path)?;
        files::read_config(&path, &self.owner.path)
    }
    pub(super) fn write_document(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        env::settings(text)?;
        let file = self.document()?;
        if file.revision != revision {
            return Err(conflict());
        }
        files::save_private_config(&file.path, &self.owner.path, text, revision)
    }
    pub(super) fn log_path(&self, kind: &str) -> Result<PathBuf> {
        let (stream, version) = kind.split_once(':').ok_or_else(invalid)?;
        if !matches!(stream, "start-out" | "start-error")
            || version.is_empty()
            || !version.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        {
            return Err(invalid());
        }
        let path = self.owner.path.join(format!("n8n-{version}-{stream}.log"));
        if path.try_exists()? || path.is_symlink() {
            files::checked_private_file(&path, &self.owner.path)?;
        }
        Ok(path)
    }
    pub(super) fn output(&self, kind: &str) -> Result<fs::File> {
        let path = self.log_path(kind)?;
        if !path.try_exists()? {
            tempfile::NamedTempFile::new_in(&self.owner.path)?
                .persist_noclobber(&path)
                .map_err(|e| e.error)?;
        }
        files::append_log_handle(&path, &self.owner.path)
    }
}
impl ConfigProvider for N8n {
    fn read(&self) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        self.document()
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        if target != MAIN && !target.is_empty() {
            return Err(invalid());
        }
        self.read()
    }
    fn default_text(&self) -> Result<Option<String>> {
        let _files = lock(&self.files)?;
        self.document()?;
        if !self.owner.path.join(DEFAULT).try_exists()? {
            return Ok(None);
        }
        Ok(Some(self.read_file(DEFAULT)?.text))
    }
    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        if target != MAIN && !target.is_empty() {
            return Err(invalid());
        }
        self.default_text()
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        self.write_document(text, revision)
    }
}
impl LogProvider for N8n {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        files::read_log(&self.log_path(kind)?, &self.owner.path, kind, cursor)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        files::clear_module_log(&self.log_path(kind)?, &self.owner.path, kind, Some(id))
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        files::clear_log(&self.log_path(kind)?, &self.owner.path, kind)
    }
}
