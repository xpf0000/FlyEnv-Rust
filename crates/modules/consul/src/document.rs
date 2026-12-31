use super::*;
use flyenv_core::{service_files as files, user_config};
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use std::io::Write;

#[cfg(unix)]
pub(super) const DEFAULT: &str = r#"{
  "server": true,
  "bootstrap_expect": 1,
  "client_addr": "127.0.0.1",
  "ui_config": {
    "enabled": true
  }
}"#;

#[cfg(windows)]
const DEFAULT: &str = r#"{
  "server": true,
  "bootstrap_expect": 1,
  "client_addr": "127.0.0.1",
  "ui_config": {
    "enabled": true
  },
  "raft_logstore": {
    "backend": "boltdb"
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
        #[cfg(unix)]
        self.prepare_permissions(major)?;
        let name = format!("consul-{major}.json");
        Ok(user_config::server_file_root(&self.owner.path, &name)?.join(name))
    }
    pub(super) fn raw(&self, major: &str) -> Result<ConfigFile> {
        #[cfg(unix)]
        self.prepare_permissions(major)?;
        let name = format!("consul-{major}.json");
        let root = user_config::prepare_server_root(&self.owner.path, &name)?;
        let live = root.join(&name);
        if !live.try_exists()? && !live.is_symlink() {
            for path in [live.with_extension("default"), live.clone()] {
                if path.try_exists()? || path.is_symlink() {
                    files::checked_private_file(&path, &root)?;
                    continue;
                }
                let mut file = tempfile::NamedTempFile::new_in(&root)?;
                file.write_all(DEFAULT.as_bytes())?;
                file.persist_noclobber(path).map_err(|e| e.error)?;
            }
        }
        let mut doc = user_config::read_server_config(&self.owner.path, &name)?;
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
            .config_path(&self.selected_major(expected)?)?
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
    pub(super) fn log_root(&self) -> Result<PathBuf> {
        let old = self.owner.path.join("consul.log");
        if old.is_symlink() || old.try_exists()? {
            return Ok(self.owner.path.clone());
        }
        let root = user_config::server_directory(&self.owner.path);
        #[cfg(unix)]
        if root.is_err()
            && let Ok(major) = self.selected_major(None)
        {
            self.prepare_permissions(&major)?;
            return user_config::server_directory(&self.owner.path);
        }
        root
    }

    pub(super) fn open_logs(&self, version: &str) -> Result<(fs::File, fs::File)> {
        let root = self.log_root()?;
        if !root.try_exists()? {
            fs::create_dir_all(&root)?;
            if self.log_root()? != root {
                return Err(Error::new("ownership", "Consul log directory changed"));
            }
        }
        let log = |channel| -> Result<fs::File> {
            let p = root.join(format!("consul-{version}-start-{channel}.log"));
            if !p.try_exists()? {
                let f = tempfile::NamedTempFile::new_in(&root)?;
                f.persist_noclobber(&p).map_err(|e| e.error)?;
            }
            files::append_log_handle(&p, &root)
        };
        Ok((log("out")?, log("error")?))
    }
    // Only the active log is writable. Timestamped rotations are historical.
    pub(super) fn current_log(&self, kind: &str) -> Result<PathBuf> {
        if kind != "consul" {
            return Err(Error::new("argument", "Unknown Consul log"));
        }
        let root = self.log_root()?;
        let current = root.join("consul.log");
        if current.is_symlink() || current.try_exists()? {
            files::checked_private_file(&current, &root)?;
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
        // Save the original document. Plan::prepare validates every field
        // before producing a supervisor-safe configuration for the agent.
        let mut doc = user_config::save_server_config(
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
        files::read_log(&self.current_log(kind)?, &self.log_root()?, kind, cursor)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::clear_module_log(&self.current_log(kind)?, &self.log_root()?, kind, Some(id))
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::clear_log(&self.current_log(kind)?, &self.log_root()?, kind)
    }
}
