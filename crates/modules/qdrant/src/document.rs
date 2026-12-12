use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use std::io::Write;

use sha2::{Digest, Sha256};
const TEMPLATE: &str = include_str!("template.yaml");

fn config_dir(bin: &Path) -> Result<PathBuf> {
    let dir = installation_dir(bin)?.join("config");
    if ["/etc", "/private/etc", "/opt/local"]
        .iter()
        .any(|root| dir.starts_with(root))
    {
        return Err(Error::new(
            "permission",
            "This Qdrant configuration is system managed",
        ));
    }
    if dir.is_symlink() || (dir.try_exists()? && (!dir.is_dir() || dir.canonicalize()? != dir)) {
        return Err(Error::new(
            "ownership",
            "Invalid Qdrant configuration directory",
        ));
    }
    Ok(dir)
}
pub(super) fn config(bin: &Path) -> Result<ConfigFile> {
    let dir = config_dir(bin)?;
    let file = files::checked_private_file(&dir.join("config.yaml"), &dir)?;
    files::read_config(&file, &dir)
}
// Original initConfig fills these two documents independently, only on launch.
pub(super) fn initialize(bin: &Path) -> Result<()> {
    let dir = config_dir(bin)?;
    if !dir.try_exists()? {
        fs::create_dir(&dir)?;
    }
    for name in ["config.default.yaml", "config.yaml"] {
        let file = dir.join(name);
        if file.try_exists()? || file.is_symlink() {
            files::checked_private_file(&file, &dir)?;
            continue;
        }
        let mut tmp = tempfile::NamedTempFile::new_in(&dir)?;
        tmp.write_all(TEMPLATE.as_bytes())?;
        tmp.persist_noclobber(file).map_err(|e| e.error)?;
    }
    Ok(())
}
impl QdrantModule {
    fn selected(&self, target: &str) -> Result<(PathBuf, String)> {
        let path = PathBuf::from(self.get_preferences()?.selected);
        if !target.is_empty() && path != Path::new(target) {
            return Err(Error::new("superseded", "The Qdrant selection changed"));
        }
        let install = self.verified_installation(&path)?;
        let id = serde_json::to_vec(&(&path, install.identity))
            .map_err(|e| Error::new("selection", e))?;
        Ok((path, format!("{:x}", Sha256::digest(id))))
    }
    pub(super) fn open_logs(&self, version: &str) -> Result<(fs::File, fs::File)> {
        let log = |channel| -> Result<fs::File> {
            let p = self
                .owner
                .path
                .join(format!("qdrant-{version}-start-{channel}.log"));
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
            return Err(Error::new("argument", "Unknown Qdrant log channel"));
        }
        let row = self.verified_installation(Path::new(&self.get_preferences()?.selected))?;
        Ok(self
            .owner
            .path
            .join(format!("qdrant-{}-start-{kind}.log", row.version)))
    }
}
impl ConfigProvider for QdrantModule {
    fn read(&self) -> Result<ConfigFile> {
        self.read_target("")
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let (bin, id) = self.selected(target)?;
        let mut doc = config(&bin)?;
        doc.revision = format!("{id}:{}", doc.revision);
        Ok(doc)
    }
    fn default_text(&self) -> Result<Option<String>> {
        self.default_for_target("")
    }
    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        let _guard = lock(&self.files)?;
        let (bin, _) = self.selected(target)?;
        let dir = config_dir(&bin)?;
        let file = dir.join("config.default.yaml");
        if !file.try_exists()? && !file.is_symlink() {
            return Ok(None);
        }
        files::checked_private_file(&file, &dir)?;
        Ok(Some(files::read_config(&file, &dir)?.text))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let (bin, id) = self.selected("")?;
        let (_, digest) = revision
            .split_once(':')
            .filter(|(key, _)| *key == id)
            .ok_or_else(|| Error::new("conflict", "The Qdrant configuration target changed"))?;
        let dir = config_dir(&bin)?;
        let mut doc = files::save_private_config(&dir.join("config.yaml"), &dir, text, digest)?;
        doc.revision = format!("{id}:{}", doc.revision);
        Ok(doc)
    }
}
impl LogProvider for QdrantModule {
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
