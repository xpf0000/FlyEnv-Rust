use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use std::io::Write;

pub(super) const LIVE: &str = "etcd.yaml";
pub(super) const DEFAULT: &str = "etcd.yaml.default";

pub(super) fn initialize(root: &Path) -> Result<()> {
    let live = root.join(LIVE);
    if live.try_exists()? || live.is_symlink() {
        files::checked_private_file(&live, root)?;
        return Ok(());
    }
    for name in [DEFAULT, LIVE] {
        let path = root.join(name);
        if path.try_exists()? || path.is_symlink() {
            files::checked_private_file(&path, root)?;
            continue;
        }
        let mut file = tempfile::NamedTempFile::new_in(root)?;
        file.write_all(settings::DEFAULT.as_bytes())?;
        file.persist_noclobber(path).map_err(|e| e.error)?;
    }
    Ok(())
}
impl EtcdModule {
    pub(super) fn raw(&self) -> Result<ConfigFile> {
        let path = files::checked_private_file(&self.owner.path.join(LIVE), &self.owner.path)?;
        files::read_config(&path, &self.owner.path)
    }
    pub(super) fn log_path(&self, version: &str, channel: &str) -> PathBuf {
        self.owner
            .path
            .join(format!("etcd-{version}-start-{channel}.log"))
    }
    pub(super) fn open_logs(&self, version: &str) -> Result<(fs::File, fs::File)> {
        let log = |channel| -> Result<fs::File> {
            let path = self.log_path(version, channel);
            if !path.try_exists()? {
                let file = tempfile::NamedTempFile::new_in(&self.owner.path)?;
                file.persist_noclobber(&path).map_err(|e| e.error)?;
            }
            files::append_log_handle(&path, &self.owner.path)
        };
        Ok((log("out")?, log("error")?))
    }
    fn bound_log(&self, kind: &str) -> Result<PathBuf> {
        let selected = self.get_preferences()?.selected;
        let version = self.verified_installation(Path::new(&selected))?.version;
        // Both the chosen version and binary are part of a delayed UI action.
        let channel = ["out", "error"]
            .into_iter()
            .find(|channel| kind == format!("{channel}:{version}:{selected}"))
            .ok_or_else(|| Error::new("superseded", "etcd log selection changed"))?;
        let path = self.log_path(&version, channel);
        if path.try_exists()? || path.is_symlink() {
            files::checked_private_file(&path, &self.owner.path)?;
        }
        Ok(path)
    }
}
impl ConfigProvider for EtcdModule {
    fn read(&self) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        self.raw()
    }
    fn default_text(&self) -> Result<Option<String>> {
        let _guard = lock(&self.files)?;
        let path = self.owner.path.join(DEFAULT);
        if !path.try_exists()? && !path.is_symlink() {
            return Ok(None);
        }
        files::checked_private_file(&path, &self.owner.path)?;
        Ok(Some(files::read_config(&path, &self.owner.path)?.text))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        settings::validate(text)?;
        files::save_private_config(
            &self.owner.path.join(LIVE),
            &self.owner.path,
            text,
            revision,
        )
    }
}
impl LogProvider for EtcdModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::read_log(&self.bound_log(kind)?, &self.owner.path, kind, cursor)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::clear_module_log(&self.bound_log(kind)?, &self.owner.path, kind, Some(id))
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::clear_log(&self.bound_log(kind)?, &self.owner.path, kind)
    }
}
