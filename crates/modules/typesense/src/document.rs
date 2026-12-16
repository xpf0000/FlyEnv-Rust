use super::*;
use flyenv_core::files;
use flyenv_module_api::files::{ConfigFile, LogChunk, LogCursor};
use std::io::{Read, Write};

pub(super) const LIVE: &str = "typesense-server.ini";
pub(super) const DEFAULT: &str = "typesense-server.ini.default";

pub(super) fn initialize(root: &Path) -> Result<()> {
    let template = format!(
        "[server]\napi-key = {}\ndata-dir = {}\napi-port = 8108\npeering-port = 8107\napi-address = 127.0.0.1\npeering-address = 127.0.0.1\nenable-cors = false\nenable-access-logging = false\n",
        settings::STORED,
        root.join("data").display()
    );
    for name in [LIVE, DEFAULT] {
        let file = root.join(name);
        if file.try_exists()? || file.is_symlink() {
            files::checked_private_file(&file, root)?;
            continue;
        }
        let mut tmp = tempfile::NamedTempFile::new_in(root)?;
        if name == LIVE {
            let mut bytes = [0u8; 32];
            fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
            let key = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
            tmp.write_all(template.replace(settings::STORED, &key).as_bytes())?;
        } else {
            tmp.write_all(template.as_bytes())?;
        }
        tmp.persist_noclobber(file).map_err(|e| e.error)?;
    }
    Ok(())
}

impl TypesenseModule {
    fn raw(&self, name: &str) -> Result<ConfigFile> {
        let path = self.owner.path.join(name);
        files::checked_private_file(&path, &self.owner.path)?;
        files::read_config(&path, &self.owner.path)
    }
    pub(super) fn settings(&self) -> Result<settings::Settings> {
        settings::Settings::parse(&self.owner.path, &self.raw(LIVE)?.text)
    }
    fn log(&self, kind: &str) -> Result<PathBuf> {
        let file = match kind {
            "server" => "typesense.log",
            "access" => "typesense-access.log",
            "startup" => "startup.log",
            _ => return Err(Error::new("argument", "Unknown Typesense log")),
        };
        let p = self.owner.create_subdirectory(Path::new("log"))?.join(file);
        if p.try_exists()? || p.is_symlink() {
            files::checked_private_file(&p, &self.owner.path)?;
        }
        Ok(p)
    }
}
fn masked(mut doc: ConfigFile) -> ConfigFile {
    doc.text = settings::map_keys(&doc.text, |_, _| settings::STORED.into());
    doc
}
impl ConfigProvider for TypesenseModule {
    fn read(&self) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        Ok(masked(self.raw(LIVE)?))
    }
    fn default_text(&self) -> Result<Option<String>> {
        let _guard = lock(&self.files)?;
        Ok(Some(masked(self.raw(DEFAULT)?).text))
    }
    fn save(&self, text: &str, revision: &str) -> Result<ConfigFile> {
        let _guard = lock(&self.files)?;
        let old = self.raw(LIVE)?;
        if old.revision != revision {
            return Err(Error::new(
                "conflict",
                "The Typesense configuration changed on disk",
            ));
        }
        let mut original = BTreeMap::<String, std::collections::VecDeque<String>>::new();
        settings::map_keys(&old.text, |section, v| {
            original
                .entry(section.into())
                .or_default()
                .push_back(v.into());
            v.into()
        });
        let effective = original
            .get("server")
            .or_else(|| original.get(""))
            .and_then(|v| v.back())
            .cloned();
        let raw = settings::map_keys(text, |section, v| {
            let prior = original.get_mut(section).and_then(|v| v.pop_front());
            if v == settings::STORED {
                prior
                    .or_else(|| effective.clone())
                    .unwrap_or_else(|| v.into())
            } else {
                v.into()
            }
        });
        settings::Settings::parse(&self.owner.path, &raw)?;
        Ok(masked(files::save_private_config(
            &old.path,
            &self.owner.path,
            &raw,
            revision,
        )?))
    }
}
impl LogProvider for TypesenseModule {
    fn read_log(&self, kind: &str, cursor: Option<&LogCursor>) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::read_log(&self.log(kind)?, &self.owner.path, kind, cursor)
    }
    fn clear_confirmed(&self, kind: &str, id: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::clear_module_log(&self.log(kind)?, &self.owner.path, kind, Some(id))
    }
    fn clear(&self, kind: &str) -> Result<LogChunk> {
        let _guard = lock(&self.files)?;
        files::clear_log(&self.log(kind)?, &self.owner.path, kind)
    }
}
