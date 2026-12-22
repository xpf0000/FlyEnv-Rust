use super::{Neo4jModule, discovery::Distribution, settings};
use flyenv_core::files;
use flyenv_module_api::{
    files::{ConfigFile, LogChunk, LogCursor},
    module::{ConfigProvider, LogProvider},
};
use flyenv_shared::{Error, Result, lock};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

// Kept under the existing file lock for the module lifetime. An offline
// restore into a new application may legitimately have different inodes.
#[derive(Default)]
pub(super) struct DataDirectories(BTreeMap<PathBuf, (u64, u64)>);

impl DataDirectories {
    pub fn check(
        &mut self,
        owner: &flyenv_shared::managed::ManagedDirectory,
        path: &Path,
    ) -> Result<()> {
        let changed = || {
            Error::new(
                "ownership",
                "Restore the original Neo4j data directory before starting",
            )
        };
        if !self.0.contains_key(path) {
            let relative = path.strip_prefix(&owner.path).map_err(|_| changed())?;
            owner.create_subdirectory(relative)?;
        }
        let metadata = path.symlink_metadata().map_err(|_| changed())?;
        if !metadata.is_dir() || path.canonicalize()? != path {
            return Err(changed());
        }
        let identity = (metadata.dev(), metadata.ino());
        if *self.0.entry(path.to_owned()).or_insert(identity) != identity {
            return Err(changed());
        }
        Ok(())
    }
}

#[derive(Clone)]
pub(super) struct InstanceFiles {
    pub(super) root: PathBuf,
    pub config: PathBuf,
    pub pid_file: PathBuf,
}

impl InstanceFiles {
    pub(super) fn paths(root: PathBuf) -> Self {
        Self {
            pid_file: root.join("run/neo4j.pid"),
            config: root.join("conf/neo4j.conf"),
            root,
        }
    }
    pub fn log(&self, name: &str) -> Result<PathBuf> {
        let filename = match name {
            "start-out" => "start-out.log",
            "start-error" => "start-error.log",
            "neo4j.log" => "neo4j.log",
            "debug.log" => "debug.log",
            _ => return Err(Error::new("argument", "Unknown Neo4j log")),
        };
        Ok(self.root.join("logs").join(filename))
    }

    pub fn open_log(&self, name: &str) -> Result<fs::File> {
        let file = self.log(name)?;
        initialize(&file, &self.root, "")?;
        files::append_log_handle(&file, &self.root)
    }

    fn default_file(&self) -> PathBuf {
        self.config.with_file_name("neo4j.conf.default")
    }

    fn scoped_revision(&self, mut file: ConfigFile) -> Result<ConfigFile> {
        let key = self
            .root
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| Error::new("path", "Invalid Neo4j instance directory"))?;
        file.revision = format!("{key}:{}", file.revision);
        Ok(file)
    }
}

impl Neo4jModule {
    pub(super) fn instance_files(&self, release: &Distribution) -> Result<InstanceFiles> {
        let key = settings::instance_key(&release.root)?;
        let relative = Path::new("instances").join(key);
        let root = self.owner.create_subdirectory(&relative)?;
        for name in ["conf", "logs", "import", "plugins", "run"] {
            self.owner.create_subdirectory(&relative.join(name))?;
        }
        let paths = InstanceFiles::paths(root);
        let config = &paths.config;
        if !config.try_exists()? && !config.is_symlink() {
            let sample = release.root.join("conf/neo4j.conf");
            let text = if sample.try_exists()? {
                files::read_config(&sample, &release.root)?.text
            } else {
                "# FlyEnv Neo4j instance configuration\n".into()
            };
            initialize(
                config,
                &paths.root,
                &settings::upsert_directories(&text, &paths.root)?,
            )?;
        }
        Ok(paths)
    }

    pub(super) fn normalized_config(&self, instance: &InstanceFiles) -> Result<ConfigFile> {
        let doc = files::read_config(
            &files::checked_private_file(&instance.config, &instance.root)?,
            &instance.root,
        )?;
        let configured = settings::upsert_directories(&doc.text, &instance.root)?;
        if doc.text == configured {
            return Ok(doc);
        }
        files::save_private_config(&instance.config, &instance.root, &configured, &doc.revision)
    }

    fn chosen_instance(&self) -> Result<InstanceFiles> {
        self.instance_files(&self.selected_installation()?)
    }
}

fn initialize(path: &Path, root: &Path, text: &str) -> Result<()> {
    if path.try_exists()? || path.is_symlink() {
        files::checked_private_file(path, root)?;
        return Ok(());
    }
    let parent = path
        .parent()
        .ok_or_else(|| Error::new("path", "Missing Neo4j file directory"))?;
    if parent.canonicalize()? != parent || !parent.starts_with(root) {
        return Err(Error::new("outsideRoot", parent.display()));
    }
    let mut staged = tempfile::NamedTempFile::new_in(parent)?;
    staged.write_all(text.as_bytes())?;
    staged.persist_noclobber(path).map_err(|err| err.error)?;
    Ok(())
}

impl ConfigProvider for Neo4jModule {
    fn read(&self) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        let instance = self.chosen_instance()?;
        instance.scoped_revision(self.normalized_config(&instance)?)
    }

    fn read_target(&self, name: &str) -> Result<ConfigFile> {
        if name != "config" {
            return Err(Error::new("argument", "Unknown Neo4j configuration file"));
        }
        self.read()
    }

    fn default_text(&self) -> Result<Option<String>> {
        let _files = lock(&self.files)?;
        let instance = self.chosen_instance()?;
        let path = instance.default_file();
        if path.try_exists()? || path.is_symlink() {
            let path = files::checked_private_file(&path, &instance.root)?;
            Ok(Some(files::read_config(&path, &instance.root)?.text))
        } else {
            Ok(None)
        }
    }

    fn default_for_target(&self, name: &str) -> Result<Option<String>> {
        if name != "config" {
            return Err(Error::new("argument", "Unknown Neo4j configuration file"));
        }
        self.default_text()
    }

    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let (key, digest) = revision
            .split_once(':')
            .ok_or_else(|| Error::new("conflict", "Reload the selected Neo4j configuration"))?;
        let _files = lock(&self.files)?;
        let instance = self.chosen_instance()?;
        if instance.root.file_name().is_none_or(|name| name != key) {
            return Err(Error::new(
                "conflict",
                "Neo4j configuration selection changed",
            ));
        }
        let document = files::save_private_config(&instance.config, &instance.root, text, digest)?;
        instance.scoped_revision(document)
    }
}

impl LogProvider for Neo4jModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        let instance = self.chosen_instance()?;
        files::read_log(&instance.log(kind)?, &instance.root, kind, cursor)
    }

    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        let instance = self.chosen_instance()?;
        files::clear_log(&instance.log(kind)?, &instance.root, kind)
    }

    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        let instance = self.chosen_instance()?;
        files::clear_module_log(&instance.log(kind)?, &instance.root, kind, Some(id))
    }
}
