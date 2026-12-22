use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use std::io::Write;

pub(super) fn initialize(root: &Path) -> Result<()> {
    let text = include_str!("mailpit.conf").trim_end().replace(
        "##LOG_FILE##",
        root.join("mailpit.log")
            .to_str()
            .filter(|p| !p.chars().any(char::is_control))
            .ok_or_else(|| Error::new("path", "Mailpit requires a UTF-8 log path"))?,
    ) + "\n";
    for name in ["mailpit.conf", "mailpit.conf.default"] {
        let to = root.join(name);
        if to.try_exists()? || to.is_symlink() {
            files::checked_private_file(&to, root)?;
            continue;
        }
        let mut tmp = tempfile::NamedTempFile::new_in(root)?;
        tmp.write_all(text.as_bytes())?;
        tmp.persist_noclobber(to).map_err(|e| e.error)?;
    }
    Ok(())
}
impl MailpitModule {
    fn file(&self, name: &str) -> Result<ConfigFile> {
        let path = self.owner.path.join(name);
        files::checked_private_file(&path, &self.owner.path)?;
        files::read_config(&path, &self.owner.path)
    }
    pub(super) fn settings(&self) -> Result<settings::Settings> {
        settings::Settings::parse(&self.owner.path, &self.file("mailpit.conf")?.text)
    }
    fn log(&self, kind: &str) -> Result<PathBuf> {
        if kind != "server" {
            return Err(Error::new("argument", "Expected server log"));
        }
        let path = if let Some(plan) = lock(&self.runtime)?.as_ref() {
            plan.settings.log.clone()
        } else {
            self.settings()?.log
        };
        // A configured engine destination does not grant arbitrary file
        // access through the log reader or its destructive clear operation.
        if !path.starts_with(self.owner.path.join("logs"))
            && !matches!(
                path.extension().and_then(|v| v.to_str()),
                Some("log" | "out")
            )
        {
            return Err(Error::new(
                "path",
                "Use a .log or .out file or the Mailpit logs directory for the log viewer",
            ));
        }
        if path.try_exists()? || path.is_symlink() {
            files::checked_private_file(&path, path.parent().unwrap_or(&self.owner.path))?;
        }
        Ok(path)
    }
}
impl ConfigProvider for MailpitModule {
    fn read(&self) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        self.file("mailpit.conf")
    }
    fn default_text(&self) -> Result<Option<String>> {
        let _guard = lock(&self.files)?;
        Ok(Some(self.file("mailpit.conf.default")?.text))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        if self.file("mailpit.conf")?.revision != revision {
            return Err(Error::new(
                "conflict",
                "Configuration changed; reload the document",
            ));
        }
        settings::Settings::parse(&self.owner.path, text)?;
        files::save_private_config(
            &self.owner.path.join("mailpit.conf"),
            &self.owner.path,
            text,
            revision,
        )
    }
}
impl LogProvider for MailpitModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        let path = self.log(kind)?;
        files::read_log(
            &path,
            path.parent().unwrap_or(&self.owner.path),
            kind,
            cursor,
        )
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        let path = self.log(kind)?;
        files::clear_module_log(
            &path,
            path.parent().unwrap_or(&self.owner.path),
            kind,
            Some(id),
        )
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::clear_log(&self.log(kind)?, &self.owner.path, kind)
    }
}
