use super::*;
use flyenv_core::{service_files as files, user_config};
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use std::io::Write;

fn template(target: &str) -> Result<&'static str> {
    match target {
        "zh" => Ok(include_str!("rnacos.zh.env")),
        "en" | "" => Ok(include_str!("rnacos.env")),
        _ => Err(Error::new("argument", "Unknown R-Nacos template language")),
    }
}
pub(super) const LIVE: &str = "rnacos.env";
impl RnacosModule {
    pub(super) fn file_root(&self) -> Result<PathBuf> {
        user_config::server_file_root(&self.owner.path, LIVE)
    }

    pub(super) fn prepare_root(&self) -> Result<PathBuf> {
        user_config::prepare_server_root(&self.owner.path, LIVE)
    }

    pub(super) fn startup_text(&self) -> Result<String> {
        let p = self.file_root()?.join(LIVE);
        if p.is_symlink() || p.try_exists()? {
            Ok(user_config::read_server_config(&self.owner.path, LIVE)?.text)
        } else {
            Ok(String::new())
        }
    }
    pub(super) fn open_logs(&self, version: &str) -> Result<(fs::File, fs::File)> {
        let root = self.prepare_root()?;
        let log = |channel| -> Result<fs::File> {
            let p = root.join(format!("rnacos-{version}-start-{channel}.log"));
            if !p.try_exists()? {
                let f = tempfile::NamedTempFile::new_in(&root)?;
                f.persist_noclobber(&p).map_err(|e| e.error)?;
            }
            files::append_log_handle(&p, &root)
        };
        Ok((log("out")?, log("error")?))
    }
    fn current_log(&self, root: &Path, kind: &str) -> Result<PathBuf> {
        if !matches!(kind, "out" | "error") {
            return Err(Error::new("argument", "Unknown R-Nacos log channel"));
        }
        let row = self.verified_installation(Path::new(&self.get_preferences()?.selected))?;
        Ok(root.join(format!("rnacos-{}-start-{kind}.log", row.version)))
    }
}
impl ConfigProvider for RnacosModule {
    fn read(&self) -> Result<ConfigFile> {
        self.read_target("en")
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let initial = template(target)?;
        let root = self.prepare_root()?;
        let p = root.join(LIVE);
        if !p.is_symlink() && !p.try_exists()? {
            let text = initial.replace(
                "# RNACOS_DATA_DIR=",
                &format!("# RNACOS_DATA_DIR={}", root.join("data").display()),
            );
            let mut tmp = tempfile::NamedTempFile::new_in(&root)?;
            tmp.write_all(text.as_bytes())?;
            tmp.persist_noclobber(&p).map_err(|e| e.error)?;
        }
        user_config::read_server_config(&self.owner.path, LIVE)
    }
    fn default_text(&self) -> Result<Option<String>> {
        self.default_for_target("en")
    }
    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        Ok(Some(template(target)?.to_owned()))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        user_config::save_server_config(
            &self.owner.path,
            &self.file_root()?.join(LIVE),
            text,
            revision,
        )
    }
}
impl LogProvider for RnacosModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        let root = self.file_root()?;
        files::read_log(&self.current_log(&root, kind)?, &root, kind, cursor)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        let root = self.file_root()?;
        files::clear_module_log(&self.current_log(&root, kind)?, &root, kind, Some(id))
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        let root = self.file_root()?;
        files::clear_log(&self.current_log(&root, kind)?, &root, kind)
    }
}
