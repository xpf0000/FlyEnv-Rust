use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    io::Write,
    os::unix::fs::MetadataExt,
};

fn initialize(module: &Path) -> Result<()> {
    let live = flyenv_core::user_config::server_config_path(module, "meilisearch.toml")?;
    if live.try_exists()? || live.is_symlink() {
        return Ok(());
    }
    let root = &flyenv_core::user_config::prepare_server_root(module, "meilisearch.toml")?;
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
    pub(super) fn files_root(&self) -> Result<PathBuf> {
        flyenv_core::user_config::server_file_root(&self.owner.path, "meilisearch.toml")
    }
    pub(super) fn file(&self, name: &str) -> Result<ConfigFile> {
        if name == "meilisearch.toml" {
            initialize(&self.owner.path)?;
        }
        flyenv_core::user_config::read_server_config(&self.owner.path, name)
    }
    pub(super) fn working_dir(&self, version: &str) -> Result<PathBuf> {
        let minor = super::storage::minor_version(version)?;
        let root =
            flyenv_core::user_config::prepare_server_root(&self.owner.path, "meilisearch.toml")?;
        flyenv_shared::managed::create_subdirectory_in(&root, Path::new(minor))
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
            directory: self.directory_for(bin, &v, DirectoryUse::Display)?,
        })
    }
    pub(super) fn log_name(root: &Path, version: &str, which: &str) -> PathBuf {
        root.join(format!("meilisearch-{version}-start-{which}.log"))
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
        let root = self.files_root()?;
        let path = Self::log_name(&root, &v, which);
        if path.is_symlink() || path.try_exists()? {
            files::checked_private_file(&path, &root)?;
        }
        Ok(path)
    }
}
impl ConfigProvider for MeilisearchModule {
    fn read(&self) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        files::check_editor_path(&self.files_root()?.join("meilisearch.toml"))?;
        let mut file = self.file("meilisearch.toml")?;
        file.text = settings::masked(&file.text)?;
        Ok(file)
    }
    fn default_text(&self) -> Result<Option<String>> {
        let _files = lock(&self.files)?;
        files::check_editor_path(&self.files_root()?.join("meilisearch.toml"))?;
        let path = flyenv_core::user_config::server_config_path(
            &self.owner.path,
            "meilisearch.default.toml",
        )?;
        if !path.try_exists()? && !path.is_symlink() {
            return Ok(None);
        }
        Ok(Some(settings::masked(
            &self.file("meilisearch.default.toml")?.text,
        )?))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        files::check_editor_path(&self.files_root()?.join("meilisearch.toml"))?;
        let old = self.file("meilisearch.toml")?;
        if old.revision != revision {
            return Err(Error::new(
                "conflict",
                "The Meilisearch configuration changed",
            ));
        }
        let restored = super::redaction::Projection::new(&old.text)?.restore(text)?;
        let draft = settings::document(&restored)?;
        let absolute = ["db_path", "dump_dir", "snapshot_dir"].iter().any(|key| {
            draft
                .get(key)
                .and_then(|v| v.as_str())
                .is_some_and(|value| Path::new(value).is_absolute())
        });
        let cwd = if absolute {
            let prefs = self.get_preferences()?;
            let bin = Path::new(&prefs.selected);
            let version = self.verified_version(bin)?;
            Some(self.directory_for(bin, &version, DirectoryUse::Access)?)
        } else {
            None
        };
        settings::Settings::parse_in(&draft, cwd.as_deref())?;
        let mut file = flyenv_core::user_config::save_server_config(
            &self.owner.path,
            &old.path,
            &restored,
            revision,
        )?;
        file.text = settings::masked(&file.text)?;
        Ok(file)
    }
}
impl LogProvider for MeilisearchModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        files::read_log(&self.log(kind)?, &self.files_root()?, kind, cursor)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        files::clear_module_log(&self.log(kind)?, &self.files_root()?, kind, Some(id))
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        files::clear_log(&self.log(kind)?, &self.files_root()?, kind)
    }
}
