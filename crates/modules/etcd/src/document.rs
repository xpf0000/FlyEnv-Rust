use super::*;
use flyenv_core::{service_files as files, user_config};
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
pub(super) fn log_path(root: &Path, version: &str, channel: &str) -> PathBuf {
    root.join(format!("etcd-{version}-start-{channel}.log"))
}

impl EtcdModule {
    pub(super) fn file_root(&self) -> Result<PathBuf> {
        user_config::server_file_root(&self.owner.path, LIVE)
    }

    // The config page and a launch share one YAML file. Discovery, the
    // external file list and opening a log do not initialize it.
    pub(super) fn raw(&self) -> Result<ConfigFile> {
        let root = user_config::prepare_server_root(&self.owner.path, LIVE)?;
        initialize(&root)?;
        user_config::read_server_config(&self.owner.path, LIVE)
    }

    pub(super) fn open_logs(&self, version: &str) -> Result<(fs::File, fs::File)> {
        let root = self.file_root()?;
        let log = |channel| -> Result<fs::File> {
            let path = log_path(&root, version, channel);
            if !path.try_exists()? {
                let file = tempfile::NamedTempFile::new_in(&root)?;
                file.persist_noclobber(&path).map_err(|e| e.error)?;
            }
            files::append_log_handle(&path, &root)
        };
        Ok((log("out")?, log("error")?))
    }
    fn bound_log(&self, root: &Path, kind: &str) -> Result<PathBuf> {
        let selected = self.get_preferences()?.selected;
        let version = self.verified_installation(Path::new(&selected))?.version;
        // Both the chosen version and binary are part of a delayed UI action.
        let channel = ["out", "error"]
            .into_iter()
            .find(|channel| kind == format!("{channel}:{version}:{selected}"))
            .ok_or_else(|| Error::new("superseded", "etcd log selection changed"))?;
        let path = log_path(root, &version, channel);
        if path.try_exists()? || path.is_symlink() {
            files::checked_private_file(&path, root)?;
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
        let root = self.file_root()?;
        let path = root.join(DEFAULT);
        if !path.try_exists()? && !path.is_symlink() {
            return Ok(None);
        }
        files::checked_private_file(&path, &root)?;
        Ok(Some(files::read_config(&path, &root)?.text))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        // Keep unrecognized options and comments in the editor. The supervised
        // single-member policy is applied to the launch snapshot, never executed here.
        user_config::save_server_config(
            &self.owner.path,
            &self.file_root()?.join(LIVE),
            text,
            revision,
        )
    }
}
impl LogProvider for EtcdModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        let root = self.file_root()?;
        files::read_log(&self.bound_log(&root, kind)?, &root, kind, cursor)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        let root = self.file_root()?;
        files::clear_module_log(&self.bound_log(&root, kind)?, &root, kind, Some(id))
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        let root = self.file_root()?;
        files::clear_log(&self.bound_log(&root, kind)?, &root, kind)
    }
}
