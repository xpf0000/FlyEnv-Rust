use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use std::io::Write;

const DEFAULT: &str = r#"{
  "server": true,
  "bootstrap_expect": 1,
  "client_addr": "127.0.0.1",
  "ui_config": {
    "enabled": true
  }
}"#;

impl ConsulModule {
    fn selected_major(&self, expected: Option<&str>) -> Result<String> {
        let bin = self.get_preferences()?.selected;
        let install = self.verified_installation(Path::new(&bin))?;
        if expected.is_some_and(|v| v != install.major()) {
            return Err(Error::new(
                "superseded",
                "The selected Consul major version changed",
            ));
        }
        Ok(install.major().to_owned())
    }
    pub(super) fn config_path(&self, major: &str) -> Result<PathBuf> {
        flyenv_core::user_config::server_config_path(
            &self.owner.path,
            &format!("consul-{major}.json"),
        )
    }
    pub(super) fn raw(&self, major: &str) -> Result<ConfigFile> {
        let live = self.config_path(major)?;
        if live.parent() == Some(&self.owner.path) && !live.try_exists()? && !live.is_symlink() {
            for path in [live.with_extension("default"), live.clone()] {
                if path.try_exists()? || path.is_symlink() {
                    files::checked_private_file(&path, &self.owner.path)?;
                    continue;
                }
                let mut file = tempfile::NamedTempFile::new_in(&self.owner.path)?;
                file.write_all(DEFAULT.as_bytes())?;
                file.persist_noclobber(path).map_err(|e| e.error)?;
            }
        }
        let mut doc = flyenv_core::user_config::read_server_config(
            &self.owner.path,
            &format!("consul-{major}.json"),
        )?;
        doc.revision = format!("{major}:{}", doc.revision);
        Ok(doc)
    }
    fn read_major(&self, expected: Option<&str>) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        self.raw(&self.selected_major(expected)?)
    }
    fn default_major(&self, expected: Option<&str>) -> Result<Option<String>> {
        let _guard = lock(&self.files)?;
        let path = self
            .raw(&self.selected_major(expected)?)?
            .path
            .with_extension("default");
        if !path.try_exists()? && !path.is_symlink() {
            return Ok(None);
        }
        let base = path
            .parent()
            .ok_or_else(|| Error::new("ownership", "Missing configuration directory"))?;
        files::checked_private_file(&path, base)?;
        Ok(Some(files::read_config(&path, base)?.text))
    }
    pub(super) fn console_url(&self, bin: &Path) -> Result<String> {
        let _guard = lock(&self.files)?;
        let install = self.verified_installation(bin)?;
        let path = self.config_path(install.major())?;
        let base = path
            .parent()
            .ok_or_else(|| Error::new("ownership", "Missing configuration directory"))?;
        let port = files::checked_private_file(&path, base)
            .and_then(|p| files::read_config(&p, base))
            .ok()
            .and_then(|doc| serde_json::from_str::<serde_json::Value>(&doc.text).ok())
            .and_then(|v| settings::port_number(&v["ports"]["http"]))
            .unwrap_or(8500);
        Ok(format!("http://127.0.0.1:{port}/ui/"))
    }
    pub(super) fn open_logs(&self, version: &str) -> Result<(fs::File, fs::File)> {
        let log = |channel| -> Result<fs::File> {
            let p = self
                .owner
                .path
                .join(format!("consul-{version}-start-{channel}.log"));
            if !p.try_exists()? {
                let f = tempfile::NamedTempFile::new_in(&self.owner.path)?;
                f.persist_noclobber(&p).map_err(|e| e.error)?;
            }
            files::append_log_handle(&p, &self.owner.path)
        };
        Ok((log("out")?, log("error")?))
    }
    // Only the active log is writable. Timestamped rotations are historical.
    pub(super) fn current_log(&self, kind: &str) -> Result<PathBuf> {
        if kind != "consul" {
            return Err(Error::new("argument", "Unknown Consul log"));
        }
        let root = &self.owner.path;
        let current = root.join("consul.log");
        if current.is_symlink() || current.try_exists()? {
            files::checked_private_file(&current, root)?;
        }
        Ok(current)
    }
}
impl ConfigProvider for ConsulModule {
    fn read(&self) -> Result<ConfigFile> {
        self.read_major(None)
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        self.read_major(Some(target))
    }
    fn default_text(&self) -> Result<Option<String>> {
        self.default_major(None)
    }
    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        self.default_major(Some(target))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let major = self.selected_major(None)?;
        let (target, digest) = revision
            .split_once(':')
            .filter(|(t, _)| *t == major)
            .ok_or_else(|| Error::new("conflict", "The Consul configuration target changed"))?;
        settings::validated(text)?;
        let mut doc = flyenv_core::user_config::save_server_config(
            &self.owner.path,
            &self.config_path(&major)?,
            text,
            digest,
        )?;
        doc.revision = format!("{target}:{}", doc.revision);
        Ok(doc)
    }
}
impl LogProvider for ConsulModule {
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
