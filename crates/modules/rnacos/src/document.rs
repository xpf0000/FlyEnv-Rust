use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use std::io::Write;

fn template(target: &str) -> Result<&'static str> {
    match target {
        "zh" => Ok(include_str!("rnacos.zh.env")),
        "en" | "" => Ok(include_str!("rnacos.env")),
        _ => Err(Error::new("argument", "Unknown R-Nacos template language")),
    }
}
impl RnacosModule {
    pub(super) fn config_path(&self) -> PathBuf {
        self.owner.path.join("rnacos.env")
    }
    pub(super) fn startup_text(&self) -> Result<String> {
        let p = self.config_path();
        if p.is_symlink() || p.try_exists()? {
            files::checked_private_file(&p, &self.owner.path)?;
            Ok(files::read_config(&p, &self.owner.path)?.text)
        } else {
            Ok(String::new())
        }
    }
    pub(super) fn open_logs(&self, version: &str) -> Result<(fs::File, fs::File)> {
        let log = |channel| -> Result<fs::File> {
            let p = self
                .owner
                .path
                .join(format!("rnacos-{version}-start-{channel}.log"));
            if !p.try_exists()? {
                let f = tempfile::NamedTempFile::new_in(&self.owner.path)?;
                f.persist_noclobber(&p).map_err(|e| e.error)?;
            }
            files::append_log_handle(&p, &self.owner.path)
        };
        Ok((log("out")?, log("error")?))
    }
    fn current_log(&self, kind: &str) -> Result<PathBuf> {
        if !matches!(kind, "out" | "error") {
            return Err(Error::new("argument", "Unknown R-Nacos log channel"));
        }
        let row = self.verified_installation(Path::new(&self.get_preferences()?.selected))?;
        Ok(self
            .owner
            .path
            .join(format!("rnacos-{}-start-{kind}.log", row.version)))
    }
}
impl ConfigProvider for RnacosModule {
    fn read(&self) -> Result<ConfigFile> {
        self.read_target("en")
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let initial = template(target)?;
        let p = self.config_path();
        if !p.is_symlink() && !p.try_exists()? {
            let text = initial.replace(
                "# RNACOS_DATA_DIR=",
                &format!(
                    "# RNACOS_DATA_DIR={}",
                    self.owner.path.join("data").display()
                ),
            );
            let mut tmp = tempfile::NamedTempFile::new_in(&self.owner.path)?;
            tmp.write_all(text.as_bytes())?;
            tmp.persist_noclobber(&p).map_err(|e| e.error)?;
        }
        files::checked_private_file(&p, &self.owner.path)?;
        files::read_config(&p, &self.owner.path)
    }
    fn default_text(&self) -> Result<Option<String>> {
        self.default_for_target("en")
    }
    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        Ok(Some(template(target)?.to_owned()))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        files::save_private_config(&self.config_path(), &self.owner.path, text, revision)
    }
}
impl LogProvider for RnacosModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::read_log(&self.current_log(kind)?, &self.owner.path, kind, cursor)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::clear_module_log(&self.current_log(kind)?, &self.owner.path, kind, Some(id))
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::clear_log(&self.current_log(kind)?, &self.owner.path, kind)
    }
}
