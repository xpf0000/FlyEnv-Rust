use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    io::Write,
    os::unix::fs::MetadataExt,
};

pub(super) fn initialize(root: &Path) -> Result<()> {
    let path = flyenv_core::user_config::server_config_path(root, "minio.conf")?;
    if path.parent() != Some(root) {
        return Ok(());
    }
    if path.try_exists()? || path.is_symlink() {
        files::checked_private_file(&path, root)?;
        return Ok(());
    }
    let mut random = [0u8; 32];
    getrandom::fill(&mut random)
        .map_err(|_| Error::new("random", "Unable to generate private MinIO credentials"))?;
    let user: String = random[..10].iter().map(|b| format!("{b:02x}")).collect();
    let password: String = random[10..].iter().map(|b| format!("{b:02x}")).collect();
    let mut file = tempfile::NamedTempFile::new_in(root)?;
    write!(
        file,
        "MINIO_ADDRESS=127.0.0.1:9000\nMINIO_CONSOLE_ADDRESS=127.0.0.1:9001\nMINIO_BROWSER=on\nMINIO_ROOT_USER={user}\nMINIO_ROOT_PASSWORD={password}\n"
    )?;
    file.persist_noclobber(path).map_err(|e| e.error)?;
    Ok(())
}

impl MinioModule {
    pub(super) fn file(&self, name: &str) -> Result<ConfigFile> {
        flyenv_core::user_config::read_server_config(&self.owner.path, name)
    }
    pub(super) fn document_target(&self, bin: &Path, v: &str) -> Result<(String, String)> {
        let identity = bin.metadata()?;
        let mut digest = DefaultHasher::new();
        (
            bin,
            identity.dev(),
            identity.ino(),
            identity.ctime(),
            identity.ctime_nsec(),
        )
            .hash(&mut digest);
        let id = digest.finish();
        Ok((format!("{v}:{id:x}:out"), format!("{v}:{id:x}:error")))
    }
    pub(super) fn log_name(&self, version: &str, which: &str) -> PathBuf {
        self.owner
            .path
            .join(format!("minio-{version}-start-{which}.log"))
    }
    fn log(&self, kind: &str) -> Result<PathBuf> {
        let prefs = self.get_preferences()?;
        let v = self.verified_version(Path::new(&prefs.selected))?;
        let target = self.document_target(Path::new(&prefs.selected), &v)?;
        let which = if kind == target.1 {
            "error"
        } else if kind == target.0 {
            "out"
        } else {
            return Err(Error::new("superseded", "The selected MinIO log changed"));
        };
        let path = self.log_name(&v, which);
        if path.is_symlink() || path.try_exists()? {
            files::checked_private_file(&path, &self.owner.path)?;
        }
        Ok(path)
    }
}
impl ConfigProvider for MinioModule {
    fn read(&self) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        let mut file = self.file("minio.conf")?;
        file.text = settings::masked(&file.text);
        Ok(file)
    }
    fn default_text(&self) -> Result<Option<String>> {
        Ok(None)
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        let old = self.file("minio.conf")?;
        if old.revision != revision {
            return Err(Error::new("conflict", "The MinIO configuration changed"));
        }
        let restored = settings::restored(&old.text, text)?;
        settings::Settings::parse(&restored)?;
        let mut file = flyenv_core::user_config::save_server_config(
            &self.owner.path,
            &old.path,
            &restored,
            revision,
        )?;
        file.text = settings::masked(&file.text);
        Ok(file)
    }
}
impl LogProvider for MinioModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        files::read_log(&self.log(kind)?, &self.owner.path, kind, cursor)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        files::clear_module_log(&self.log(kind)?, &self.owner.path, kind, Some(id))
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        files::clear_log(&self.log(kind)?, &self.owner.path, kind)
    }
}
