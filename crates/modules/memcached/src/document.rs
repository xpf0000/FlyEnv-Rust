use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use flyenv_platform::version_cache::Fingerprint;
use flyenv_shared::Error;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{fs, io::Write, os::unix::fs::MetadataExt};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Target {
    pub version: String,
    pub kind: String,
    pub stdout_kind: String,
    pub stderr_kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub running_port: Option<u16>,
}
pub(super) struct Documents {
    pub target: Target,
    pub config: PathBuf,
    pub stdout: PathBuf,
    pub stderr: PathBuf,
}
impl MemcachedModule {
    pub(super) fn documents(&self, bin: &Path) -> Result<Documents> {
        let root = &self.owner.path;
        if root.canonicalize()? != *root {
            return Err(Error::new("ownership", "Memcached root changed"));
        }
        let verified = lock(&self.verified)?;
        let install = verified
            .get(bin)
            .ok_or_else(|| Error::new("selection", "Choose a verified Memcached installation"))?;
        if bin.canonicalize().ok().as_deref() != Some(bin)
            || Fingerprint::read(bin).ok().as_ref() != Some(&install.identity)
        {
            return Err(Error::new(
                "selection",
                "Memcached changed; refresh installations",
            ));
        }
        let meta = bin.metadata()?;
        let mut digest = Sha256::new();
        digest.update(bin.as_os_str().as_encoded_bytes());
        digest.update([0]);
        let path_digest = format!("{:x}", digest.clone().finalize());
        digest.update(install.version.as_bytes());
        digest.update(meta.dev().to_le_bytes());
        digest.update(meta.ino().to_le_bytes());
        digest.update(meta.ctime().to_le_bytes());
        digest.update(meta.ctime_nsec().to_le_bytes());
        let kind = format!("memcached:{:x}", digest.finalize());
        let version = install.version.clone();
        Ok(Documents {
            config: root.join(format!("options-{path_digest}.conf")),
            stdout: root.join(format!("memcached-{version}-start-out.log")),
            stderr: root.join(format!("memcached-{version}-start-error.log")),
            target: Target {
                version,
                stdout_kind: format!("{kind}:out"),
                stderr_kind: format!("{kind}:error"),
                kind,
                port: None,
                running_port: None,
            },
        })
    }
    pub(super) fn document_target(&self, bin: &Path) -> Result<Target> {
        let doc = self.documents(bin)?;
        let mut target = doc.target;
        let text = if doc.config.try_exists()? || doc.config.is_symlink() {
            files::checked_private_file(&doc.config, &self.owner.path)?;
            files::read_config(&doc.config, &self.owner.path)?.text
        } else {
            options::DEFAULT.into()
        };
        target.port = options::parse(&text).ok().map(|s| s.port);
        let state = self.status()?;
        if state.bin.as_deref() == Some(bin) {
            target.running_port = *lock(&self.active_port)?;
        }
        Ok(target)
    }
    fn bound(&self, target: Option<&str>) -> Result<Documents> {
        let doc = self.documents(Path::new(&self.get_preferences()?.selected))?;
        if target.is_some_and(|key| key != doc.target.kind) {
            return Err(Error::new("superseded", "Memcached selection changed"));
        }
        Ok(doc)
    }
    pub(super) fn config_file(&self, doc: &Documents) -> Result<ConfigFile> {
        if !doc.config.try_exists()? && !doc.config.is_symlink() {
            let mut file = tempfile::NamedTempFile::new_in(&self.owner.path)?;
            file.write_all(options::DEFAULT.as_bytes())?;
            file.persist_noclobber(&doc.config).map_err(|e| e.error)?;
        }
        files::checked_private_file(&doc.config, &self.owner.path)?;
        files::read_config(&doc.config, &self.owner.path)
    }
    fn read_bound(&self, target: Option<&str>) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let doc = self.bound(target)?;
        let mut cfg = self.config_file(&doc)?;
        cfg.revision = format!("{}:{}", doc.target.kind, cfg.revision);
        Ok(cfg)
    }
    fn log_path(&self, kind: &str) -> Result<PathBuf> {
        let doc = self.bound(None)?;
        if kind == doc.target.stdout_kind {
            Ok(doc.stdout)
        } else if kind == doc.target.stderr_kind {
            Ok(doc.stderr)
        } else {
            Err(Error::new("superseded", "Memcached log target changed"))
        }
    }
    pub(super) fn log_file(&self, path: &Path) -> Result<fs::File> {
        use std::os::unix::fs::OpenOptionsExt;
        let file = fs::File::options()
            .create(true)
            .append(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(path)?;
        files::checked_private_file(path, &self.owner.path)?;
        let current = path.metadata()?;
        let opened = file.metadata()?;
        if !opened.is_file()
            || opened.nlink() != 1
            || opened.ino() != current.ino()
            || opened.dev() != current.dev()
        {
            return Err(Error::new("ownership", "Memcached log file changed"));
        }
        Ok(file)
    }
}
impl ConfigProvider for MemcachedModule {
    fn read(&self) -> Result<ConfigFile> {
        self.read_bound(None)
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        self.read_bound(Some(target))
    }
    fn default_text(&self) -> Result<Option<String>> {
        self.default_for_target("")
    }
    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        let _guard = lock(&self.files)?;
        self.bound((!target.is_empty()).then_some(target))?;
        Ok(Some(options::DEFAULT.into()))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let doc = self.bound(None)?;
        let digest = revision
            .strip_prefix(&format!("{}:", doc.target.kind))
            .ok_or_else(|| Error::new("conflict", "Memcached target changed"))?;
        options::parse(text)?;
        let mut cfg = files::save_private_config(&doc.config, &self.owner.path, text, digest)?;
        cfg.revision = format!("{}:{}", doc.target.kind, cfg.revision);
        Ok(cfg)
    }
}
impl LogProvider for MemcachedModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::read_log(&self.log_path(kind)?, &self.owner.path, kind, cursor)
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::clear_log(&self.log_path(kind)?, &self.owner.path, kind)
    }
}
