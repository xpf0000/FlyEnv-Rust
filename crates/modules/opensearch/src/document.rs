//! Per-installation documents from render/Config.vue, Logs.vue and fork/OpenSearch/homebrew.ts.
use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use sha2::{Digest, Sha256};

const CONFIGS: [&str; 3] = ["opensearch.yml", "jvm.options", "log4j2.properties"];

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Target {
    id: String,
    log: String,
    ca_cert: PathBuf,
    ca_key: PathBuf,
    cached_dev_mode: bool,
}

fn scalar<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines()
        .find_map(|s| s.strip_prefix(key)?.strip_prefix(':'))
        .map(|s| s.trim().trim_matches(['\'', '"']).trim())
        .filter(|s| !s.is_empty())
}
impl discovery::Install {
    fn id(&self) -> Result<String> {
        let input = serde_json::to_vec(&(&self.bin, &self.version, &self.config))
            .map_err(|e| Error::new("config", e))?;
        Ok(format!("{:x}", Sha256::digest(input)))
    }
    pub(super) fn log_files(&self) -> Result<Vec<(String, PathBuf)>> {
        Self::logs_at(&self.home, &self.config)
    }

    // Logs.vue uses the YAML location, independent of the wrapper that the
    // service starts. The launcher's preflight still checks its own log files.
    fn display_layout(&self, name: &str) -> Result<(PathBuf, PathBuf)> {
        let brew = self.install_dir.join("libexec");
        let primary = brew.join("config").join(name);
        let home = if primary.is_symlink() || primary.try_exists()? {
            brew
        } else {
            self.install_dir.clone()
        };
        let config = home.join("config");
        let config = if config.try_exists()? || config.is_symlink() {
            config.canonicalize()?
        } else {
            config
        };
        Ok((home, config))
    }
    fn displayed_logs(&self) -> Result<Vec<(String, PathBuf)>> {
        let (home, config) = self.display_layout(CONFIGS[0])?;
        Self::logs_at(&home, &config)
    }

    fn logs_at(home: &Path, config: &Path) -> Result<Vec<(String, PathBuf)>> {
        let yml = config.join(CONFIGS[0]);
        let text = if yml.try_exists()? {
            files::checked_private_file(&yml, config)?;
            files::read_config(&yml, config)?.text
        } else {
            String::new()
        };
        let cluster = scalar(&text, "cluster.name").unwrap_or("opensearch");
        if cluster.contains(['/', '\\', '\0']) || matches!(cluster, "." | "..") {
            return Err(Error::new("path", "Invalid OpenSearch cluster name"));
        }
        let logs = scalar(&text, "path.logs")
            .map(|path| home.join(path))
            .unwrap_or_else(|| home.join("logs"));
        let logs = if logs.try_exists()? {
            logs.canonicalize()?
        } else {
            logs
        };
        Ok([
            format!("{cluster}.log"),
            format!("{cluster}_server.json"),
            format!("{cluster}_deprecation.json"),
            "gc.log".into(),
        ]
        .into_iter()
        .map(|name| {
            let path = logs.join(&name);
            (name, path)
        })
        .collect())
    }
    pub(super) fn documents(&self, logs: bool) -> Result<Vec<(String, PathBuf)>> {
        if logs {
            self.displayed_logs()
        } else {
            CONFIGS
                .iter()
                .map(|name| {
                    let (_, config) = self.display_layout(name)?;
                    Ok((name.to_string(), config.join(name)))
                })
                .collect()
        }
    }
}

impl OpenSearchModule {
    pub(super) fn target(&self, bin: &Path) -> Result<Target> {
        let install = self.installation(bin)?;
        let root = self
            .owner
            .path
            .parent()
            .ok_or_else(|| Error::new("path", "Invalid managed path"))?;
        let dir = if let Some(paths) = flyenv_platform::paths::ServerPaths::for_profile(root)? {
            // Config.vue starts from BaseDir even before a CA has been
            // created. Only an explicit TLS action reads these files.
            paths.server.join("CA")
        } else {
            let private = root.join("CA");
            let managed = root.join("hosts/certificates/authority");
            if !private.join("FlyEnv-Root-CA.crt").is_file()
                && managed.join("FlyEnv-Root-CA.crt").is_file()
            {
                managed
            } else {
                private
            }
        };
        Ok(Target {
            id: install.id()?,
            log: install
                .displayed_logs()
                .map(|files| files[0].0.clone())
                .unwrap_or_default(),
            ca_cert: dir.join("FlyEnv-Root-CA.crt"),
            ca_key: dir.join("FlyEnv-Root-CA.key"),
            cached_dev_mode: desktop::cached(&self.owner.path, &install.install_dir)
                .unwrap_or(false),
        })
    }
    fn selected_file(&self, key: &str, logs: bool) -> Result<(String, PathBuf, PathBuf)> {
        let install = self.installation(Path::new(&self.get_preferences()?.selected))?;
        let id = install.id()?;
        let mut entries = install.documents(logs)?.into_iter();
        let (name, path) = if key.is_empty() {
            entries.next()
        } else {
            entries.find(|(name, _)| format!("{id}:{name}") == key)
        }
        .ok_or_else(|| Error::new("superseded", "OpenSearch document selection changed"))?;
        if !logs {
            files::check_editor_path(&path)?;
        }
        let root = path
            .parent()
            .ok_or_else(|| Error::new("path", "Missing document directory"))?
            .to_owned();
        if root.try_exists()? && root.canonicalize()? != root {
            return Err(Error::new("path", "OpenSearch directory changed"));
        }
        if path.is_symlink() || path.try_exists()? {
            files::checked_private_file(&path, &root)?;
        }
        Ok((format!("{id}:{name}"), path, root))
    }
}
impl ConfigProvider for OpenSearchModule {
    fn read(&self) -> Result<ConfigFile> {
        self.read_target("")
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        let (id, path, root) = self.selected_file(target, false)?;
        let ino = files::file_id(&path.metadata()?)?;
        let mut doc = files::read_config(&path, &root)?;
        doc.revision = format!("{id}:{ino}:{}", doc.revision);
        Ok(doc)
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _files = lock(&self.files)?;
        let invalid = || Error::new("conflict", "OpenSearch configuration changed");
        let (bound, hash) = revision.rsplit_once(':').ok_or_else(invalid)?;
        let (target, ino) = bound.rsplit_once(':').ok_or_else(invalid)?;
        let (id, path, root) = self.selected_file(target, false)?;
        let mut doc = files::save_private_config_bound(&path, &root, text, hash, ino)?;
        doc.revision = format!(
            "{id}:{}:{}",
            files::file_id(&path.metadata()?)?,
            doc.revision
        );
        Ok(doc)
    }
}
impl LogProvider for OpenSearchModule {
    fn read_log(&self, key: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let (_id, path, root) = self.selected_file(key, true)?;
        files::read_log(&path, &root, key, cursor)
    }
    fn clear(&self, key: &str) -> Result<LogChunk> {
        let (_id, path, root) = self.selected_file(key, true)?;
        files::clear_log(&path, &root, key)
    }
    fn clear_confirmed(&self, key: &str, id: &str) -> Result<LogChunk> {
        let (_id, path, root) = self.selected_file(key, true)?;
        files::clear_module_log(&path, &root, key, Some(id))
    }
}
