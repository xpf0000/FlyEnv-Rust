use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use sha2::{Digest, Sha256};
use std::io::Write;

fn properties(path: &str) -> String {
    let mut data = String::new();
    for unit in path.encode_utf16() {
        if (32..=126).contains(&unit) {
            data.push(unit as u8 as char)
        } else {
            data.push_str(&format!("\\u{unit:04x}"))
        }
    }
    format!(
        "process.roles=broker,controller
node.id=1
controller.quorum.voters=1@127.0.0.1:9093
listeners=PLAINTEXT://127.0.0.1:9092,CONTROLLER://127.0.0.1:9093
advertised.listeners=PLAINTEXT://127.0.0.1:9092
controller.listener.names=CONTROLLER
log.dirs={data}
offsets.topic.replication.factor=1
transaction.state.log.replication.factor=1
transaction.state.log.min.isr=1
"
    )
}
pub(super) struct Instance {
    pub root: PathBuf,
    pub config: PathBuf,
    default: PathBuf,
    pub out: PathBuf,
    pub err: PathBuf,
}
impl Instance {
    fn new(owner: &Path, v: &str) -> Result<Self> {
        if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
            return Err(Error::new("version", "Invalid Kafka version"));
        }
        let root = owner.join(format!("kafka-{v}"));
        for sub in ["", "config", "data", "logs"] {
            let dir = root.join(sub);
            if dir.is_symlink()
                || (dir.try_exists()? && (!dir.is_dir() || dir.canonicalize()? != dir))
            {
                return Err(Error::new("ownership", dir.display()));
            }
        }
        Ok(Self {
            config: root.join("config/server.properties"),
            default: root.join("config/server-default.properties"),
            out: root.join(format!("kafka-{v}-start-out.log")),
            err: root.join(format!("kafka-{v}-start-error.log")),
            root,
        })
    }
    fn defaults(&self) -> String {
        properties(&self.root.join("data").to_string_lossy())
    }
    fn initialize(&self, owner: &ManagedDirectory) -> Result<()> {
        owner.create_subdirectory(
            self.config
                .parent()
                .ok_or_else(|| Error::new("path", "Invalid managed path"))?
                .strip_prefix(&owner.path)
                .map_err(|e| Error::new("outsideRoot", e))?,
        )?;
        let contents = self.defaults();
        for file in [&self.config, &self.default] {
            let exists = file.is_symlink() || file.try_exists()?;
            if exists {
                files::checked_private_file(file, &owner.path)?;
                if file == &self.config {
                    continue;
                }
            }
            let mut draft = tempfile::NamedTempFile::new_in(
                file.parent()
                    .ok_or_else(|| Error::new("path", "Invalid managed path"))?,
            )?;
            draft.write_all(contents.as_bytes())?;
            draft.as_file().sync_all()?;
            if exists {
                draft.persist(file)
            } else {
                draft.persist_noclobber(file)
            }
            .map_err(|e| e.error)?;
        }
        Ok(())
    }
}
fn bind(mut doc: ConfigFile, bin: &Path) -> ConfigFile {
    let mut hash = Sha256::new();
    hash.update(bin.as_os_str().as_encoded_bytes());
    hash.update([0]);
    hash.update(doc.path.as_os_str().as_encoded_bytes());
    hash.update(doc.revision.as_bytes());
    doc.revision = format!("{:x}", hash.finalize());
    doc
}
impl KafkaModule {
    pub(super) fn instance(&self, bin: &Path, init: bool) -> Result<Instance> {
        self.check_root()?;
        let instance = Instance::new(&self.owner.path, &self.verified_version(bin)?)?;
        if init {
            instance.initialize(&self.owner)?
        }
        Ok(instance)
    }
    pub(super) fn documents(
        &self,
        version: Option<&str>,
        bin: Option<&Path>,
        logs: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        self.check_root()?;
        let i = match (version, bin) {
            (_, Some(bin)) => self.instance(bin, false)?,
            (Some(v), None) if !v.is_empty() => Instance::new(&self.owner.path, v)?,
            _ => return Ok(vec![]),
        };
        let mut paths = vec![i.config, i.default];
        if logs {
            paths = vec![i.out, i.err];
            paths.extend(
                [
                    "server",
                    "controller",
                    "state-change",
                    "log-cleaner",
                    "kafkaServer-gc",
                ]
                .map(|name| i.root.join(format!("logs/{name}.log"))),
            );
        }
        paths
            .into_iter()
            .map(|p| {
                if p.is_symlink() || p.try_exists()? {
                    files::checked_private_file(&p, &self.owner.path)?;
                }
                Ok((
                    p.file_name()
                        .ok_or_else(|| Error::new("path", "Invalid managed path"))?
                        .to_string_lossy()
                        .into_owned(),
                    p,
                ))
            })
            .collect()
    }
    fn log_path(&self, kind: &str) -> Result<PathBuf> {
        let i = self.instance(Path::new(kind), false)?;
        for path in [i.root.join("logs/server.log"), i.err] {
            if path.is_symlink() || path.try_exists()? {
                return files::checked_private_file(&path, &self.owner.path);
            }
        }
        if i.out.is_symlink() || i.out.try_exists()? {
            files::checked_private_file(&i.out, &self.owner.path)?;
        }
        Ok(i.out)
    }
    fn target(&self, target: &str) -> Result<PathBuf> {
        if target.is_empty() {
            Ok(self.get_preferences()?.selected.into())
        } else {
            Ok(target.into())
        }
    }
}
impl ConfigProvider for KafkaModule {
    fn read(&self) -> Result<ConfigFile> {
        self.read_target("")
    }
    fn read_target(&self, target: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let bin = self.target(target)?;
        let i = self.instance(&bin, true)?;
        Ok(bind(files::read_config(&i.config, &self.owner.path)?, &bin))
    }
    fn default_for_target(&self, target: &str) -> Result<Option<String>> {
        let _guard = lock(&self.files)?;
        Ok(Some(self.instance(&self.target(target)?, true)?.defaults()))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let bin = self.target("")?;
        let i = self.instance(&bin, false)?;
        files::checked_private_file(&i.config, &self.owner.path)?;
        let doc = files::read_config(&i.config, &self.owner.path)?;
        let raw = doc.revision.clone();
        if bind(doc, &bin).revision != revision {
            return Err(Error::new(
                "conflict",
                "Kafka selection or configuration changed",
            ));
        }
        Ok(bind(
            files::save_private_config(&i.config, &self.owner.path, text, &raw)?,
            &bin,
        ))
    }
}
impl LogProvider for KafkaModule {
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

#[test]
fn revisions_bind_same_text_to_one_installation_and_log_fallback_tracks_files() -> Result<()> {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let root = tempfile::tempdir()?;
    let root = root.path().canonicalize()?;
    let module = KafkaModule::new(
        &root,
        Arc::new(VersionCache::new(root.clone())),
        Default::default(),
        Arc::new(|_| Ok(vec![])),
    )?;
    let create = |name: &str| -> Result<PathBuf> {
        let base = root.join(name);
        fs::create_dir_all(base.join("libs"))?;
        fs::create_dir_all(base.join("bin"))?;
        let bin = base.join(packages::BIN);
        fs::write(&bin, "#!/bin/sh\nexit 1\n")?;
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700))?;
        fs::write(base.join("libs/kafka-clients-4.2.1.jar"), "test")?;
        discovery::remember(&module, &bin)?;
        Ok(bin)
    };
    let a = create("发行 A")?;
    let b = create("发行 B")?;
    let first = module.read_target(a.to_str().unwrap())?;
    let mut prefs = module.get_preferences()?;
    prefs.selected = b.to_string_lossy().into_owned();
    module.save_preferences(prefs)?;
    let second = module.read()?;
    assert_eq!(first.path, second.path);
    assert_ne!(first.revision, second.revision);
    assert!(module.save("stale", &first.revision).is_err());
    module.save("retained", &second.revision)?;
    assert_eq!(module.read()?.text, "retained");
    assert_eq!(module.default_for_target("")?.unwrap(), first.text);
    assert!(properties("测😀").contains("\\u6d4b\\ud83d\\ude00"));
    let kind = b.to_str().unwrap();
    let i = module.instance(&b, false)?;
    assert_eq!(module.log_path(kind)?, i.out);
    fs::write(&i.err, "diagnostic")?;
    assert_eq!(module.log_path(kind)?, i.err);
    fs::create_dir(i.root.join("logs"))?;
    let log = i.root.join("logs/server.log");
    fs::write(&log, "server")?;
    assert_eq!(module.log_path(kind)?, log);
    assert_eq!(module.documents(None, Some(&b), true)?.len(), 7);
    assert_eq!(module.documents(None, Some(&b), false)?.len(), 2);
    fs::remove_file(&log)?;
    symlink(&i.config, &log)?;
    assert!(module.log_path(kind).is_err());
    Ok(())
}
