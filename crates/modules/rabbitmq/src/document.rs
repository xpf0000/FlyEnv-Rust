use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use sha2::{Digest, Sha256};
use std::io::Write;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Target {
    pub kind: String,
    pub broker_kind: String,
    pub out_kind: String,
    pub error_kind: String,
}
pub(super) struct Documents {
    pub config: PathBuf,
    defaults: PathBuf,
    pub data: PathBuf,
    pub log_dir: PathBuf,
    pub plugins: PathBuf,
    pub out: PathBuf,
    pub err: PathBuf,
    pub target: Target,
}
pub(super) fn initialize_file(path: &Path, root: &Path, text: &str) -> Result<()> {
    if path.try_exists()? || path.is_symlink() {
        files::checked_private_file(path, root)?;
        return Ok(());
    }
    let mut file = tempfile::NamedTempFile::new_in(
        path.parent()
            .ok_or_else(|| Error::new("path", "Invalid managed path"))?,
    )?;
    file.write_all(text.as_bytes())?;
    file.persist_noclobber(path).map_err(|e| e.error)?;
    Ok(())
}
impl RabbitMQModule {
    pub(super) fn documents(&self, install: &discovery::Install) -> Result<Documents> {
        let root = &self.owner.path;
        let major = install.version.split('.').next().unwrap_or_default();
        let base = root.join(format!("rabbitmq-{major}"));
        let config = base.with_extension("conf");
        let defaults = root.join(format!("rabbitmq-{major}-default.conf"));
        let data = self
            .owner
            .create_subdirectory(Path::new(&format!("mnesia-{major}")))?;
        let log_dir = self
            .owner
            .create_subdirectory(Path::new(&format!("log-{major}")))?;
        let plugins = root.join(format!("enabled_plugins-{major}"));
        let version = &install.version;
        let out = root.join(format!("rabbitmq-{version}-start-out.log"));
        let err = root.join(format!("rabbitmq-{version}-start-error.log"));
        let default = format!(
            "NODE_IP_ADDRESS=127.0.0.1\nNODENAME=rabbit@localhost\nRABBITMQ_LOG_BASE=\"{}\"\nMNESIA_BASE=\"{}\"\nRABBITMQ_ENABLED_PLUGINS_FILE=\"{}\"\nPLUGINS_DIR=\"{}\"\nNODE_PORT=5672\nMANAGEMENT_PORT=15672\nDIST_PORT=25672\nERL_EPMD_PORT=14369\n",
            log_dir.display(),
            data.display(),
            plugins.display(),
            install.plugins.display()
        );
        initialize_file(&config, root, &default)?;
        initialize_file(&defaults, root, &default)?;
        initialize_file(&plugins, root, "[rabbitmq_management].\n")?;
        let mut digest = Sha256::new();
        digest.update(install.bin.as_os_str().as_encoded_bytes());
        digest.update(
            serde_json::to_vec(&Fingerprint::read(&install.bin)?).map_err(std::io::Error::other)?,
        );
        digest.update(version);
        let kind = format!("rabbitmq:{:x}", digest.finalize());
        // A confirmation from before a nodename edit must not follow the new log.
        let doc = files::read_config(&config, root)?;
        let broker_kind = format!("{kind}:broker:{}", doc.revision);
        Ok(Documents {
            config,
            defaults,
            data,
            log_dir,
            plugins,
            out,
            err,
            target: Target {
                broker_kind,
                out_kind: format!("{kind}:out"),
                error_kind: format!("{kind}:error"),
                kind,
            },
        })
    }
    fn bound(&self) -> Result<(discovery::Install, Documents)> {
        let install = self.installation(Path::new(&self.get_preferences()?.selected))?;
        let doc = self.documents(&install)?;
        Ok((install, doc))
    }
    fn read_bound(&self, kind: Option<&str>, default: bool) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let (_, doc) = self.bound()?;
        if kind.is_some_and(|k| k != doc.target.kind) {
            return Err(Error::new("superseded", "RabbitMQ selection changed"));
        }
        let mut file = files::read_config(
            if default { &doc.defaults } else { &doc.config },
            &self.owner.path,
        )?;
        file.revision = format!("{}:{}", doc.target.kind, file.revision);
        Ok(file)
    }
    fn log_path(&self, kind: &str) -> Result<PathBuf> {
        let (install, d) = self.bound()?;
        let path = if kind == d.target.broker_kind {
            let settings = settings::Settings::parse(
                &files::read_config(&d.config, &self.owner.path)?.text,
                &d,
                &install,
            )?;
            d.log_dir.join(format!("{}.log", settings.name))
        } else if kind == d.target.out_kind {
            d.out
        } else if kind == d.target.error_kind {
            d.err
        } else {
            return Err(Error::new("superseded", "RabbitMQ log selection changed"));
        };
        if path.try_exists()? || path.is_symlink() {
            files::checked_private_file(&path, &self.owner.path)?;
        }
        Ok(path)
    }
}
impl ConfigProvider for RabbitMQModule {
    fn read(&self) -> Result<ConfigFile> {
        self.read_bound(None, false)
    }
    fn read_target(&self, k: &str) -> Result<ConfigFile> {
        self.read_bound(Some(k), false)
    }
    fn default_text(&self) -> Result<Option<String>> {
        Ok(Some(self.read_bound(None, true)?.text))
    }
    fn default_for_target(&self, k: &str) -> Result<Option<String>> {
        Ok(Some(self.read_bound(Some(k), true)?.text))
    }
    fn save(&self, text: &str, rev: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let (install, d) = self.bound()?;
        let rev = rev
            .strip_prefix(&format!("{}:", d.target.kind))
            .ok_or_else(|| Error::new("conflict", "RabbitMQ selection changed"))?;
        settings::Settings::parse(text, &d, &install)?;
        let mut file = files::save_private_config(&d.config, &self.owner.path, text, rev)?;
        file.revision = format!("{}:{}", d.target.kind, file.revision);
        Ok(file)
    }
}
impl LogProvider for RabbitMQModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::read_log(&self.log_path(kind)?, &self.owner.path, kind, cursor)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::clear_module_log(&self.log_path(kind)?, &self.owner.path, kind, Some(id))
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::clear_log(&self.log_path(kind)?, &self.owner.path, kind)
    }
}
