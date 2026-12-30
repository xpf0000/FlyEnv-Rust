use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use std::{
    io::Write,
    os::unix::fs::{MetadataExt, OpenOptionsExt},
};
pub(super) const CONFIGS: [&str; 3] = ["elasticsearch.yml", "jvm.options", "log4j2.properties"];
pub(super) const LOGS: [&str; 4] = [
    "elasticsearch.log",
    "elasticsearch_server.json",
    "elasticsearch_deprecation.json",
    "gc.log",
];

pub(super) fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::File::options()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(path)?
        .write_all(bytes)?;
    Ok(())
}
pub(super) fn checked_dir(path: &Path) -> Result<()> {
    if path.canonicalize()? != path || !path.is_dir() {
        return Err(Error::new(
            "ownership",
            "Elasticsearch profile directory changed",
        ));
    }
    Ok(())
}
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Target {
    pub enabled: bool,
    pub id: String,
    pub directory: PathBuf,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct Registration {
    bin: PathBuf,
    version: String,
    data_device: u64,
    data_inode: u64,
}
fn document_id(install: &discovery::Install, directory: &Path) -> Result<String> {
    let mut id = format!("{}:{}", install.id, install.identity);
    if directory == install.root {
        let dir = fs::symlink_metadata(directory.join("config"))?;
        id.push_str(&format!(":dist-{}-{}", dir.dev(), dir.ino()));
    }
    Ok(id)
}

impl ElasticsearchModule {
    fn profiles(&self) -> Result<PathBuf> {
        self.owner.create_subdirectory(Path::new("profiles"))
    }
    // An explicitly activated private node always wins, including when its
    // registration is damaged. Never fall through to a different database.
    pub(super) fn profile_path(&self, install: &discovery::Install) -> Result<PathBuf> {
        let private = self.profiles()?.join(&install.id);
        if private.is_symlink() || private.try_exists()? {
            return Ok(private);
        }
        let config = install.root.join("config");
        if config.is_symlink() || config.try_exists()? {
            checked_dir(&install.root)?;
            checked_dir(&config)?;
            return Ok(install.root.clone());
        }
        Ok(private)
    }
    pub(super) fn profile(&self, install: &discovery::Install) -> Result<PathBuf> {
        let path = self.profile_path(install)?;
        if path == install.root {
            return Ok(path);
        }
        if !path.try_exists()? {
            return Err(Error::new(
                "developmentMode",
                "Enable a new private local-development profile for this installation",
            ));
        }
        checked_dir(&path)?;
        let marker = path.join("development.json");
        files::checked_private_file(&marker, &path)?;
        let value: Registration = serde_json::from_slice(&fs::read(marker)?)
            .map_err(|_| Error::new("ownership", "Unrecognized Elasticsearch profile"))?;
        let data = fs::symlink_metadata(path.join("data"))?;
        if value.bin != install.bin
            || value.version != install.version
            || value.data_device != data.dev()
            || value.data_inode != data.ino()
        {
            return Err(Error::new(
                "ownership",
                "Elasticsearch profile identity changed",
            ));
        }
        for name in ["config", "data", "logs"] {
            checked_dir(&path.join(name))?;
        }
        let yaml = path.join("config/elasticsearch.yml");
        files::checked_private_file(&yaml, &path)?;
        settings::confirm_local_security(&files::read_config(&yaml, &path)?.text)?;
        Ok(path)
    }
    pub(super) fn document_target(&self, bin: &Path) -> Result<Target> {
        let install = self.installation(bin)?;
        let directory = self.profile_path(&install)?;
        let enabled = directory.try_exists()? || directory.is_symlink();
        if enabled {
            self.profile(&install)?;
        }
        let id = document_id(&install, &directory)?;
        Ok(Target {
            enabled,
            directory,
            id,
        })
    }
    pub(super) fn enable_development(&self, bin: &Path) -> Result<Target> {
        let _files = lock(&self.files)?;
        if Path::new(&self.get_preferences()?.selected) != bin {
            return Err(Error::new("superseded", "Elasticsearch selection changed"));
        }
        let install = self.installation(bin)?;
        let target = self.document_target(bin)?;
        if target.enabled {
            return Ok(target);
        }
        let stage = tempfile::Builder::new()
            .prefix("new-")
            .tempdir_in(self.profiles()?)?;
        for name in ["config", "data", "logs"] {
            fs::create_dir(stage.path().join(name))?;
        }
        let conf = stage.path().join("config");
        for (name, text) in CONFIGS.into_iter().zip([
            settings::Settings::template(),
            settings::JVM.into(),
            settings::LOG.into(),
        ]) {
            write_new(&conf.join(name), text.as_bytes())?;
        }
        let data = fs::metadata(stage.path().join("data"))?;
        let identity = serde_json::to_vec(&Registration {
            bin: install.bin.clone(),
            version: install.version.clone(),
            data_device: data.dev(),
            data_inode: data.ino(),
        })
        .map_err(|_| Error::new("ownership", "Could not record profile identity"))?;
        write_new(&stage.path().join("development.json"), &identity)?;
        fs::rename(stage.path(), &target.directory)?;
        self.document_target(bin)
    }
    fn selected(&self) -> Result<discovery::Install> {
        self.installation(Path::new(&self.get_preferences()?.selected))
    }
    fn file(
        &self,
        key: Option<&str>,
        names: &[&str],
        dir: &str,
    ) -> Result<(String, PathBuf, PathBuf)> {
        let install = self.selected()?;
        let profile = self.profile(&install)?;
        let prefix = format!("{}:", document_id(&install, &profile)?);
        let name = match key {
            None => names[0],
            Some(key) => key
                .strip_prefix(&prefix)
                .filter(|n| names.contains(n))
                .ok_or_else(|| {
                    Error::new("superseded", "Elasticsearch document selection changed")
                })?,
        };
        let parent = profile.join(dir);
        if parent.is_symlink() || parent.try_exists()? {
            checked_dir(&parent)?;
        }
        let path = parent.join(name);
        if dir == "config" {
            files::check_editor_path(&path)?;
        }
        if path.try_exists()? || path.is_symlink() {
            files::checked_private_file(&path, &profile)?;
        }
        Ok((format!("{prefix}{name}"), path, profile))
    }
    fn read_bound(&self, bound: Option<&str>) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        let (id, path, root) = self.file(bound, &CONFIGS, "config")?;
        if !path.try_exists()? {
            return Err(Error::new(
                "missing",
                "Elasticsearch configuration file not found",
            ));
        }
        let mut file = files::read_config(&path, &root)?;
        file.revision = format!("{id}:{}", file.revision);
        Ok(file)
    }
}
impl ConfigProvider for ElasticsearchModule {
    fn read(&self) -> Result<ConfigFile> {
        self.read_bound(None)
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        self.read_bound(Some(target))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        let (target, digest) = revision
            .rsplit_once(':')
            .ok_or_else(|| Error::new("conflict", "Expected a selected configuration revision"))?;
        let (id, path, root) = self.file(Some(target), &CONFIGS, "config")?;
        if root == self.selected()?.root {
            if path.ends_with("elasticsearch.yml") {
                distribution::check_edit(&files::read_config(&path, &root)?.text, text)?;
            }
        } else {
            match path.file_name().and_then(|n| n.to_str()) {
                Some("elasticsearch.yml") => {
                    settings::Settings::parse(text)?;
                }
                Some("jvm.options") => {
                    settings::jvm_options(text)?;
                }
                _ => {
                    settings::logging(text)?;
                }
            }
        }
        let mut saved = files::save_private_config(&path, &root, text, digest)?;
        saved.revision = format!("{id}:{}", saved.revision);
        Ok(saved)
    }
}
impl LogProvider for ElasticsearchModule {
    fn read_log(&self, key: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        let (_, path, root) = self.file(Some(key), &LOGS, "logs")?;
        files::read_log(&path, &root, key, cursor)
    }
    fn clear(&self, key: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        let (_, path, root) = self.file(Some(key), &LOGS, "logs")?;
        files::clear_log(&path, &root, key)
    }
    fn clear_confirmed(&self, key: &str, id: &str) -> Result<LogChunk> {
        let _files = lock(&self.files)?;
        let (_, path, root) = self.file(Some(key), &LOGS, "logs")?;
        files::clear_module_log(&path, &root, key, Some(id))
    }
}
