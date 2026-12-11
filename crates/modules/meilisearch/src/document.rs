use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    io::Write,
    os::unix::fs::MetadataExt,
};
use toml_edit::value;

pub(super) fn initialize(root: &Path) -> Result<()> {
    for name in ["meilisearch.toml", "meilisearch.default.toml"] {
        let path = root.join(name);
        if path.try_exists()? || path.is_symlink() {
            files::checked_private_file(&path, root)?;
        } else {
            let mut tmp = tempfile::NamedTempFile::new_in(root)?;
            tmp.write_all(settings::DEFAULT.as_bytes())?;
            tmp.persist_noclobber(path).map_err(|e| e.error)?;
        }
    }
    Ok(())
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Target {
    pub stdout_kind: String,
    pub stderr_kind: String,
    pub directory: PathBuf,
}
impl MeilisearchModule {
    pub(super) fn file(&self, name: &str) -> Result<ConfigFile> {
        let path = self.owner.path.join(name);
        files::checked_private_file(&path, &self.owner.path)?;
        files::read_config(&path, &self.owner.path)
    }
    pub(super) fn working_dir(&self, version: &str) -> Result<PathBuf> {
        let (minor, _) = version
            .rsplit_once('.')
            .ok_or_else(|| Error::new("selection", "Expected a Meilisearch version"))?;
        self.owner.create_subdirectory(Path::new(minor))
    }
    pub(super) fn document_target(&self, bin: &Path) -> Result<Target> {
        let v = self.verified_version(bin)?;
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
        Ok(Target {
            stdout_kind: format!("{v}:{id:x}:out"),
            stderr_kind: format!("{v}:{id:x}:error"),
            directory: self.working_dir(&v)?,
        })
    }
    pub(super) fn log_name(&self, version: &str, which: &str) -> PathBuf {
        self.owner
            .path
            .join(format!("meilisearch-{version}-start-{which}.log"))
    }
    fn log(&self, kind: &str) -> Result<PathBuf> {
        let prefs = self.get_preferences()?;
        let v = self.verified_version(Path::new(&prefs.selected))?;
        let target = self.document_target(Path::new(&prefs.selected))?;
        let which = if kind == target.stderr_kind {
            "error"
        } else if kind == target.stdout_kind {
            "out"
        } else {
            return Err(Error::new(
                "superseded",
                "The selected Meilisearch log changed",
            ));
        };
        let path = self.log_name(&v, which);
        if path.is_symlink() || path.try_exists()? {
            files::checked_private_file(&path, &self.owner.path)?;
        }
        Ok(path)
    }
}
impl ConfigProvider for MeilisearchModule {
    fn read(&self) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        let mut file = self.file("meilisearch.toml")?;
        file.text = settings::masked(&file.text)?;
        Ok(file)
    }
    fn default_text(&self) -> Result<Option<String>> {
        let _files = lock(&self.files)?;
        Ok(Some(settings::masked(
            &self.file("meilisearch.default.toml")?.text,
        )?))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        let old = self.file("meilisearch.toml")?;
        if old.revision != revision {
            return Err(Error::new(
                "conflict",
                "The Meilisearch configuration changed",
            ));
        }
        let mut draft = settings::document(text)?;
        if settings::key(&draft)? == Some(settings::MASK) {
            let saved = settings::document(&old.text)?;
            let key = settings::key(&saved)?
                .ok_or_else(|| Error::new("config", "There is no existing master key to keep"))?;
            draft["master_key"] = value(key);
        }
        settings::Settings::parse(&draft)?;
        let mut file =
            files::save_private_config(&old.path, &self.owner.path, &draft.to_string(), revision)?;
        file.text = settings::masked(&file.text)?;
        Ok(file)
    }
}
impl LogProvider for MeilisearchModule {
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
